use core::fmt;

/// What is wrong with an identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IdError {
    /// A NIF is not 15 to 20 digits.
    NifLength,
    /// A NIS is neither 15 nor 18 digits.
    NisLength,
    /// A NIN is not 18 digits.
    NinLength,
    /// The key of a NIN that starts with 10 or 11 is not the one due.
    NinKey,
    /// A social security number is not 12 digits.
    NssLength,
    /// The key of a social security number is not the one due.
    NssKey,
    /// A RIB is not 20 digits, or an agency or an account does not fit in one.
    RibLength,
    /// The key of a RIB is not the one due.
    RibKey,
    /// A CCP of 20 digits does not start with 007 99999.
    CcpBridge,
    /// A CCP is neither an account with its key nor 20 digits, or its account is all zeros.
    CcpForm,
    /// The key of a CCP is neither of the two its account has or, in the 20-digit form, not the RIB key.
    CcpKey,
    /// An IBAN is not `DZ` and 22 digits.
    IbanForm,
    /// The check digits of an IBAN are not the ones due.
    IbanChecksum,
    /// A CNAS employer number is not 10 digits.
    CnasLength,
    /// An RC has no letter A or B on its own, or no number.
    RcFormat,
}

impl IdError {
    /// The sentence of the npm package.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::NifLength => "NIF must be 15 to 20 digits",
            Self::NisLength => "NIS must be 15 digits (or 18 for a secondary establishment)",
            Self::NinLength => "NIN must be 18 digits",
            Self::NinKey => "Invalid NIN key",
            Self::NssLength => "Social security number must be 12 digits",
            Self::NssKey => "Invalid social security number key",
            Self::RibLength => "RIB must be 20 digits",
            Self::RibKey => "Invalid RIB key (mod-97)",
            Self::CcpBridge => {
                "A 20-digit CCP must start with 007 99999 (the interbank bridge prefix)"
            }
            Self::CcpForm => "CCP must be an account + 2-digit key, or the 20-digit 007 99999 form",
            Self::CcpKey => "Invalid CCP key",
            Self::IbanForm => "Algerian IBAN must be \"DZ\" + 22 digits (24 chars total)",
            Self::IbanChecksum => "Invalid IBAN checksum (mod-97)",
            Self::CnasLength => "CNAS employer number must be 10 digits",
            Self::RcFormat => {
                "Unrecognized RC format (expected an A/B (or أ/ب) marker and a number)"
            }
        }
    }
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl core::error::Error for IdError {}
