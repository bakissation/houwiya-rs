#![doc = include_str!("../README.md")]

mod error;
mod wilaya;

pub use error::IdError;
pub use wilaya::{WILAYAS, Wilaya, lookup_wilaya};
