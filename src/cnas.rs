use crate::text;
use crate::{IdError, Parsed, Wilaya, lookup_wilaya};

/// The parts of a CNAS employer number.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct CnasEmployer {
    /// From the first two digits.
    pub wilaya: Option<Wilaya>,
    /// The other eight.
    pub sequence: String,
}

no_digits!(CnasEmployer);

/// Reads the number the CNAS gives to an employer: 10 digits, often written `16.900.000.01`. The form
/// alone is checked.
#[must_use]
pub fn parse_cnas_employer(text: &str) -> Parsed<CnasEmployer> {
    let normalized = text::digits(text);
    if normalized.len() != 10 {
        return Parsed::unreadable(normalized, IdError::CnasLength);
    }
    let (wilaya, sequence) = normalized.split_at(2);
    let parts = CnasEmployer {
        wilaya: lookup_wilaya(wilaya),
        sequence: sequence.to_owned(),
    };
    Parsed::valid(normalized, parts)
}
