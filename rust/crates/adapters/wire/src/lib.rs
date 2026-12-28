#![forbid(unsafe_code)]
//! One JSON door onto the calculation libraries, shared by both callers.
//!
//! The Python seam and the HTTP interface were each turning JSON into library types
//! and back. Keeping that in one place means a route and a seam function cannot drift
//! apart, and the arithmetic stays in the libraries either way.

pub mod assurance;
pub mod http;
