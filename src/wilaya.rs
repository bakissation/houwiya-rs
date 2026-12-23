/// A province: its code and its French name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Wilaya {
    /// Two digits, `16` for Alger.
    pub code: &'static str,
    /// `Alger`
    pub name: &'static str,
}

const fn wilaya(code: &'static str, name: &'static str) -> Wilaya {
    Wilaya { code, name }
}

/// The 69 wilayas, by code. Décret 84-79 of 1984 gives the codes up to 48, décrets présidentiels 21-117
/// of 2021 and 26-206 of 2026 the others.
pub const WILAYAS: &[Wilaya] = &[
    wilaya("01", "Adrar"),
    wilaya("02", "Chlef"),
    wilaya("03", "Laghouat"),
    wilaya("04", "Oum El Bouaghi"),
    wilaya("05", "Batna"),
    wilaya("06", "Béjaïa"),
    wilaya("07", "Biskra"),
    wilaya("08", "Béchar"),
    wilaya("09", "Blida"),
    wilaya("10", "Bouira"),
    wilaya("11", "Tamanrasset"),
    wilaya("12", "Tébessa"),
    wilaya("13", "Tlemcen"),
    wilaya("14", "Tiaret"),
    wilaya("15", "Tizi Ouzou"),
    wilaya("16", "Alger"),
    wilaya("17", "Djelfa"),
    wilaya("18", "Jijel"),
    wilaya("19", "Sétif"),
    wilaya("20", "Saïda"),
    wilaya("21", "Skikda"),
    wilaya("22", "Sidi Bel Abbès"),
    wilaya("23", "Annaba"),
    wilaya("24", "Guelma"),
    wilaya("25", "Constantine"),
    wilaya("26", "Médéa"),
    wilaya("27", "Mostaganem"),
    wilaya("28", "M'Sila"),
    wilaya("29", "Mascara"),
    wilaya("30", "Ouargla"),
    wilaya("31", "Oran"),
    wilaya("32", "El Bayadh"),
    wilaya("33", "Illizi"),
    wilaya("34", "Bordj Bou Arréridj"),
    wilaya("35", "Boumerdès"),
    wilaya("36", "El Tarf"),
    wilaya("37", "Tindouf"),
    wilaya("38", "Tissemsilt"),
    wilaya("39", "El Oued"),
    wilaya("40", "Khenchela"),
    wilaya("41", "Souk Ahras"),
    wilaya("42", "Tipaza"),
    wilaya("43", "Mila"),
    wilaya("44", "Aïn Defla"),
    wilaya("45", "Naâma"),
    wilaya("46", "Aïn Témouchent"),
    wilaya("47", "Ghardaïa"),
    wilaya("48", "Relizane"),
    wilaya("49", "Timimoun"),
    wilaya("50", "Bordj Badji Mokhtar"),
    wilaya("51", "Ouled Djellal"),
    wilaya("52", "Béni Abbès"),
    wilaya("53", "In Salah"),
    wilaya("54", "In Guezzam"),
    wilaya("55", "Touggourt"),
    wilaya("56", "Djanet"),
    wilaya("57", "El M'Ghaier"),
    wilaya("58", "El Meniaa"),
    wilaya("59", "Aflou"),
    wilaya("60", "Barika"),
    wilaya("61", "El Kantara"),
    wilaya("62", "Bir El Ater"),
    wilaya("63", "El Aricha"),
    wilaya("64", "Ksar Chellala"),
    wilaya("65", "Aïn Ouessara"),
    wilaya("66", "Messaad"),
    wilaya("67", "Ksar El Boukhari"),
    wilaya("68", "Bou Saâda"),
    wilaya("69", "El Abiodh Sidi Cheikh"),
];

/// The wilaya of a code of two digits.
#[must_use]
pub fn lookup_wilaya(code: &str) -> Option<Wilaya> {
    WILAYAS.iter().copied().find(|wilaya| wilaya.code == code)
}
