//! Tables of exact numbers, and several equations solved at once. There is one [`Matrix`], whatever it holds.

mod decomposition;
mod matrix;
mod shape;
mod solve;

pub use decomposition::{decompose, Decomposition};
pub use matrix::{multiply, Matrix};
pub use shape::{validate_shape, MatrixShape};
pub use solve::{solve, LinearSolution};
