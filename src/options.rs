use crate::algorithm::Algorithm;
use crate::error::LockbotError;

/// The lowest secret number of a challenge when the application gives none — the default of `blackcube/lockbot`.
pub const DEFAULT_MIN_SECRET_NUMBER: u64 = 0;

/// The highest secret number of a challenge when the application gives none — the default of `blackcube/lockbot`.
pub const DEFAULT_MAX_SECRET_NUMBER: u64 = 1_000_000;

/// What the application tells the captcha. Everything has a default: `LockbotOptions::default()` is a captcha.
///
/// The options are checked when they are built and never change: a captcha holds options it can give a challenge
/// with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockbotOptions {
    min_secret_number: u64,
    max_secret_number: u64,
    algorithm: Algorithm,
}

impl LockbotOptions {
    /// `min_secret_number` and `max_secret_number` are the range of the secret number of a challenge, both included:
    /// the work asked to the client. A range that is not in order is refused.
    pub fn new(
        min_secret_number: u64,
        max_secret_number: u64,
        algorithm: Algorithm,
    ) -> Result<LockbotOptions, LockbotError> {
        match min_secret_number > max_secret_number {
            true => Err(LockbotError::SecretNumbersOutOfOrder(
                min_secret_number,
                max_secret_number,
            )),
            false => Ok(LockbotOptions {
                min_secret_number,
                max_secret_number,
                algorithm,
            }),
        }
    }

    /// The lowest secret number of a challenge: 0 by default.
    pub fn min_secret_number(&self) -> u64 {
        self.min_secret_number
    }

    /// The highest secret number of a challenge — the work asked to the client: 1 000 000 by default.
    pub fn max_secret_number(&self) -> u64 {
        self.max_secret_number
    }

    /// The hash algorithm of the challenges: `sha256` by default.
    pub fn algorithm(&self) -> Algorithm {
        self.algorithm
    }
}

impl Default for LockbotOptions {
    fn default() -> LockbotOptions {
        LockbotOptions {
            min_secret_number: DEFAULT_MIN_SECRET_NUMBER,
            max_secret_number: DEFAULT_MAX_SECRET_NUMBER,
            algorithm: Algorithm::default(),
        }
    }
}
