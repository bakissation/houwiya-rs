#![doc = include_str!("../README.md")]

mod cnas;
mod error;
mod nif;
mod nin;
mod nis;
mod parsed;
mod rc;
mod text;
mod wilaya;

pub use cnas::{CnasEmployer, parse_cnas_employer};
pub use error::IdError;
pub use nif::{Nif, parse_nif};
pub use nin::{Nin, Sex, parse_nin};
pub use nis::{Nis, parse_nis};
pub use parsed::Parsed;
pub use rc::{EntityType, Rc, parse_rc};
pub use wilaya::{WILAYAS, Wilaya, lookup_wilaya};
