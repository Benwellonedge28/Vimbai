#![forbid(unsafe_code)]
//! Reports made from figures the caller already has: an annual report and its deadlines, the statements, the management pack,
//! what a bank files, the cost of a project, and documents such as an invoice. Nothing is kept, and there is no clock.
//!
//! Everything is an exact decimal. A figure that needs something the caller did not send is answered as null.

pub mod analysis;
pub mod annual;
pub mod documents;
pub mod esg;
pub mod financial;
pub mod management;
pub mod project_accounting;
pub mod regulatory;
pub mod xbrl;

use vimbai_common::figures::{hundredths, percent, ratio, read, text, text_or_null};
