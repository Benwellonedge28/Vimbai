#![forbid(unsafe_code)]
//! Runs every test file in the folders beside it. Cargo builds only files directly inside `tests/`, so each is named here.

mod common;

#[path = "conformance/language_tags.rs"]
mod language_tags;
#[path = "conformance/locale_resolution.rs"]
mod locale_resolution;

#[path = "financial_presentation/ambiguous_amounts.rs"]
mod ambiguous_amounts;
#[path = "financial_presentation/currency_patterns.rs"]
mod currency_patterns;
#[path = "financial_presentation/display_precision.rs"]
mod display_precision;
#[path = "financial_presentation/exact_decimals.rs"]
mod exact_decimals;
#[path = "financial_presentation/large_amounts.rs"]
mod large_amounts;
#[path = "financial_presentation/monetary_roundtrip.rs"]
mod monetary_roundtrip;
#[path = "financial_presentation/negative_amounts.rs"]
mod negative_amounts;

#[path = "interoperability/flutter_conformance.rs"]
mod flutter_conformance;
#[path = "interoperability/message_catalogues.rs"]
mod message_catalogues;
