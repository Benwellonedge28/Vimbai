//! Exact numbers: whole numbers, decimals and fractions of any size, and the only ways of rounding them.
//!
//! Nothing here goes through binary floating point, and nothing rounds unless the caller names how. Work is charged to the
//! caller's [`WorkBudget`](crate::validation::WorkBudget) before it is done. One step of work is one 64-bit word handled
//! once, counted by the schoolbook method, so the count is the same on every machine. Memory is charged for the length of
//! one operation; a caller that keeps many results charges for keeping them.

pub mod approximation;
pub mod decimal;
pub mod differentiation;
pub mod fractions;
pub mod integer;
pub mod linear_algebra;
pub mod optimisation;
pub mod precision;
pub mod rounding;
