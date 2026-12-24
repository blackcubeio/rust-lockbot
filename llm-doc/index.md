# blackcube-lockbot — LLM index

**Role:** proof of work captcha that a Rust application adds to itself: the `Captcha` (generate a challenge `{algorithm, salt, hash}`, verify a solution, read back the line a form posts) and `Lockbot`, the captcha as it is. Not a server and no web framework: the application declares the routes and the form. The browser side is `@blackcube/lockbot` (service) or `@blackcube/aurelia-lockbot` (attribute on the form); the same captcha for Yii3 is `blackcube/lockbot`, for NestJS `@blackcube/nestjs-lockbot`.

## Crate card

| | |
|---|---|
| Crate | `blackcube-lockbot`, edition 2024, `rust-version` 1.94 (`Cargo.toml`) |
| Entry point | the root of the crate only (`src/lib.rs`): `Captcha`, `Lockbot`, `LockbotOptions`, `Algorithm`, `Challenge`, `Solution`, `LockbotError`, functions `compute_hash`, `is_same_hash`, `random_salt`, `random_secret_number`, constants `DEFAULT_MIN_SECRET_NUMBER`, `DEFAULT_MAX_SECRET_NUMBER` |
| Captcha | trait `Captcha`, struct `Lockbot`, structs `Challenge` and `Solution` (`src/captcha.rs`) |
| Options | `LockbotOptions` (`src/options.rs`) |
| Algorithm | `enum Algorithm` (`src/algorithm.rs`) |
| Errors | `LockbotError` (`src/error.rs`): only when the options or an algorithm name are read. `Captcha::Error`: the error of a captcha that could not generate or check, `Infallible` for `Lockbot` |
| Defaults | range 0 to 1000000 (`DEFAULT_MIN_SECRET_NUMBER`, `DEFAULT_MAX_SECRET_NUMBER`), `Algorithm::Sha256` |
| Requires | `hmac`, `sha1`, `sha2`, `subtle`, `hex`, `rand`, `serde`, `thiserror`; no web framework, no runtime |
| Same captcha elsewhere | `blackcube/lockbot` (Yii3 handlers, Packagist, GitHub `blackcubeio/lockbot`), `@blackcube/nestjs-lockbot` (npm, GitHub `blackcubeio/nestjs-lockbot`) |
| Browser side | `@blackcube/lockbot` (npm, GitHub `blackcubeio/nodejs-lockbot`), `@blackcube/aurelia-lockbot` (npm, GitHub `blackcubeio/aurelia-lockbot`) |
| License | BSD-3-Clause |

## Rules

- The contract: `hash = HMAC(algorithm, key: salt, message: number in decimal)`, hexadecimal, lower case — `compute_hash()` (`src/captcha.rs`). The salt is the KEY, as it is written (its characters, not the bytes they stand for); the number in decimal is the MESSAGE. The browser side and the PHP use the same order; reversing it breaks every client.
- The algorithm is one of `Algorithm`, read without its case (`Algorithm::find`, `FromStr`, `Deserialize`, in `src/algorithm.rs`). Anything else, WebCrypto names (`SHA-256`) included, is `LockbotError::UnsupportedAlgorithm` (`Unsupported algorithm: <name>`) from `parse()`, `None` from `find()` and from `unserialize_solution()`, a deserialization error in a `Solution`.
- The algorithm of a solution is the fourth argument of `verify_solution()`, an `Option<Algorithm>`: `None` is the one of the captcha. A captcha never changes after it is built: `LockbotOptions` has no setter.
- A wrong solution is `Ok(false)`, never an error: `verify_solution()` → `Result<bool, Self::Error>`, `unserialize_solution()` → `Option<Solution>`.
- An error is "could not check": `generate_challenge()` and `verify_solution()` answer the error of an extension point (`Captcha::Error`) as it is. Never turn it into `false` (a refusal) or `true`: the application answers it, 500 most of the time. `Lockbot` has `Error = Infallible`: `let Ok(value) = …;` or `?` in a function that returns `Result<_, Infallible>`.
- `anti_replay()` then `pre_check_validity()` run BEFORE the HMAC; either `false` refuses without computing it (`Captcha::verify_solution`).
- The range is checked when `LockbotOptions::new()` is called: `min > max` → `LockbotError::SecretNumbersOutOfOrder` (`Secret numbers must be two integers in order, got <min> and <max>`). The numbers are `u64`.
- `generate_challenge()`, `verify_solution()` and the three extension points are asynchronous (`impl Future<Output = Result<_, Self::Error>> + Send`); `unserialize_solution()` and `options()` are not.
- `Captcha` is a trait whose methods return `impl Future`: it is not used as `dyn Captcha`. The application names its type (`State<Lockbot>`, `State<Arc<MyCaptcha>>`) or is generic over `C: Captcha`.
- The crate declares no route.

## Parts

| File | Content | Read when |
|---|---|---|
| `captcha.md` | `Captcha`, `Lockbot`, `LockbotOptions`, `Algorithm`, `Challenge`, `Solution`: the methods, the contract, the form line, the JSON, the functions. | before generating or verifying a challenge |
| `integration.md` | Installation, the captcha of the application, the routes with axum, the browser side, the differences with the PHP and the NestJS, the tests and their references. | before plugging the crate in or running its tests |
| `extension.md` | What extends (the three extension points, a type of the application that implements `Captcha`), what does not, how a change is made. | before changing or extending the crate |
