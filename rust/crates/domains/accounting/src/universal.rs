//! One accounting engine for every kind of business, built from the universal domains design
//! (`docs/universal_domains`). Any authorised producer states economic facts through one neutral contract; treatments
//! are declarative packages chosen by a fact's substance, its scope, the policy in force and its evidence, and never by
//! who sent it. Industry profiles exist only as test fixtures: nothing here knows a farm from a hospital.

pub mod capabilities;
pub mod dimensions;
pub mod engine;
pub mod fact_contract;
pub mod gaps;
pub mod treatments;

#[cfg(test)]
mod conformance_tests;
