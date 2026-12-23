use crate::text;
use crate::{IdError, Parsed};

/// The parts of a social security number.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Nss {
    /// The first 10 digits, without the key.
    pub number: String,
    /// The last two digits. See [`compute_nss_key`].
    pub key: String,
    /// Digits 1 and 2: the last two of the year of birth, as observed.
    pub birth_year_digits: String,
}

no_digits!(Nss);

/// Reads the number that the social security gives to an insured person: 10 digits and a key of two.
///
/// Its key is checked when its rule is known for the number. See [`compute_nss_key`].
#[must_use]
pub fn parse_nss(text: &str) -> Parsed<Nss> {
    let normalized = text::compact(text);
    if normalized.len() != 12 || !text::is_digits(&normalized) {
        return Parsed::unreadable(normalized, IdError::NssLength);
    }
    let (number, given) = normalized.split_at(10);
    let wrong = key(number).is_some_and(|due| due != given);
    let parts = Nss {
        number: number.to_owned(),
        key: given.to_owned(),
        birth_year_digits: number[..2].to_owned(),
    };
    Parsed {
        error: wrong.then_some(IdError::NssKey),
        parts: Some(parts),
        normalized,
    }
}

/// The key of a social security number, from its first 10 digits: 99 less their sum, in which the
/// first, the third, the fifth, the seventh and the ninth count twice.
///
/// `None` when that sum is over 99: what the key becomes there is not known. No official text gives the
/// rule. It was found on real numbers and holds for every one that was checked.
///
/// # Errors
///
/// [`IdError::NssLength`] unless there are 10 digits.
pub fn compute_nss_key(first_10: &str) -> Result<Option<String>, IdError> {
    let digits = text::compact(first_10);
    if digits.len() != 10 || !text::is_digits(&digits) {
        return Err(IdError::NssLength);
    }
    Ok(key(&digits))
}

fn key(first_10: &str) -> Option<String> {
    let sum: u32 = first_10
        .bytes()
        .zip([2, 1].into_iter().cycle())
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum();
    99_u32.checked_sub(sum).map(|key| format!("{key:02}"))
}
