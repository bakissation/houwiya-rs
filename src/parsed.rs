use core::fmt;

use crate::IdError;

/// These numbers are personal data: `Debug`, which ends up in logs, never prints one.
macro_rules! no_digits {
    ($type:ident) => {
        impl core::fmt::Debug for $type {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.debug_struct(stringify!($type)).finish_non_exhaustive()
            }
        }
    };
}

/// What was read of an identifier. A bad value is an answer, not a failure: a wrong key still gives
/// the parts.
///
/// Its `Debug` gives the length and the error, never the number.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Parsed<P> {
    /// ASCII digits and capitals, without separators: the form to store and compare.
    ///
    /// Not for an RC or a CCP, where one number has several forms. An RC keeps its order and its
    /// separators, and a CCP is as long as it was given. Compare the parts of these two.
    pub normalized: String,
    /// What is wrong, or nothing.
    pub error: Option<IdError>,
    /// The parts, when the text has the form to be cut into them.
    pub parts: Option<P>,
}

impl<P> Parsed<P> {
    /// Whether nothing is wrong with the form, nor with the key where its rule is known.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.error.is_none()
    }

    pub(crate) const fn valid(normalized: String, parts: P) -> Self {
        Self {
            normalized,
            error: None,
            parts: Some(parts),
        }
    }

    pub(crate) const fn unreadable(normalized: String, error: IdError) -> Self {
        Self {
            normalized,
            error: Some(error),
            parts: None,
        }
    }
}

impl<P> fmt::Debug for Parsed<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Parsed")
            .field("length", &self.normalized.chars().count())
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}
