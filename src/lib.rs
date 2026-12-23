#![doc = include_str!("../README.md")]

#[macro_use]
mod parsed;

mod ccp;
mod checksums;
mod cnas;
mod error;
mod format;
mod iban;
mod nif;
mod nin;
mod nis;
mod nss;
mod rc;
mod rib;
mod text;
mod wilaya;

pub use ccp::{Ccp, CcpKeyKind, compute_ccp_key, parse_ccp};
pub use cnas::{CnasEmployer, parse_cnas_employer};
pub use error::IdError;
pub use format::{format_iban, format_rib};
pub use iban::{Iban, parse_iban};
pub use nif::{Nif, parse_nif};
pub use nin::{Nin, Sex, compute_nin_key, parse_nin};
pub use nis::{Nis, parse_nis};
pub use nss::{Nss, compute_nss_key, parse_nss};
pub use parsed::Parsed;
pub use rc::{EntityType, Rc, parse_rc};
pub use rib::{Rib, compute_rib_key, parse_rib};
pub use wilaya::{WILAYAS, Wilaya, lookup_wilaya};
