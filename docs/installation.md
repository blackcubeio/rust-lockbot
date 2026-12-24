# Installation

## Cargo

```toml
[dependencies]
blackcube-lockbot = "1.0"
```

Rust 1.94 or later, edition 2024. No web framework and no runtime of its own: the asynchronous methods run on the
runtime of the application. The HMAC is the one of the RustCrypto crates (`hmac`, `sha1`, `sha2`), the random numbers
come from `rand`.

```rust
use blackcube_lockbot::{Algorithm, Captcha, Challenge, Lockbot, LockbotError, LockbotOptions, Solution};
```

One entry point, the root of the crate.

## The captcha of the application

One captcha is built when the application starts, and shared: with axum, it is the state of the routes.

```rust
use blackcube_lockbot::{Algorithm, Lockbot, LockbotError, LockbotOptions};

fn captcha() -> Result<Lockbot, LockbotError> {
    let options = LockbotOptions::new(0, 500_000, Algorithm::Sha256)?;

    Ok(Lockbot::new(options))
}
```

`Lockbot::default()` is the captcha with the default options.

When the algorithm comes from the configuration of the application, its name is read with `parse()`:

```rust
use blackcube_lockbot::{Algorithm, Lockbot, LockbotError, LockbotOptions};

fn captcha(max_secret_number: u64, algorithm_name: &str) -> Result<Lockbot, LockbotError> {
    let algorithm: Algorithm = algorithm_name.parse()?;

    Ok(Lockbot::new(LockbotOptions::new(0, max_secret_number, algorithm)?))
}
```

## Options

`LockbotOptions::new(min_secret_number, max_secret_number, algorithm)`, or `LockbotOptions::default()`.

| Option | Default | Role |
|---|---|---|
| `min_secret_number` | `0` | the lowest secret number of a challenge |
| `max_secret_number` | `1000000` | the highest one; the browser side has to search up to it |
| `algorithm` | `Algorithm::Sha256` | the algorithm of the challenges |

An unknown algorithm name, or a range that is not in order, is a `LockbotError` when the options are built: the
application does not start.

| Error | Message |
|---|---|
| `LockbotError::UnsupportedAlgorithm(name)` | `Unsupported algorithm: <name>` |
| `LockbotError::SecretNumbersOutOfOrder(min, max)` | `Secret numbers must be two integers in order, got <min> and <max>` |

## Routes

The application writes the routes: see [routes.md](routes.md).

## Tests

```bash
cargo test
```

The tests need no database, no network and no environment variable.

| Reference | Cases |
|---|---|
| the reference challenges of `blackcube/lockbot` (`tests/Support/ReferenceSolutions.php`) | 3 challenges of `Captcha(0, 50, algorithm)`, `sha1`, `sha256` and `sha512`, with the number WebCrypto found for each one |

The other tests check the rules: another number or another algorithm is refused, the algorithm a solution names is
the one used, a generated challenge has exactly one solution in its range and both ends of the range are drawn, two
challenges differ, the algorithm is read without its case, what does not build, the form line and what it refuses,
the extension points, the JSON of a challenge and of a solution. `tests/routes.rs` plays the routes of
[routes.md](routes.md) on axum. A reference challenge is a measurement: it is never edited to make a test pass. A red
test means the Rust no longer agrees with the PHP.

The examples of this documentation are compiled by `cargo test`.
