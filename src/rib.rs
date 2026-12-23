use crate::checksums::mod97;
use crate::text;
use crate::{IdError, Parsed};

/// The parts of a RIB.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Rib {
    /// 3 digits, 007 for Algérie Poste.
    pub bank: String,
    /// 5 digits.
    pub agency: String,
    /// 10 digits.
    pub account: String,
    /// The last 2 digits, as given.
    pub key: String,
}

no_digits!(Rib);

/// Reads a RIB, the number of a bank account: bank, agency, account and key, 20 digits. Anything
/// else in the text is skipped.
#[must_use]
pub fn parse_rib(text: &str) -> Parsed<Rib> {
    let normalized = text::digits(text);
    if normalized.len() != 20 {
        return Parsed::unreadable(normalized, IdError::RibLength);
    }
    let parts = Rib {
        bank: normalized[..3].to_owned(),
        agency: normalized[3..8].to_owned(),
        account: normalized[8..18].to_owned(),
        key: normalized[18..].to_owned(),
    };
    let right = parts.key == key(&parts.agency, &parts.account);
    Parsed {
        normalized,
        error: (!right).then_some(IdError::RibKey),
        parts: Some(parts),
    }
}

/// The key of a RIB, from 01 to 97: agency, account and key, read as one number, divide by 97. The
/// bank plays no part, unlike in a French RIB.
///
/// # Errors
///
/// [`IdError::RibLength`] unless the agency is 1 to 5 digits and the account 1 to 10.
pub fn compute_rib_key(agency: &str, account: &str) -> Result<String, IdError> {
    let agency = text::padded(agency, 5).ok_or(IdError::RibLength)?;
    let account = text::padded(account, 10).ok_or(IdError::RibLength)?;
    Ok(key(&agency, &account))
}

/// `agency` and `account` are digits, at their full width.
pub(crate) fn key(agency: &str, account: &str) -> String {
    format!("{:02}", 97 - mod97(&format!("{agency}{account}00")))
}
