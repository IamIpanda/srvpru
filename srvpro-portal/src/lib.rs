#![doc = include_str!("../README.md")]

use srvpro::managers;

#[macro_use]
extern crate linkme;

#[cfg(feature = "adapter")]
pub mod adapter;
pub mod plugin;
