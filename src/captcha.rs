use std::convert::Infallible;
use std::future::Future;

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Sha256, Sha384, Sha512};
use subtle::ConstantTimeEq;

use crate::algorithm::Algorithm;
use crate::options::LockbotOptions;

/// The bytes of a salt before they are written in hexadecimal: 64 characters.
const SALT_BYTES: usize = 32;

/// A challenge, as the client receives it: `hash` is the HMAC of the secret number, written in decimal, keyed by
/// `salt`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Challenge {
    pub algorithm: Algorithm,
    pub salt: String,
    pub hash: String,
}

/// The answer of a client: the salt and the hash of its challenge, the number it found, the algorithm it used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Solution {
    pub salt: String,
    pub hash: String,
    pub solution: u64,
    pub algorithm: Algorithm,
}

/// PROOF OF WORK CAPTCHA — the port of `Captcha` (`blackcube/lockbot`, `src/Captcha.php`).
///
/// The challenge is `{ algorithm, salt, hash }` with hash = HMAC(algorithm, message: secret number, key: salt). The
/// client finds the number by trying every candidate of the range; `verify_solution` recomputes the hash with its
/// answer.
///
/// A type is a captcha as soon as it gives its options: every method has a body. [`Lockbot`] is that captcha.
/// `secure_salt`, `anti_replay` and `pre_check_validity` are the extension points: `secure_salt` when the challenge is
/// generated, then `anti_replay` and `pre_check_validity` before a solution is verified. Here they do nothing.
///
/// ONE captcha serves every request of the application: generating and verifying are asynchronous, because what an
/// extension keeps (the salts already answered) is read through the network, and the algorithm of a solution is an
/// argument of `verify_solution`, where the PHP sets it on the object first (`setAlgorithm`). That argument is an
/// [`Algorithm`]: a name that is not one never reaches the captcha, it is refused where it is read
/// (`Algorithm::find`, `unserialize_solution`, the body of a request).
///
/// A wrong solution is `Ok(false)`. An error is something else: the captcha could not check — the store of an
/// extension does not answer, its key is missing. It neither accepts nor refuses what it cannot check: the error
/// goes up to the application. [`Lockbot`] reads nothing, its error is `Infallible`.
pub trait Captcha: Send + Sync {
    /// What the captcha fails with when it cannot generate or check: the error of its extension points.
    type Error: std::error::Error + Send + Sync + 'static;

    /// The options of the captcha.
    fn options(&self) -> &LockbotOptions;

    /// A new challenge. The secret number is drawn between the two ends of the range, both included, and is not kept.
    fn generate_challenge(&self) -> impl Future<Output = Result<Challenge, Self::Error>> + Send {
        async move {
            let options = *self.options();
            let secured_salt = self.secure_salt(random_salt()).await?;
            let secret_number = random_secret_number(&options);
            let hash = compute_hash(options.algorithm(), &secured_salt, secret_number);

            Ok(Challenge {
                algorithm: options.algorithm(),
                salt: secured_salt,
                hash,
            })
        }
    }

    /// The solution verified with the algorithm it names, the one of the captcha when it names none: `anti_replay`,
    /// then `pre_check_validity`, then the hash computed again and compared. A wrong solution is `Ok(false)`.
    fn verify_solution(
        &self,
        salt: &str,
        hash: &str,
        solution: u64,
        algorithm: Option<Algorithm>,
    ) -> impl Future<Output = Result<bool, Self::Error>> + Send {
        async move {
            let named_algorithm = algorithm.unwrap_or(self.options().algorithm());

            Ok(self.anti_replay(hash).await? == true
                && self.pre_check_validity(salt).await? == true
                && is_same_hash(&compute_hash(named_algorithm, salt, solution), hash))
        }
    }

    /// Reads a solution written on one line, as a form field posts it: `<salt>:<hash>:<solution>:<algorithm>` — the
    /// `stringifySolution` of `@blackcube/lockbot`. `None` when the line is not a solution: not four parts, empty salt
    /// or hash, number that is not a positive integer, unknown algorithm.
    fn unserialize_solution(&self, serialized_solution: &str) -> Option<Solution> {
        let solution_parts: Vec<&str> = serialized_solution.split(':').collect();

        match solution_parts.as_slice() {
            [salt, hash, number, algorithm_name] if salt.is_empty() == false && hash.is_empty() == false => {
                match (parse_digits(number), Algorithm::find(algorithm_name)) {
                    (Some(solution), Some(algorithm)) => Some(Solution {
                        salt: (*salt).to_owned(),
                        hash: (*hash).to_owned(),
                        solution,
                        algorithm,
                    }),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Called first when a solution is verified: `false` refuses a challenge that has already been answered.
    fn anti_replay(&self, _hash: &str) -> impl Future<Output = Result<bool, Self::Error>> + Send {
        async { Ok(true) }
    }

    /// Called after `anti_replay`: `false` refuses a salt this server did not issue, or issued too long ago.
    fn pre_check_validity(&self, _salt: &str) -> impl Future<Output = Result<bool, Self::Error>> + Send {
        async { Ok(true) }
    }

    /// Called when a challenge is generated: turns the random salt into the one sent to the client.
    fn secure_salt(&self, salt: String) -> impl Future<Output = Result<String, Self::Error>> + Send {
        async move { Ok(salt) }
    }
}

/// THE CAPTCHA of `blackcube/lockbot` as it is: it verifies that the work was done, nothing more.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lockbot {
    options: LockbotOptions,
}

impl Lockbot {
    pub fn new(options: LockbotOptions) -> Lockbot {
        Lockbot { options }
    }
}

impl Captcha for Lockbot {
    type Error = Infallible;

    fn options(&self) -> &LockbotOptions {
        &self.options
    }
}

/// The hash of a challenge: the number written in decimal, keyed by the salt as it is written.
pub fn compute_hash(algorithm: Algorithm, salt: &str, secret_number: u64) -> String {
    let key = salt.as_bytes();
    let message = secret_number.to_string();

    match algorithm {
        Algorithm::Sha1 => hmac_hex::<Hmac<Sha1>>(key, message.as_bytes()),
        Algorithm::Sha256 => hmac_hex::<Hmac<Sha256>>(key, message.as_bytes()),
        Algorithm::Sha384 => hmac_hex::<Hmac<Sha384>>(key, message.as_bytes()),
        Algorithm::Sha512 => hmac_hex::<Hmac<Sha512>>(key, message.as_bytes()),
    }
}

/// The comparison of the PHP (`hash_equals`): the time it takes does not tell where the two hashes differ.
pub fn is_same_hash(expected_hash: &str, received_hash: &str) -> bool {
    expected_hash.len() == received_hash.len() && bool::from(expected_hash.as_bytes().ct_eq(received_hash.as_bytes()))
}

/// A salt as the PHP draws it: 32 random bytes in hexadecimal.
pub fn random_salt() -> String {
    let mut salt = [0u8; SALT_BYTES];

    rand::fill(&mut salt[..]);

    hex::encode(salt)
}

/// A secret number between the two ends of the range of the options, both included.
pub fn random_secret_number(options: &LockbotOptions) -> u64 {
    rand::random_range(options.min_secret_number()..=options.max_secret_number())
}

fn hmac_hex<M: Mac + hmac::digest::KeyInit>(key: &[u8], message: &[u8]) -> String {
    // HMAC takes a key of any length
    let mut mac = <M as hmac::digest::KeyInit>::new_from_slice(key).expect("a key of any length");

    mac.update(message);

    hex::encode(mac.finalize().into_bytes())
}

/// A number as a form posts it: digits, nothing else — the `ctype_digit` of the PHP.
fn parse_digits(number: &str) -> Option<u64> {
    match number.is_empty() == false && number.bytes().all(|digit| digit.is_ascii_digit()) {
        true => number.parse().ok(),
        false => None,
    }
}
