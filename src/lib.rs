//! A proof of work captcha: the application issues a challenge, the browser computes its way to the number behind it,
//! the application verifies it. No image, no third party. The port of `blackcube/lockbot`: the same challenges,
//! verified the same way. No web framework: the routes are the application's.

mod algorithm;
mod captcha;
mod error;
mod options;

pub use algorithm::Algorithm;
pub use captcha::{
    Captcha, Challenge, Lockbot, Solution, compute_hash, is_same_hash, random_salt, random_secret_number,
};
pub use error::LockbotError;
pub use options::{DEFAULT_MAX_SECRET_NUMBER, DEFAULT_MIN_SECRET_NUMBER, LockbotOptions};

/// The examples of the README and of the documentation, compiled by the tests.
#[cfg(doctest)]
mod documentation {
    #[doc = include_str!("../README.md")]
    struct Readme;
    #[doc = include_str!("../docs/index.md")]
    struct Index;
    #[doc = include_str!("../docs/installation.md")]
    struct Installation;
    #[doc = include_str!("../docs/captcha.md")]
    struct Captcha;
    #[doc = include_str!("../docs/routes.md")]
    struct Routes;
}
