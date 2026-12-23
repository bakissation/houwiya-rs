use crate::checksums::mod97;
use crate::text;
use crate::{IdError, Parsed};

/// The parts of an IBAN.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Iban {
    /// Always `DZ`.
    pub country: String,
    /// The 2 digits behind it, as given.
    pub check_digits: String,
    /// The other 20: the RIB.
    pub rib: String,
}

no_digits!(Iban);

/// Reads an Algerian IBAN: `DZ`, two check digits from 02 to 98 (ISO 13616) and the RIB.
///
/// The key of the RIB inside is not checked: give `rib` to [`parse_rib`](crate::parse_rib) for that.
/// Algeria is not in the IBAN registry of SWIFT.
#[must_use]
pub fn parse_iban(text: &str) -> Parsed<Iban> {
    let normalized = text::compact(text).to_uppercase();
    let digits = normalized
        .strip_prefix("DZ")
        .filter(|digits| digits.len() == 22 && text::is_digits(digits));
    let Some(digits) = digits else {
        return Parsed::unreadable(normalized, IdError::IbanForm);
    };
    let (check_digits, rib) = digits.split_at(2);
    let right = check_digits == compute_check_digits(rib);
    let parts = Iban {
        country: "DZ".to_owned(),
        check_digits: check_digits.to_owned(),
        rib: rib.to_owned(),
    };
    Parsed {
        normalized,
        error: (!right).then_some(IdError::IbanChecksum),
        parts: Some(parts),
    }
}

fn compute_check_digits(rib: &str) -> String {
    // "DZ00" goes behind the RIB, D counting as 13 and Z as 35.
    format!("{:02}", 98 - mod97(&format!("{rib}133500")))
}
