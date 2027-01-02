#![forbid(unsafe_code)]
//! Conformance: canonical encoding, the same answers from different stores and platforms, and recognition kept apart
//! from a full read.

#[path = "../support/mod.rs"]
mod support;

mod canonical_encoding;
mod cross_backend;
mod cross_platform;
mod independent_reader;
