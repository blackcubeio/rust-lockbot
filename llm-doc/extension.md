# blackcube-lockbot — Extension

`Lockbot` verifies that the work was done, nothing more: it does not know whether it issued the challenge, nor whether the challenge was already answered. A stricter captcha is a type of the application that implements `Captcha`; the routes take it in place of `Lockbot`.

## Implementing Captcha

`Captcha` (`src/captcha.rs`) asks for `options()` and for `type Error` (`std::error::Error + Send + Sync + 'static`; `std::convert::Infallible` when nothing can fail). Three asynchronous methods are the extension points, with a body that does nothing:

| Method | Called | Return |
|---|---|---|
| `secure_salt(&self, salt: String) -> impl Future<Output = Result<String, Self::Error>> + Send` | in `generate_challenge()`, on the random salt, before the HMAC | the salt sent to the browser; it is the key of the HMAC |
| `anti_replay(&self, hash: &str) -> impl Future<Output = Result<bool, Self::Error>> + Send` | first in `verify_solution()` | `Ok(false)` refuses a challenge already answered |
| `pre_check_validity(&self, salt: &str) -> impl Future<Output = Result<bool, Self::Error>> + Send` | after `anti_replay()` | `Ok(false)` refuses a salt not issued here, or too old |

`Err` is for what could not be checked (the store does not answer, a key is missing): `generate_challenge()` and `verify_solution()` answer it as it is, nothing is accepted and nothing is refused.

They are asynchronous because the one captcha serves every request: what they keep (salts already answered) lives in a shared store, read through the network. The salt answered by `secure_salt()` travels in the challenge and comes back in the form line: it must not contain `:` (`Captcha::unserialize_solution` splits on it).

In an implementation they are written `async fn`:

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

The fields of the type are what it needs (a connection, a key): the crate imposes none, and no constructor. An extension point that cannot answer (the store is down) answers `Err`: it does not decide between a refusal and an agreement.

`generate_challenge()` and `verify_solution()` can be redefined too, with the public functions `compute_hash`, `is_same_hash`, `random_salt` and `random_secret_number` (`src/captcha.rs`): the contract — key = salt, message = number in decimal — stays the one of `compute_hash`.

The tests show each point redefined alone: `SecuredSaltCaptcha`, `AlreadyAnsweredCaptcha`, `UnknownSaltCaptcha`, and a captcha whose store does not answer, `SilentStoreCaptcha` (`tests/captcha.rs`).

## Changing the crate

In this order:

1. A change of the contract (HMAC order, line format, JSON of the routes) is made in `blackcube/lockbot`, `@blackcube/nestjs-lockbot` and `@blackcube/lockbot` in the same release; take new challenges from the PHP for `REFERENCE_SOLUTIONS` (`tests/captcha.rs`).
2. Change `src/`.
3. `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test`: every reference challenge stays verified, every example of `docs/` compiles.
4. Document it in the page of `docs/` and the part of `llm-doc/` it belongs to, and in `README.md` if the table of topics changes.

Conventions of the existing code to copy: explicit comparisons (`== true`, `== false`, never `!`; `bool_comparison` is allowed in `Cargo.toml` for that), `match` on a boolean rather than `if … else`, one exit per function, names that carry their context (`secured_salt`, `named_algorithm`), a doc comment that states the rule, lines of 120 characters (`rustfmt.toml`).

## Not extensible

| Element | Reason |
|---|---|
| algorithms | the four values of `Algorithm`; the browser side has the same four |
| HMAC order | key = salt, message = number: the browser side depends on it |
| form line | `<salt>:<hash>:<solution>:<algorithm>`, written by the browser side |
| routes | none in the crate: the application writes them |
| options after start-up | `LockbotOptions` has no setter; one captcha for the application |
| `dyn Captcha` | the methods return `impl Future`: the application names its type or is generic over it |
