//! How fast an answer changes when what goes in changes. Worked out exactly, never by trying two values close together.

mod gradient;
mod hessian;
mod jacobian;
mod scalar;

pub use gradient::gradient;
pub use hessian::hessian;
pub use jacobian::jacobian;
pub use scalar::{differentiate, Dual};
