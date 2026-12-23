# houwiya

Reads and checks the identifiers of Algerian companies and people. Every parser answers with the number
`normalized`, what is wrong with it, and its **parts**: the wilaya of an RC, the account of a RIB, the birth act of a NIN.

| Identifier | Function | Checked | Parts |
|---|---|---|---|
| NIF, tax | `parse_nif` | form | core, extension |
| NIS, statistics | `parse_nis` | form | wilaya, commune, secondary suffix |
| NIN, person | `parse_nin` | key, after 10 or 11 | sex, birth year, commune, birth act, register, key |
| Social security number, person | `parse_nss` | key | number, key, birth year |
| RC, trade register | `parse_rc` | form | person or company, year, sequence, wilaya |
| RIB, bank account | `parse_rib` | key | bank, agency, account, key |
| CCP and RIP, postal account | `parse_ccp` | key | account, both keys, the one given, RIB |
| IBAN (`DZ`) | `parse_iban` | check digits | check digits, RIB |
| CNAS, employer | `parse_cnas_employer` | form | wilaya, sequence |

- **No invented check**: the NIF and the NIS hold a key whose formula is not known, so only their form is checked.
- **Observed keys, said so**: no official text gives the key of a NIN, of a social security number or of a CCP. Each rule was checked on real numbers, and a number outside what was seen is not refused on its key.
- **As people write them**: Arabic and Persian digits, `أ` and `ب` in an RC, spaces, dots, slashes, hyphens and invisible direction marks.
- **One form to store**: `normalized` is the one to compare, except for an RC and a CCP, which have several. Compare the parts of these two.
- **Never a panic**: a bad value is an answer, and a wrong key still gives the parts. No dependency.
- **The same answers in TypeScript**: the test vectors are shared with the npm package [`@bakissation/houwiya`](https://www.npmjs.com/package/@bakissation/houwiya), from its version 2.0.0 on.

## Quick setup

```sh
cargo add houwiya
```

```rust
use houwiya::{CcpKeyKind, EntityType, IdError, compute_rib_key, format_rib, lookup_wilaya, parse_ccp, parse_rc, parse_rib};

let rc = parse_rc("٢٤ ب 9000001 - 00/16");
assert!(rc.is_valid());
let parts = rc.parts.unwrap();
assert_eq!(parts.entity_type, Some(EntityType::Morale));
assert_eq!(parts.year, Some(2024));
assert_eq!(parts.wilaya, lookup_wilaya("16"));

// A wrong key is an error, and the parts are still there.
let rib = parse_rib("999 00042 1000200030 11");
assert_eq!(rib.error, Some(IdError::RibKey));
assert_eq!(rib.parts.unwrap().agency, "00042");
assert_eq!(compute_rib_key("00042", "1000200030").unwrap(), "78");
assert_eq!(format_rib("99900042100020003078"), "999 00042 1000200030 78");

// A postal account has two keys, and a bare account is printed with one or the other.
let ccp = parse_ccp("9000000001 21").parts.unwrap();
assert_eq!(parse_ccp("9000000001/61").parts.unwrap().given_key, Some(CcpKeyKind::Rib));
assert_eq!(ccp.rib.as_deref(), Some("00799999900000000161"));
```

A valid number is well formed. Nothing here tells whether it was ever given to someone. These numbers are personal
data: `Debug` prints none of them, and `normalized` should stay out of your logs too.

## Who maintains it

Built and maintained by **Abdelbaki Berkati**: [berkati.xyz](https://berkati.xyz), [@bakissation](https://github.com/bakissation).
The TypeScript twin is [bakissation/houwiya](https://github.com/bakissation/houwiya). Licence: [MIT](https://github.com/bakissation/houwiya-rs/blob/main/LICENSE).
