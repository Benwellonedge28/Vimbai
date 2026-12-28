#![forbid(unsafe_code)]
//! Advice from the caller's own figures: cash pooling, loan conditions, directors' pay, building contracts, audit checks,
//! portfolios and studies. Nothing is kept, and there is no clock.
//!
//! Everything is an exact decimal. A figure that needs something the caller did not send is answered as null.

pub mod audit;
pub mod contracts;
pub mod portfolios;
pub mod studies;
pub mod substantive_testing;
pub mod treasury;

use vimbai_common::figures::{hundredths, percent, ratio, read, text, text_or_null};
