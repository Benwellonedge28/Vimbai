//! Answers whose digits never end, always as two decimals with the true answer between them.
//!
//! Such an answer is not an amount. [`Enclosure::rounded`] makes one of it, when the caller names the rounding and both ends agree.

mod error_bounds;
mod finite;
mod interpolation;
mod normal_curve;
mod solvers;
mod tolerance;
mod transcendental;

#[cfg(test)]
pub(super) use error_bounds::tests;
pub use error_bounds::{Enclosure, Method};
pub use finite::read_finite;
pub use interpolation::{interpolate, Between, Outside};
pub use normal_curve::{normal_below, normal_height};
pub(super) use solvers::near_middle;
pub use solvers::{solve_root, Root};
pub use tolerance::Tolerance;
pub use transcendental::{exponential, natural_logarithm, power, square_root};
