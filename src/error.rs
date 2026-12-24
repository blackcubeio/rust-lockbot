/// What does not make a captcha: the application does not start with a captcha that cannot give a challenge.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LockbotError {
    #[error("Unsupported algorithm: {0}")]
    UnsupportedAlgorithm(String),
    #[error("Secret numbers must be two integers in order, got {0} and {1}")]
    SecretNumbersOutOfOrder(u64, u64),
}
