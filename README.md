# blackcube-lockbot

Proof of work captcha: the application issues a challenge, the browser computes its way to the number behind it, the
application verifies it. No image, no third party. The crate gives the `Captcha`; the routes stay the application's.
The Rust port of `blackcube/lockbot`. No web framework.

Documentation: [docs/](https://github.com/blackcubeio/rust-lockbot/blob/main/docs/index.md) for developers,
[llm-doc/](https://github.com/blackcubeio/rust-lockbot/blob/main/llm-doc/index.md) for LLMs — both shipped in the
crate.

## Installation

```toml
[dependencies]
blackcube-lockbot = "1.0"
```

## Usage

```rust
use std::convert::Infallible;

use blackcube_lockbot::{Algorithm, Captcha, Challenge, Lockbot, LockbotError, LockbotOptions};

fn captcha() -> Result<Lockbot, LockbotError> {
    Ok(Lockbot::new(LockbotOptions::new(0, 1_000_000, Algorithm::Sha256)?))
}

/// What the route of the challenge answers, as JSON: `{"algorithm": …, "salt": …, "hash": …}`.
async fn challenge(captcha: &Lockbot) -> Result<Challenge, Infallible> {
    captcha.generate_challenge().await
}

/// The field of the form: `<salt>:<hash>:<solution>:<algorithm>`.
async fn is_human(captcha: &Lockbot, line: &str) -> Result<bool, Infallible> {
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

`Lockbot` cannot fail: its error is `Infallible`. A captcha of the application that keeps the challenges already
answered in a store fails when the store does not answer, with its own error.

| Topic | | |
|---|---|---|
| Captcha | `generate_challenge`, `verify_solution`, `unserialize_solution`; extending it; the differences with the PHP | [docs/captcha.md](https://github.com/blackcubeio/rust-lockbot/blob/main/docs/captcha.md) |
| Routes | the challenge, the form, the verdict: what the routes of the application answer, with axum | [docs/routes.md](https://github.com/blackcubeio/rust-lockbot/blob/main/docs/routes.md) |

## Related packages

| Package | |
|---|---|
| [`blackcube/lockbot`](https://packagist.org/packages/blackcube/lockbot) ([GitHub](https://github.com/blackcubeio/lockbot)) | the same captcha for a Yii3 application, the reference of this crate |
| [`@blackcube/nestjs-lockbot`](https://www.npmjs.com/package/@blackcube/nestjs-lockbot) ([GitHub](https://github.com/blackcubeio/nestjs-lockbot)) | the same captcha for NestJS |
| [`@blackcube/lockbot`](https://www.npmjs.com/package/@blackcube/lockbot) ([GitHub](https://github.com/blackcubeio/nodejs-lockbot)) | the browser side: a service that solves the challenge |
| [`@blackcube/aurelia-lockbot`](https://www.npmjs.com/package/@blackcube/aurelia-lockbot) ([GitHub](https://github.com/blackcubeio/aurelia-lockbot)) | the browser side for Aurelia 2: an attribute on the form |

## Tests

`cargo test`: reference challenges with the number that solves them, the same as `blackcube/lockbot`, no mock. See
[docs/installation.md](https://github.com/blackcubeio/rust-lockbot/blob/main/docs/installation.md).

## License

BSD-3-Clause, see [LICENSE.md](LICENSE.md).
