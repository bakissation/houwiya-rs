//! The cases of `vectors/*.json`, which the npm package runs too (`vectors/check.mjs`).

use std::fs;
use std::path::Path;

use houwiya::{
    CcpKeyKind, CnasEmployer, EntityType, IdError, Parsed, Sex, Wilaya, compute_ccp_key,
    compute_nin_key, compute_nss_key, compute_rib_key, format_iban, format_rib, lookup_wilaya,
    parse_ccp, parse_cnas_employer, parse_iban, parse_nif, parse_nin, parse_nis, parse_nss,
    parse_rc, parse_rib,
};
use serde_json::{Value, json};

const FILES: [&str; 5] = ["business", "person", "banking", "wilaya", "format"];

#[test]
fn every_case() {
    let mut faults = Vec::new();
    for file in FILES {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("vectors/{file}.json"));
        let vectors: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let cases = vectors["cases"].as_array().unwrap();
        assert!(!cases.is_empty(), "{file} has no case");
        for case in cases {
            let got = answer(case["fn"].as_str().unwrap(), &case["args"]);
            if got != case["expect"] {
                faults.push(format!("{file}: got {got} for {case}"));
            }
        }
        println!("{file}: {} cases", cases.len());
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

fn answer(function: &str, args: &Value) -> Value {
    let arg = |name: &str| args[name].as_str().unwrap();
    let text = || arg("text");
    match function {
        "parseNif" => read(
            parse_nif(text()),
            |nif| json!({ "core": nif.core, "extension": nif.extension }),
        ),
        "parseNis" => read(parse_nis(text()), |nis| {
            json!({
                "wilaya": nis.wilaya.map(wilaya),
                "communeCode": nis.commune_code,
                "secondarySuffix": nis.secondary_suffix,
            })
        }),
        "parseNin" => read(parse_nin(text()), |nin| {
            let sex = nin.sex.map(|sex| match sex {
                Sex::Male => "male",
                Sex::Female => "female",
                _ => panic!("unknown sex {sex:?}"),
            });
            json!({
                "sex": sex,
                "indications": nin.indications,
                "birthYearDigits": nin.birth_year_digits,
                "communeCode": nin.commune_code,
                "actNumber": nin.act_number,
                "registerSeries": nin.register_series,
                "key": nin.key,
            })
        }),
        "parseNss" => read(parse_nss(text()), |nss| {
            json!({
                "number": nss.number,
                "key": nss.key,
                "birthYearDigits": nss.birth_year_digits,
            })
        }),
        "parseRc" => read(parse_rc(text()), |rc| {
            let entity_type = rc.entity_type.map(|entity_type| match entity_type {
                EntityType::Physique => "physique",
                EntityType::Morale => "morale",
                _ => panic!("unknown letter {entity_type:?}"),
            });
            json!({
                "entityType": entity_type,
                "year": rc.year,
                "sequence": rc.sequence,
                "wilaya": rc.wilaya.map(wilaya),
            })
        }),
        "parseCnasEmployer" => read(
            parse_cnas_employer(text()),
            |employer: CnasEmployer| json!({ "wilaya": employer.wilaya.map(wilaya), "sequence": employer.sequence }),
        ),
        "parseRib" => read(parse_rib(text()), |rib| {
            json!({
                "bank": rib.bank,
                "agency": rib.agency,
                "account": rib.account,
                "key": rib.key,
            })
        }),
        "parseCcp" => read(parse_ccp(text()), |ccp| {
            let given_key = ccp.given_key.map(|kind| match kind {
                CcpKeyKind::Ccp => "ccp",
                CcpKeyKind::Rib => "rib",
                _ => panic!("unknown key {kind:?}"),
            });
            json!({
                "account": ccp.account,
                "ccpKey": ccp.ccp_key,
                "ribKey": ccp.rib_key,
                "givenKey": given_key,
                "bridged": ccp.bridged,
                "rib": ccp.rib,
            })
        }),
        "parseIban" => read(parse_iban(text()), |iban| {
            json!({
                "country": iban.country,
                "checkDigits": iban.check_digits,
                "rib": iban.rib,
            })
        }),
        "computeRibKey" => computed(compute_rib_key(arg("agency"), arg("account"))),
        "computeNinKey" => computed(compute_nin_key(arg("first16"))),
        "computeNssKey" => match compute_nss_key(arg("first10")) {
            Ok(key) => json!({ "value": key }),
            Err(error) => computed(Err(error)),
        },
        "computeCcpKey" => computed(compute_ccp_key(arg("account"))),
        "lookupWilaya" => json!({ "value": lookup_wilaya(arg("code")).map(wilaya) }),
        "formatRib" => json!({ "value": format_rib(text()) }),
        "formatIban" => json!({ "value": format_iban(text()) }),
        _ => panic!("unknown function {function}"),
    }
}

/// The parts that are there beside `normalized` and `error`, as the npm package gives them.
fn read<P>(parsed: Parsed<P>, parts: impl Fn(P) -> Value) -> Value {
    assert_eq!(parsed.is_valid(), parsed.error.is_none());
    let mut all = parsed.parts.map_or_else(|| json!({}), parts);
    all["normalized"] = json!(parsed.normalized);
    all["error"] = json!(parsed.error.map(IdError::message));
    all.as_object_mut()
        .unwrap()
        .retain(|_, value| !value.is_null());
    all
}

fn computed(key: Result<String, IdError>) -> Value {
    match key {
        Ok(key) => json!({ "value": key }),
        Err(error) => json!({ "error": error.to_string() }),
    }
}

fn wilaya(wilaya: Wilaya) -> Value {
    json!({ "code": wilaya.code, "name": wilaya.name })
}
