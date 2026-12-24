# The captcha

One trait, `Captcha`: it generates a challenge, verifies a solution and reads back the line a form posts. All its
methods have a body; `Lockbot` is the captcha as it is, built from the options (see
[installation.md](installation.md)).

```rust
use blackcube_lockbot::{Algorithm, Lockbot, LockbotError, LockbotOptions};

fn captcha() -> Result<Lockbot, LockbotError> {
    Ok(Lockbot::new(LockbotOptions::new(0, 1_000_000, Algorithm::Sha256)?))
}
```

The trait is in scope where its methods are called: `use blackcube_lockbot::Captcha;`.

## Methods

| Method | Answers | Role |
|---|---|---|
| `generate_challenge().await` | `Result<Challenge, Error>`: `{ algorithm, salt, hash }` | a new challenge |
| `verify_solution(salt, hash, solution, algorithm).await` | `Result<bool, Error>` | `true` when `hash` is the HMAC of `solution` keyed by `salt` |
| `unserialize_solution(line)` | `Option<Solution>`: `{ salt, hash, solution, algorithm }` | the line a form posts, read back |
| `options()` | `&LockbotOptions` | the range and the algorithm of the captcha |

`Error` is the error of the captcha (`Captcha::Error`): what it fails with when it cannot generate or check. `Lockbot`
reads nothing and cannot fail: its error is `Infallible`, and `let Ok(…) = …;` takes the value out. A wrong solution
is `Ok(false)`, never an error.

## Generating a challenge

```rust
use blackcube_lockbot::{Captcha, Challenge, Lockbot};

async fn challenge(captcha: &Lockbot) -> Challenge {
    // Challenge { algorithm: Algorithm::Sha256, salt: "<64 hexadecimal characters>", hash: "<hexadecimal HMAC>" }
    let Ok(challenge) = captcha.generate_challenge().await;

    challenge
}
```

The secret number is drawn at random between the two ends of the range, both included; it is not kept. The salt is
32 random bytes in hexadecimal, passed through `secure_salt()` (see below) before it is used. A `Challenge` is written
in JSON as the browser reads it: `{"algorithm": "sha256", "salt": "…", "hash": "…"}`.

## The contract

```text
hash = HMAC(algorithm, key: salt, message: the secret number in decimal)
```

That is `compute_hash(algorithm, salt, number)`, the `hash_hmac` of the PHP. The key is the salt as it is written, its
64 characters, not the bytes they stand for. The browser tries every number from `0` until its own HMAC equals `hash`;
the number it stops on is the solution.

## Verifying a solution

```rust
use blackcube_lockbot::{Algorithm, Captcha, Lockbot};

async fn is_verified(captcha: &Lockbot, salt: &str, hash: &str, solution: u64, algorithm: Algorithm) -> bool {
    let Ok(is_verified) = captcha.verify_solution(salt, hash, solution, Some(algorithm)).await;

    is_verified
}
```

The HMAC is computed again with the algorithm the solution names — the one of the captcha when it is `None` — and
compared in constant time. A wrong number, a wrong salt or another algorithm answer `false`.

## The line a form posts

The browser writes its solution on one line in a field of the form: `<salt>:<hash>:<solution>:<algorithm>`
(`stringifySolution()` of `@blackcube/lockbot`, the `lockbot-security` attribute of `@blackcube/aurelia-lockbot`).

```rust
use blackcube_lockbot::Captcha;

async fn is_human<C: Captcha>(captcha: &C, line: &str) -> Result<bool, C::Error> {
    match captcha.unserialize_solution(line) {
        Some(solution) => {
            captcha
                .verify_solution(&solution.salt, &solution.hash, solution.solution, Some(solution.algorithm))
                .await
        }
        None => Ok(false),
    }
}
```

It answers a `Solution`, or `None` when the line is not a solution: not four parts, an empty salt or hash, a number
that is not made of digits only, an unknown algorithm.

## The algorithm

`Algorithm::Sha1`, `Sha256`, `Sha384`, `Sha512`. Their names are `sha1`, `sha256`, `sha384`, `sha512`
(`Algorithm::as_str()`), read without their case: `"SHA512".parse::<Algorithm>()` is `Algorithm::Sha512`. Any other
name — `md5`, the WebCrypto `SHA-256` — is no algorithm: `parse()` answers
`LockbotError::UnsupportedAlgorithm`, `Algorithm::find()` answers `None`, `unserialize_solution()` answers `None`, and
a JSON body that names it is not read as a `Solution`. `verify_solution()` takes an `Algorithm`: a name that is not one
never reaches it.

## Extending the captcha

`Lockbot` verifies that the work was done. It does not know whether the challenge is one it issued, nor whether it has
already been answered. Three methods of `Captcha` are there for a captcha that does; in `Lockbot` they do nothing.

| Method | Called | Returning |
|---|---|---|
| `secure_salt(salt: String) -> Result<String, Error>` | when a challenge is generated | the salt sent to the browser |
| `anti_replay(hash: &str) -> Result<bool, Error>` | first, when a solution is verified | `false` to refuse a challenge already answered |
| `pre_check_validity(salt: &str) -> Result<bool, Error>` | after `anti_replay()` | `false` to refuse a salt not issued here, or issued too long ago |

When either check answers `false`, the HMAC is not computed and the solution is refused. When one answers an error —
the store it reads does not answer —, nothing is accepted and nothing is refused: `generate_challenge()` or
`verify_solution()` answers that error, and the application decides (a status `500`, most of the time).

The application writes its own type, gives it its options and its error, and redefines the methods it needs: the
others keep their body.

```rust
use blackcube_lockbot::{Captcha, LockbotOptions};

/// What the application keeps the challenges already answered in: its Redis, its database.
pub trait AnsweredChallenges: Send + Sync {
    /// `true` the first time a hash is given, `false` afterwards; an error when the store does not answer.
    fn remember(&self, hash: &str) -> impl Future<Output = Result<bool, std::io::Error>> + Send;
}

pub struct OnceCaptcha<A> {
    options: LockbotOptions,
    answered_challenges: A,
}

impl<A: AnsweredChallenges> Captcha for OnceCaptcha<A> {
    type Error = std::io::Error;

    fn options(&self) -> &LockbotOptions {
        &self.options
    }

    async fn anti_replay(&self, hash: &str) -> Result<bool, std::io::Error> {
        self.answered_challenges.remember(hash).await
    }
}
```

`compute_hash`, `is_same_hash`, `random_salt` and `random_secret_number` are public functions, for a captcha that
redefines `generate_challenge` or `verify_solution`.

The routes take the captcha of the application in place of `Lockbot`, and do not change otherwise.

## Differences with the PHP

One captcha serves every request of the application, where the PHP builds its objects for each request.

- `generate_challenge`, `verify_solution` and the three extension points are asynchronous: what an extension keeps (the
  salts already answered) is read through the network.
- They answer a `Result`, where the PHP throws: the error is the one of the captcha, `Infallible` for `Lockbot`.
- The algorithm of a solution is the fourth argument of `verify_solution`. There is no `setAlgorithm`: set on a shared
  captcha, it would be the algorithm of another request by the time the hash is computed.
- That argument is an `Algorithm`, not a name. The PHP throws `InvalidArgumentException` in `setAlgorithm()` for an
  unknown name; here the name is refused where it is read, before the captcha.
- A range that is not in order is refused when the options are built, not when a challenge is generated.
- The secret numbers are unsigned 64-bit integers: no negative end.
- No handler: the routes are the application's.
