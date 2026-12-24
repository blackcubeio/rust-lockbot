use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize};

use crate::error::LockbotError;

/// The hash algorithms a challenge can be built with. Its name is the one sent to the client in the challenge — the
/// `Algorithm` of `blackcube/lockbot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Algorithm {
    Sha1,
    #[default]
    Sha256,
    Sha384,
    Sha512,
}

impl Algorithm {
    pub const ALL: [Algorithm; 4] = [Algorithm::Sha1, Algorithm::Sha256, Algorithm::Sha384, Algorithm::Sha512];

    /// The name sent to the client: `sha256`.
    pub fn as_str(self) -> &'static str {
        match self {
            Algorithm::Sha1 => "sha1",
            Algorithm::Sha256 => "sha256",
            Algorithm::Sha384 => "sha384",
            Algorithm::Sha512 => "sha512",
        }
    }

    /// The algorithm a name stands for, read without its case: `SHA256` is `Algorithm::Sha256`, `SHA-256` is none.
    pub fn find(algorithm_name: &str) -> Option<Algorithm> {
        let normalized_name = algorithm_name.to_lowercase();

        Algorithm::ALL
            .into_iter()
            .find(|algorithm| algorithm.as_str() == normalized_name)
    }
}

impl fmt::Display for Algorithm {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for Algorithm {
    type Err = LockbotError;

    /// The algorithm of a name, read without its case; `Unsupported algorithm: <name>` for any other name.
    fn from_str(algorithm_name: &str) -> Result<Algorithm, LockbotError> {
        Algorithm::find(algorithm_name).ok_or_else(|| LockbotError::UnsupportedAlgorithm(algorithm_name.to_owned()))
    }
}

impl<'de> Deserialize<'de> for Algorithm {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Algorithm, D::Error> {
        let algorithm_name = String::deserialize(deserializer)?;

        algorithm_name.parse().map_err(serde::de::Error::custom)
    }
}
