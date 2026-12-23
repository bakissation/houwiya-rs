//! What holds for every text and every number.

use houwiya::{
    IdError, WILAYAS, compute_ccp_key, compute_rib_key, format_iban, format_rib, lookup_wilaya,
    parse_ccp, parse_cnas_employer, parse_iban, parse_nif, parse_nin, parse_nis, parse_rc,
    parse_rib,
};
use proptest::prelude::*;

/// Any text, and texts made of what the parsers look for, which come close to a number.
fn text() -> impl Strategy<Value = String> {
    let telling = prop::sample::select(vec![
        "0", "1", "6", "9", "16", "00", "24", "2024", "9001", "9000001", "٣", "۷", "A", "b", "أ",
        "ب", "ا", "DZ", "dz", "007", "99999", "/", "/", "-", "-", ".", " ", "\u{a0}", "\u{85}",
        "\u{feff}", "\u{200f}", "\u{61c}", "\u{202b}", "\u{2069}", "\u{640}", "\u{654}", "é", "ß",
        "ŉ", "😀",
    ]);
    prop_oneof![
        any::<String>(),
        prop::collection::vec(telling, 0..30).prop_map(|parts| parts.concat()),
        "[0-9]{0,24}",
        "DZ[0-9]{20,24}",
    ]
}

fn digits(length: usize) -> impl Strategy<Value = String> {
    prop::collection::vec(prop::char::range('0', '9'), length)
        .prop_map(|digits| digits.into_iter().collect())
}

/// Reads the text, then its normalized form, which must give the same.
macro_rules! reads_twice {
    ($parse:ident, $text:expr) => {
        let parsed = $parse($text);
        prop_assert!(!parsed.is_valid() || parsed.parts.is_some());
        prop_assert_eq!($parse(&parsed.normalized), parsed);
    };
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        cases: 2_000,
        ..ProptestConfig::default()
    })]

    #[test]
    fn reading_never_panics(text in text(), other in text()) {
        reads_twice!(parse_nif, &text);
        reads_twice!(parse_nis, &text);
        reads_twice!(parse_nin, &text);
        reads_twice!(parse_rc, &text);
        reads_twice!(parse_cnas_employer, &text);
        reads_twice!(parse_rib, &text);
        reads_twice!(parse_ccp, &text);
        reads_twice!(parse_iban, &text);
        prop_assert_eq!(format_iban(&format_iban(&text)), format_iban(&text));
        prop_assert_eq!(parse_rib(&format_rib(&text)), parse_rib(&text));
        let _ = compute_rib_key(&text, &other);
        let _ = compute_ccp_key(&text);
        let _ = lookup_wilaya(&text);
    }

    #[test]
    fn one_key_fits_an_account(bank in digits(3), agency in digits(5), account in digits(10)) {
        let right = compute_rib_key(&agency, &account).unwrap();
        for key in 0..100 {
            let key = format!("{key:02}");
            let rib = parse_rib(&format!("{bank}{agency}{account}{key}"));
            prop_assert_eq!(rib.error, (key != right).then_some(IdError::RibKey));
            prop_assert_eq!(rib.parts.unwrap().key, key);
        }
    }

    #[test]
    fn a_bare_ccp_becomes_a_rib(account in digits(10)) {
        prop_assume!(account != "0000000000");
        let bare = parse_ccp(&format!("{account}{}", compute_ccp_key(&account).unwrap()));
        prop_assert_eq!(bare.error, None);
        let parts = bare.parts.unwrap();
        let rib = parse_rib(parts.rib.as_deref().unwrap());
        prop_assert_eq!(rib.error, None);
        prop_assert_eq!(&rib.parts.unwrap().key, &parts.rib_key);

        let bridged = parse_ccp(&rib.normalized);
        prop_assert_eq!(bridged.error, None);
        let bridged = bridged.parts.unwrap();
        prop_assert!(bridged.bridged);
        prop_assert_eq!(bridged.ccp_key, parts.ccp_key);
        prop_assert_eq!(bridged.rib, parts.rib);
    }
}

#[test]
fn rib_key_leaves_out_the_bank() {
    for bank in 0..1_000 {
        assert!(parse_rib(&format!("{bank:03}00042100020003078")).is_valid());
        // The key of a French RIB: 89 times the bank, 15 times the agency, 3 times the account.
        let french = 97 - (89 * bank + 15 * 42 + 3 * 1_000_200_030_u64) % 97;
        let rib = parse_rib(&format!("{bank:03}000421000200030{french:02}"));
        assert_eq!(rib.is_valid(), french == 78, "{bank:03}");
    }
}

#[test]
fn wilayas_are_in_order_and_found_by_code() {
    assert_eq!(WILAYAS.len(), 69);
    for (at, wilaya) in WILAYAS.iter().enumerate() {
        assert_eq!(wilaya.code, format!("{:02}", at + 1));
        assert_eq!(lookup_wilaya(wilaya.code), Some(*wilaya));
    }
}
