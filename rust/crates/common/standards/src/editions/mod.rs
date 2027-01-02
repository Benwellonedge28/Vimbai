//! Editions of a standard and which one applies.

mod edition;
mod edition_resolution;

pub use edition::StandardEdition;
pub use edition_resolution::{edition_for, EditionChoice};
