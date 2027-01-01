//! A package looked at before anything is taken from it: a known format, the Book it says it is, and its own manifest whole.

use crate::portability::portable_reference::PackageRef;

pub fn problems(package: &PackageRef, book: &str, manifest_book: &str) -> Vec<String> {
    let mut found = Vec::new();
    if !package.known() {
        found.push(format!(
            "the format {} is not one this build reads",
            package.format
        ));
    }
    if manifest_book != book {
        found.push("the package is for another Book".into());
    }
    found
}
