use crate::text;
use crate::{IdError, Parsed};

/// The parts of a NIF.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Nif {
    /// The 15 digits of the law.
    pub core: String,
    /// What follows them on papers, for an establishment: up to 5 digits.
    pub extension: Option<String>,
}

no_digits!(Nif);

/// Reads a NIF, the tax number: 15 to 20 digits.
///
/// It holds a key, but no public text says how to compute it, so the form alone is checked.
#[must_use]
pub fn parse_nif(text: &str) -> Parsed<Nif> {
    let normalized = text::compact(text);
    if !(15..=20).contains(&normalized.len()) || !text::is_digits(&normalized) {
        return Parsed::unreadable(normalized, IdError::NifLength);
    }
    let (core, extension) = normalized.split_at(15);
    let parts = Nif {
        core: core.to_owned(),
        extension: (!extension.is_empty()).then(|| extension.to_owned()),
    };
    Parsed::valid(normalized, parts)
}
