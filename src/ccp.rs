use crate::rib;
use crate::text;
use crate::{IdError, Parsed};

const BANK: &str = "007";
const AGENCY: &str = "99999";

/// The parts of a CCP.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Ccp {
    /// 10 digits.
    pub account: String,
    /// The key that Algérie Poste writes after the bare account, computed from the account.
    pub ccp_key: String,
    /// The key that ends the 20-digit form, computed from the account. It is another number.
    pub rib_key: String,
    /// Whether the 20-digit form was given.
    pub bridged: bool,
    /// The 20-digit form, or RIP: 007, 99999, the account and `rib_key`. `None` when the key given is
    /// wrong, because the account may be the part that was mistyped.
    pub rib: Option<String>,
}

/// Reads a CCP, the number of a postal account, in either of its forms. Anything but digits is
/// skipped.
///
/// - Bare, the account and its CCP key: `9000000001 21`. See [`compute_ccp_key`].
/// - As a RIB, for transfers between banks: `007 99999 9000000001 61`. See
///   [`compute_rib_key`](crate::compute_rib_key).
#[must_use]
pub fn parse_ccp(text: &str) -> Parsed<Ccp> {
    let normalized = text::digits(text);
    let bridged = normalized.len() == 20;
    let number = if bridged {
        let account = normalized.strip_prefix(BANK);
        match account.and_then(|rest| rest.strip_prefix(AGENCY)) {
            Some(number) => number,
            None => return Parsed::unreadable(normalized, IdError::CcpBridge),
        }
    } else if (3..=12).contains(&normalized.len()) {
        &normalized
    } else {
        return Parsed::unreadable(normalized, IdError::CcpForm);
    };

    let (account, given) = number.split_at(number.len() - 2);
    let account = format!("{account:0>10}");
    // The keys of an account of zeros are right too, but nobody holds one.
    if account == "0000000000" {
        return Parsed::unreadable(normalized, IdError::CcpForm);
    }
    let ccp_key = key(&account);
    let rib_key = rib::key(AGENCY, &account);
    let right = given == if bridged { &rib_key } else { &ccp_key };
    let parts = Ccp {
        rib: right.then(|| format!("{BANK}{AGENCY}{account}{rib_key}")),
        account,
        ccp_key,
        rib_key,
        bridged,
    };
    Parsed {
        error: (!right).then_some(IdError::CcpKey),
        parts: Some(parts),
        normalized,
    }
}

/// The key of a bare CCP account: its digits weighted 4, 5, 6 up to 13 from the right, summed, modulo
/// 100.
///
/// No official text gives the rule. It is what open-source calculators use, and it gives the keys printed
/// for three published accounts, two of them by Algérie Poste. Those accounts have six digits at most,
/// so the weights 10 to 13 rest on the calculators alone.
///
/// # Errors
///
/// [`IdError::CcpForm`] unless the account is 1 to 10 digits.
pub fn compute_ccp_key(account: &str) -> Result<String, IdError> {
    let account = text::padded(account, 10).ok_or(IdError::CcpForm)?;
    Ok(key(&account))
}

fn key(account: &str) -> String {
    let digits = account.bytes().rev().map(|digit| u32::from(digit - b'0'));
    let sum: u32 = digits.zip(4..).map(|(digit, weight)| digit * weight).sum();
    format!("{:02}", sum % 100)
}
