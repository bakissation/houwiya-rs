use crate::text;
use crate::{Parsed, Rib, parse_rib};

/// A RIB the way it is printed, `999 00042 1000200030 78`, whatever its key. Any other text gives its
/// digits.
#[must_use]
pub fn format_rib(text: &str) -> String {
    match parse_rib(text) {
        Parsed {
            parts:
                Some(Rib {
                    bank,
                    agency,
                    account,
                    key,
                }),
            ..
        } => format!("{bank} {agency} {account} {key}"),
        Parsed { normalized, .. } => normalized,
    }
}

/// An IBAN the way it is printed, in groups of four: `DZ95 9990 0042 1000 2000 3078`. The text is not
/// checked.
#[must_use]
pub fn format_iban(text: &str) -> String {
    let mut grouped = String::new();
    for (at, c) in text::compact(text).to_uppercase().chars().enumerate() {
        if at > 0 && at % 4 == 0 {
            grouped.push(' ');
        }
        grouped.push(c);
    }
    grouped
}
