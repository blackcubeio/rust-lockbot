# blackcube-lockbot — Captcha

Trait `Captcha` (`src/captcha.rs`), `Send + Sync`. One required method, `options()`, and one associated type, `Error: std::error::Error + Send + Sync + 'static`; all the other methods have a body. `Lockbot` (`src/captcha.rs`) implements it with nothing but its options, `Error = std::convert::Infallible`.

## Building

| Call | Answers |
|---|---|
| `LockbotOptions::new(min_secret_number: u64, max_secret_number: u64, algorithm: Algorithm)` (`src/options.rs`) | `Result<LockbotOptions, LockbotError>` |
| `LockbotOptions::default()` | 0, 1000000, `Algorithm::Sha256` |
| `Lockbot::new(options: LockbotOptions)` | `Lockbot` (`Copy`, `Clone`, `Default`, `Debug`, `PartialEq`) |
| `Lockbot::default()` | the captcha of the default options |

| Refused | Error | Message |
|---|---|---|
| a name that is not one of `Algorithm` (`"…".parse::<Algorithm>()`) | `LockbotError::UnsupportedAlgorithm(String)` | `Unsupported algorithm: <name>` |
| `min_secret_number > max_secret_number` | `LockbotError::SecretNumbersOutOfOrder(u64, u64)` | `Secret numbers must be two integers in order, got <min> and <max>` |

`LockbotOptions` is read with `min_secret_number()`, `max_secret_number()`, `algorithm()`; it has no setter.

## Methods of Captcha

| Method | Answers | Behaviour |
|---|---|---|
| `options(&self) -> &LockbotOptions` | the options | the only method a type has to write |
| `generate_challenge(&self) -> impl Future<Output = Result<Challenge, Self::Error>> + Send` | `Ok(Challenge { algorithm, salt, hash })`, or the error of `secure_salt()` | Salt = `random_salt()` (32 random bytes, 64 hexadecimal characters) through `secure_salt()`; number = `random_secret_number(options)`, both ends included, not kept; hash = `compute_hash()` with the secured salt. |
| `verify_solution(&self, salt: &str, hash: &str, solution: u64, algorithm: Option<Algorithm>) -> impl Future<Output = Result<bool, Self::Error>> + Send` | `Ok(bool)`, or the error of a check | `anti_replay(hash)`, then `pre_check_validity(salt)`, then the HMAC with the named algorithm (`None` → the one of the options) compared by `is_same_hash()`. The first `false` stops; the first error is answered as it is. |
| `unserialize_solution(&self, serialized_solution: &str) -> Option<Solution>` | `Solution { salt, hash, solution, algorithm }` or `None` | Splits on `:`; exactly 4 parts; non-empty salt and hash; number made of ASCII digits only (leading zeros accepted: `007` → 7; a sign, a space or a number beyond `u64` → `None`); algorithm read without case. |
| `anti_replay(&self, hash: &str) -> impl Future<Output = Result<bool, Self::Error>> + Send` | `Ok(true)` | first check of `verify_solution()` |
| `pre_check_validity(&self, salt: &str) -> impl Future<Output = Result<bool, Self::Error>> + Send` | `Ok(true)` | after `anti_replay()` |
| `secure_salt(&self, salt: String) -> impl Future<Output = Result<String, Self::Error>> + Send` | `Ok` of the salt unchanged | in `generate_challenge()`, before the HMAC |

The last three are the extension points (see `extension.md`). The trait has to be in scope to call the methods: `use blackcube_lockbot::Captcha;`.

## Functions

`src/captcha.rs`, public, for a captcha that redefines `generate_challenge()` or `verify_solution()`.

| Function | Role |
|---|---|
| `compute_hash(algorithm: Algorithm, salt: &str, secret_number: u64) -> String` | the HMAC of the contract, hexadecimal, lower case |
| `is_same_hash(expected_hash: &str, received_hash: &str) -> bool` | `false` when the lengths differ, else a constant time comparison (`subtle`); the case counts |
| `random_salt() -> String` | 32 random bytes in hexadecimal |
| `random_secret_number(options: &LockbotOptions) -> u64` | a number of the range, both ends included |

The random values come from the thread generator of `rand` (`rand::fill`, `rand::random_range`), a ChaCha generator seeded by the operating system.

## Challenge and Solution

`src/captcha.rs`. Public fields, `Serialize` and `Deserialize`.

| Struct | Fields | JSON |
|---|---|---|
| `Challenge` | `algorithm: Algorithm`, `salt: String`, `hash: String` | `{"algorithm":"sha256","salt":"…","hash":"…"}` |
| `Solution` | `salt: String`, `hash: String`, `solution: u64`, `algorithm: Algorithm` | `{"salt":"…","hash":"…","solution":19,"algorithm":"sha256"}` |

`solution` is read from a JSON number, not from a string. A `Solution` whose algorithm is unknown is not deserialized.

## The form line

`<salt>:<hash>:<solution>:<algorithm>`, written by `stringifySolution()` of `@blackcube/lockbot` and by the `lockbot-security` attribute of `@blackcube/aurelia-lockbot`. Read back, then verified with the algorithm it names:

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

## Algorithm

`enum Algorithm` (`src/algorithm.rs`): `Sha1`, `Sha256` (the `Default`), `Sha384`, `Sha512`. `Copy`, `Eq`, `Hash`.

| Member | Role |
|---|---|
| `Algorithm::ALL` | the four algorithms |
| `as_str(self) -> &'static str` | the name sent to the browser: `sha1`, `sha256`, `sha384`, `sha512` |
| `Algorithm::find(algorithm_name: &str) -> Option<Algorithm>` | the algorithm of a name, case ignored |
| `FromStr` (`"SHA512".parse::<Algorithm>()`) | the same, `LockbotError::UnsupportedAlgorithm` for an unknown name |
| `Display`, `Serialize` | the name, lower case |
| `Deserialize` | a name, case ignored; an unknown name is an error |

## Do / do not

- Do pass the algorithm of the solution to `verify_solution()` when it comes from a form line or a JSON body; with `None`, the captcha verifies with its own.
- Do keep the highest secret number equal to the `max` the browser side searches up to (default 1000000 on both sides).
- Do build the captcha once, when the application starts, and share it.
- Do not treat an error as a wrong solution: a wrong solution is `Ok(false)` or `None`; `Captcha::Error` is a captcha that could not check; `LockbotError` only comes from the options.
- Do not change the HMAC order or the line format without changing the browser side and `blackcube/lockbot` in the same release.
