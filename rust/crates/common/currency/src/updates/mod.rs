//! A newer list of currencies than the one the program came with, from a file.

mod activation;
mod change_set;
mod update_package;
mod verification;

pub use activation::{activate, current, edition_in_use, Edition};
pub use change_set::ChangeSet;
pub use update_package::UpdatePackage;
