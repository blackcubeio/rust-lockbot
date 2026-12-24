# blackcube-lockbot — Integration

## Split

- Crate: the `Captcha`, `Lockbot`, the options, the algorithm, the structs of the JSON. No route, no web framework, no storage.
- Application: the options, the routes and their paths, the validation of the bodies, the form and its field, and — for a stricter captcha — the type that implements `Captcha` and where it keeps what it remembers.

## Installation

```toml
[dependencies]
blackcube-lockbot = "1.0"
```

The crate ships `src/`, `tests/`, `docs/`, `llm-doc/`, `README.md` and `CHANGELOG.md` (`Cargo.toml` `include`).

## The captcha of the application

Built once, when the application starts; an error stops the start.

```rust
use blackcube_lockbot::{Algorithm, Lockbot, LockbotError, LockbotOptions};

fn captcha(max_secret_number: u64, algorithm_name: &str) -> Result<Lockbot, LockbotError> {
    let algorithm: Algorithm = algorithm_name.parse()?;

    Ok(Lockbot::new(LockbotOptions::new(0, max_secret_number, algorithm)?))
}
```

## Routes

The application writes them. With axum, the captcha is the state: `Lockbot` is `Copy`; a captcha that holds a connection goes in an `Arc`.

```rust
use std::convert::Infallible;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Json, Router};
use blackcube_lockbot::{Captcha, Challenge, Lockbot, Solution};
use serde::Serialize;

#[derive(Serialize)]
struct Verdict {
    captcha: bool,
}

async fn challenge(State(captcha): State<Lockbot>) -> Result<Json<Challenge>, Infallible> {
    Ok(Json(captcha.generate_challenge().await?))
}

async fn solution(
    State(captcha): State<Lockbot>,
    Json(solution): Json<Solution>,
) -> Result<Json<Verdict>, Infallible> {
    let is_verified = captcha
        .verify_solution(&solution.salt, &solution.hash, solution.solution, Some(solution.algorithm))
        .await?;

    Ok(Json(Verdict { captcha: is_verified }))
}

fn routes(captcha: Lockbot) -> Router {
    Router::new()
        .route("/lockbot/challenge", get(challenge))
        .route("/lockbot/solution", post(solution))
        .with_state(captcha)
}
```

With `Lockbot` the error of a route is `Infallible`. With a captcha of the application, `captcha.generate_challenge().await` and `verify_solution(…).await` can be `Err(C::Error)`: the route maps it to the answer the application chooses (`StatusCode::INTERNAL_SERVER_ERROR`), never to a verdict.

The answers match the handlers of `blackcube/lockbot`: the challenge as JSON; the verdict `{"captcha": bool}`, status 200. The body of the verdict route is `{algorithm, salt, hash, solution}`, `solution` a number (`verifySolution()` of `@blackcube/lockbot`). A body that is not a `Solution` (missing field, number in a string, unknown algorithm) is refused by the `Json` extractor of axum with 422, before the route; the browser side throws on a status that is not 2xx, and never sends such a body. The paths are the application's; the browser side receives them as URLs.

The route of the form reads its field with `unserialize_solution()`: see `captcha.md`.

## Browser side

| Browser | This crate |
|---|---|
| `getChallenge(url)` | a `GET` route answering `generate_challenge()` |
| `solveChallenge(challenge, max)` | `max` = the highest secret number of the options |
| `stringifySolution(solution)` → form field | `unserialize_solution()` + `verify_solution(…, Some(solution.algorithm))` in the route of the form |
| `verifySolution(url, solution)` (JSON) | a `POST` route answering `{"captcha": verify_solution(…)}` |

## Differences with blackcube/lockbot and @blackcube/nestjs-lockbot

| | PHP | NestJS | Rust |
|---|---|---|---|
| captcha | class `Captcha`, extended | class `Captcha`, extended | trait `Captcha` with bodies, implemented; `Lockbot` is the plain one |
| instance | built by the container | one, global, shared by every request | one, built by the application, shared by every request |
| options | constructor arguments | `ILockbotOptions` | `LockbotOptions`, checked when built |
| algorithm of a solution | `setAlgorithm()` on the instance, then `verifySolution()` | fourth argument of `verifySolution()`, a name | fourth argument of `verify_solution()`, an `Option<Algorithm>` |
| asynchronous | no | `generateChallenge`, `verifySolution`, the three extension points | the same five |
| a captcha that cannot check | an exception of the extension | an exception of the extension (a rejected promise) | `Err(Captcha::Error)` from the same five; `Infallible` for `Lockbot` |
| range out of order | `ValueError` at the first `generateChallenge()` | thrown when the `Captcha` is built | `LockbotError` from `LockbotOptions::new()` |
| unknown algorithm in a solution | `InvalidArgumentException` from `setAlgorithm()`, caught and logged by `LockbotSolutionHandler` | `false` and a warning in the log | cannot reach `verify_solution()`: refused by `Algorithm::find`, `parse`, `unserialize_solution`, `Deserialize` |
| secret numbers | PHP integers | safe integers of JavaScript | `u64` |
| routes | two PSR-15 handlers | none: the controllers of the application | none: the routes of the application |
| log | the handler logs a refused algorithm | the captcha logs a refused algorithm | none |

## Tests

- `cargo test`. `tests/captcha.rs`: 18 tests on 2026-12-24; `tests/routes.rs`: 4 tests on axum (`tower::ServiceExt::oneshot`, no server); 12 examples of `README.md` and `docs/` compiled (`mod documentation` of `src/lib.rs`). No network, no environment variable, no mock.
- Reference: `REFERENCE_SOLUTIONS` (`tests/captcha.rs`), 3 challenges of `Captcha(0, 50, algorithm)->generateChallenge()` of `blackcube/lockbot` — `sha1` → 25, `sha256` → 19, `sha512` → 3 — with the number its `verifySolution()` accepted. The same challenges as `tests/Support/ReferenceSolutions.php` of the PHP package and the tests of `@blackcube/nestjs-lockbot` and `@blackcube/lockbot`.
- `reference_hash()` of `tests/captcha.rs` writes the HMAC of the contract without the crate: what a client finds for a generated challenge.
- The extension points are redefined one by one (`SecuredSaltCaptcha`, `AlreadyAnsweredCaptcha`, `UnknownSaltCaptcha`); `SilentStoreCaptcha` answers an error from its store: `verify_solution()` and `generate_challenge()` answer that error.

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

A reference challenge is a measurement, not an expectation written by hand: never edit one to make a test pass. A red test means the Rust no longer agrees with the PHP.
