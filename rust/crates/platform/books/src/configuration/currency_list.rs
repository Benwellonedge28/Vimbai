//! Taking a newer list of currencies into use when a program starts.

use std::ffi::OsStr;
use std::path::Path;

use vimbai_currency::registry::bundled;
use vimbai_currency::updates::{activate, UpdatePackage};

/// The file with the newer list. Whoever runs the engine names it; no request can.
pub const VARIABLE: &str = "VIMBAI_CURRENCY_LIST";

/// To be called once, before anything else. What went wrong is said and the built-in list is used: a bad file never stops the
/// program.
pub fn start() {
    match std::env::var_os(VARIABLE).filter(|path| !path.is_empty()) {
        None => {}
        Some(path) => match take(&path) {
            Ok(said) => println!("{said}"),
            Err(why) => eprintln!("{why}. The list that came with the program is used instead"),
        },
    }
}

/// Reads, checks and activates one file, and says what is new in it.
pub fn take(path: &OsStr) -> Result<String, String> {
    let name = Path::new(path).display();
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("the list of currencies at {name} cannot be read: {error}"))?;
    let package = UpdatePackage::read(&text).map_err(|error| format!("{name}: {error}"))?;
    let (edition, changes) = package
        .verified(bundled())
        .map_err(|error| format!("{name}: {error}"))?;
    let number = edition.number;
    activate(edition).map_err(|error| error.to_string())?;
    Ok(format!(
        "list of currencies number {number} in use: {} added, {} revised",
        changes.added.len(),
        changes.revised.len()
    ))
}
