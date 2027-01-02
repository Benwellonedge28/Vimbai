#![forbid(unsafe_code)]
//! Mutated inputs for the container reader, manifest parser and envelope: every one is refused with a typed error or
//! read correctly, none panics, and nothing is imported from a refused input. Mutations are deterministic.

#[path = "../support/mod.rs"]
mod support;

mod container_reader;
mod envelope_parser;
mod manifest_parser;

/// A small deterministic generator, so every run tries the same inputs.
pub struct Lcg(pub u64);

impl Lcg {
    pub fn step(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }

    pub fn below(&mut self, limit: usize) -> usize {
        usize::try_from(self.step()).unwrap_or(0) % limit.max(1)
    }
}
