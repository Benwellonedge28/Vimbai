//! For whoever looks after an installation: write the list of currencies to a file, seal it after editing, and check it.
#![forbid(unsafe_code)]

use std::process::ExitCode;

use vimbai_currency::registry::bundled;
use vimbai_currency::updates::UpdatePackage;

const USAGE: &str = "usage:
  currency-list export NUMBER    writes the built-in list, to be edited
  currency-list seal FILE        writes FILE again with the identity of what it now holds
  currency-list check FILE       says what is new in FILE, or why it cannot be used";

fn main() -> ExitCode {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let said: Vec<&str> = said.iter().map(String::as_str).collect();
    let answer = match said.as_slice() {
        ["export", number] => export(number),
        ["seal", file] => read(file).and_then(|package| {
            let sealed = package.seal().and_then(|package| package.write());
            sealed.map_err(|error| error.to_string())
        }),
        ["check", file] => check(file),
        _ => Err(USAGE.to_owned()),
    };
    match answer {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn export(number: &str) -> Result<String, String> {
    let number = number.parse().map_err(|_| USAGE.to_owned())?;
    let today = vimbai_api::today();
    let package = UpdatePackage::of(bundled(), number, &today);
    package.write().map_err(|error| error.to_string())
}

fn read(file: &str) -> Result<UpdatePackage, String> {
    let text = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    UpdatePackage::read(&text).map_err(|error| error.to_string())
}

fn check(file: &str) -> Result<String, String> {
    let package = read(file)?;
    let (edition, changes) = package
        .verified(bundled())
        .map_err(|error| error.to_string())?;
    let list = |what: &str, all: &[String]| format!("{what}: {}", all.join(", "));
    Ok([
        format!("number {} can be used", edition.number),
        list("added", &changes.added),
        list("revised", &changes.revised),
        format!("other lists that differ: {}", changes.lists.join(", ")),
    ]
    .join("\n"))
}
