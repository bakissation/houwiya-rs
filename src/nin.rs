use crate::text;
use crate::{IdError, Parsed};

/// The sex a NIN tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Sex {
    /// The number starts with 10.
    Male,
    /// The number starts with 11.
    Female,
}

/// The parts of a NIN.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Nin {
    /// From the first two digits, when they are 10 or 11.
    pub sex: Option<Sex>,
    /// Digits 1 and 2 as given: the sex, the mention of the birth act (bis, ter, quater or
    /// presumed) and whether the birth was in Algeria or abroad.
    pub indications: String,
    /// Digits 3 to 5: the last three of the year of birth, `988` for 1988.
    pub birth_year_digits: String,
    /// Digits 6 to 9: the commune, or the country, that registered the birth.
    pub commune_code: String,
    /// Digits 10 to 14: the number of the birth act.
    pub act_number: String,
    /// Digits 15 and 16: which register of that year.
    pub register_series: String,
    /// Digits 17 and 18: the control key, which is not checked.
    pub key: String,
}

/// Reads a NIN, the national identification number of a person: 18 digits.
///
/// They are cut the way décret exécutif 23-316, art. 6, lays them out for people born in Algeria and
/// for Algerians born abroad. The decree lays out the 18 digits of other foreigners and of legal
/// persons differently, and nothing in the number says which layout it follows. It names a key and
/// gives no formula, so any key is accepted.
#[must_use]
pub fn parse_nin(text: &str) -> Parsed<Nin> {
    let normalized = text::compact(text);
    if normalized.len() != 18 || !text::is_digits(&normalized) {
        return Parsed::unreadable(normalized, IdError::NinLength);
    }
    let part = |from: usize, to: usize| normalized[from - 1..to].to_owned();
    let parts = Nin {
        sex: match &normalized[..2] {
            "10" => Some(Sex::Male),
            "11" => Some(Sex::Female),
            _ => None,
        },
        indications: part(1, 2),
        birth_year_digits: part(3, 5),
        commune_code: part(6, 9),
        act_number: part(10, 14),
        register_series: part(15, 16),
        key: part(17, 18),
    };
    Parsed::valid(normalized, parts)
}
