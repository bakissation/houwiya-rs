use crate::text;
use crate::{IdError, Parsed, Wilaya, lookup_wilaya};

/// The parts of a NIS.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Nis {
    /// Digits 5 and 6. The place is seen on papers, not given by the decree.
    pub wilaya: Option<Wilaya>,
    /// Digits 7 and 8, the commune, on the same ground.
    pub commune_code: String,
    /// Digits 16 to 18, for a secondary establishment.
    pub secondary_suffix: Option<String>,
}

no_digits!(Nis);

/// Reads a NIS, the statistical number: 15 digits, or 18 for a secondary establishment (décret
/// 97-396, art. 4 and 5).
///
/// It holds a key, but no public text says how to compute it, so the form alone is checked.
#[must_use]
pub fn parse_nis(text: &str) -> Parsed<Nis> {
    let normalized = text::compact(text);
    if !matches!(normalized.len(), 15 | 18) || !text::is_digits(&normalized) {
        return Parsed::unreadable(normalized, IdError::NisLength);
    }
    let parts = Nis {
        wilaya: lookup_wilaya(&normalized[4..6]),
        commune_code: normalized[6..8].to_owned(),
        secondary_suffix: (normalized.len() == 18).then(|| normalized[15..].to_owned()),
    };
    Parsed::valid(normalized, parts)
}
