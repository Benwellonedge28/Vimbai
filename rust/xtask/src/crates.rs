//! Where the code lives, and what it is allowed to be.
//!
//! The services used to be separate Python containers that each carried a copy of the same models, the same database
//! access and the same arithmetic. Porting them one at a time into the shared store crate would have repeated that
//! mistake in Rust: fourteen modules side by side in the adapter, each reachable only through it. They live in one
//! crate per business domain now, and this is what keeps it that way.
//!
//! The crate list comes from the catalogue rather than from a second list, so a service added to the router is checked
//! here without anyone remembering to add it.
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::catalog::{self, Row};

/// The store's own work: the record shapes, the Book scoping, the driver and the helpers their tests use. Nothing here
/// computes a business figure.
const STORE_DECLARATIONS: &[&str] = &[
    "amounts",
    "choose",
    "columns",
    "dump",
    "fake",
    "file",
    "migrations",
    "neo4j_client",
    "postgres",
    "query",
    "read",
    "shared",
    "sqlite",
    "write",
    // Native provider commands for atomic writes, replay and snapshot reads.
    // Domain services still own policy decisions and financial calculations.
    "delegation_usage",
    "device_quarantine",
    "journal_admission",
    "journal_reversal",
    "journal_security",
    "offline_confirmation",
    "offline_journal",
    "protected_book_sharing",
    "protected_ledger_read",
    "protected_period",
    "protected_reconciliation",
    "protected_reporting",
    "replica_receipt",
    "sync_device",
    "totp_session",
];

/// Internal guards for append-only evidence, authority records and durable votes.
/// These files may exist but must never be public store modules.
const STORE_PRIVATE: &[&str] = &["access_attempt", "authority_records", "journal_review"];

fn store_file_allowed(name: &str) -> bool {
    name == "lib.rs"
        || name.strip_suffix(".rs").is_some_and(|module| {
            STORE_DECLARATIONS.contains(&module) || STORE_PRIVATE.contains(&module)
        })
}

fn store(root: &Path) -> std::path::PathBuf {
    root.join("rust/crates/adapters/database/src")
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|problem| {
        panic!("{} is unreadable: {problem}", path.display());
    })
}

fn rust_services(root: &Path) -> Vec<Row> {
    catalog::rows(root)
        .into_iter()
        .filter(|row| row.engine == "rust")
        .collect()
}

/// The store grew a service module again.
pub fn store_service_modules(root: &Path) -> Vec<String> {
    let directory = store(root);
    let mut present: Vec<String> = std::fs::read_dir(&directory)
        .unwrap_or_else(|problem| panic!("{} is unreadable: {problem}", directory.display()))
        .filter_map(Result::ok)
        .map(|file| file.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".rs"))
        .collect();
    present.sort();
    present
        .into_iter()
        .filter(|name| !store_file_allowed(name))
        .collect()
}

/// The store re-exports a domain module, so its arithmetic is reachable only through the adapter.
pub fn store_declared_domains(root: &Path) -> Vec<String> {
    let text = read(&store(root).join("lib.rs"));
    let mut declared = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start_matches(char::is_whitespace);
        let Some(rest) = trimmed.strip_prefix("pub mod ") else {
            continue;
        };
        let Some(name) = rest.strip_suffix(';') else {
            continue;
        };
        if !STORE_DECLARATIONS.contains(&name) {
            declared.push(name.to_string());
        }
    }
    declared.sort();
    declared
}

/// A service the catalogue calls Rust whose crate does not exist.
pub fn services_without_a_crate(root: &Path) -> Vec<String> {
    rust_services(root)
        .into_iter()
        .filter(|row| !root.join(&row.target).join("Cargo.toml").is_file())
        .map(|row| format!("{} -> {}", row.name, row.target))
        .collect()
}

/// A service the catalogue calls Rust that the crate housing it never names.
pub fn services_unnamed_by_their_crate(root: &Path) -> Vec<String> {
    rust_services(root)
        .into_iter()
        .filter(|row| {
            let lib = root.join(&row.target).join("src/lib.rs");
            lib.is_file() && !read(&lib).contains(&row.name)
        })
        .map(|row| format!("{} is not named in {}/src/lib.rs", row.name, row.target))
        .collect()
}

/// Crates with no `#![forbid(unsafe_code)]`, swept across the whole workspace rather than the domains alone.
pub fn crates_without_the_safety_attribute(root: &Path) -> Vec<String> {
    let mut gaps = Vec::new();
    let rust = root.join("rust");
    let mut stack = vec![rust.clone()];
    while let Some(directory) = stack.pop() {
        if directory.file_name().is_some_and(|name| name == "target") {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        let mut has_manifest = false;
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().is_some_and(|name| name == "Cargo.toml") {
                has_manifest = true;
            }
        }
        if !has_manifest {
            continue;
        }
        // Both roots, not whichever comes first: a crate that ships a binary and a library is two crates to the compiler,
        // and the binary compiles separately, so an attribute on one says nothing about the other.
        let mut roots: Vec<std::path::PathBuf> =
            vec![directory.join("src/lib.rs"), directory.join("src/main.rs")];
        roots.retain(|path| path.is_file());
        if roots.is_empty() {
            continue;
        }
        let missing: Vec<String> = roots
            .iter()
            .filter(|path| !read(path).contains("#![forbid(unsafe_code)]"))
            .map(|path| {
                path.strip_prefix(&rust)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        gaps.extend(missing);
    }
    gaps.sort();
    gaps
}

/// A domain whose services live in more than one crate.
pub fn split_domains(root: &Path) -> BTreeMap<String, Vec<String>> {
    let mut by_domain: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for row in rust_services(root) {
        by_domain.entry(row.domain).or_default().insert(row.target);
    }
    by_domain
        .into_iter()
        .filter(|(_, targets)| targets.len() > 1)
        .map(|(domain, targets)| (domain, targets.into_iter().collect()))
        .collect()
}

/// The costing services the crate fails to name, which is the consolidation this whole rule exists for.
pub fn costing_services_unnamed(root: &Path) -> Vec<String> {
    let lib = root.join("rust/crates/domains/costing/src/lib.rs");
    let text = read(&lib);
    let mut unnamed: Vec<String> = rust_services(root)
        .into_iter()
        .filter(|row| row.domain == "costing" && !text.contains(&row.name))
        .map(|row| row.name)
        .collect();
    unnamed.sort();
    unnamed
}

/// Every `.rs` file that uses `unsafe` in code, rather than mentioning it in prose.
///
/// The attribute above is the enforcement, and this is the check that the enforcement covers the whole repository rather
/// than the crate roots alone: a module inside a crate that does not forbid unsafe could carry a block the attribute was
/// never asked about. Comments are skipped, because the honest way to write "no unsafe here" is to say so.
pub fn files_using_unsafe(root: &Path) -> Vec<String> {
    let rust = root.join("rust");
    let mut found = Vec::new();
    let mut stack = vec![rust.clone()];
    while let Some(directory) = stack.pop() {
        if directory.file_name().is_some_and(|name| name == "target") {
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let uses = text.lines().any(|line| {
                let code = line.trim_start();
                if code.starts_with("//") {
                    return false;
                }
                // a string literal that spells `unsafe` is how a gate states its own rule, so it is not a use of one
                let without_strings = strip_strings(code);
                without_strings.contains("unsafe {")
                    || without_strings.contains("unsafe fn")
                    || without_strings.starts_with("unsafe impl")
                    || without_strings.contains("= unsafe")
            });
            if uses {
                found.push(
                    path.strip_prefix(&rust)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    found.sort();
    found
}

/// A line with its string literals emptied, so a message about unsafe code is not read as unsafe code.
/// A line with the contents of its string literals blanked, because a gate that states its rule in a string is not
/// writing code. Shared: `safety` asks the same question of a whole file.
pub fn strip_strings(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut inside = false;
    let mut escaped = false;
    for character in line.chars() {
        match character {
            '\\' if inside && !escaped => {
                escaped = true;
                continue;
            }
            '"' if !escaped => {
                inside = !inside;
                out.push(' ');
                continue;
            }
            _ => {}
        }
        escaped = false;
        if !inside {
            out.push(character);
        }
    }
    out
}

/// Test files that are their own crate and do not forbid unsafe.
///
/// An integration test under `tests/` compiles as a crate of its own, so the attribute on the library beside it does not
/// reach it. Requiring it there too keeps "safe Rust only" a statement about the repository rather than about the parts
/// somebody thought to check.
pub fn tests_without_the_safety_attribute(root: &Path) -> Vec<String> {
    let rust = root.join("rust");
    let mut gaps = Vec::new();
    let mut stack = vec![rust.clone()];
    while let Some(directory) = stack.pop() {
        if directory.file_name().is_some_and(|name| name == "target")
            || directory.file_name().is_none_or(|name| name != "tests")
        {
            // only descend; the work happens when `tests` is the directory being read
        }
        if directory.file_name().is_some_and(|name| name == "tests") {
            if let Ok(entries) = std::fs::read_dir(&directory) {
                for entry in entries.filter_map(Result::ok) {
                    let path = entry.path();
                    if path.extension().is_none_or(|extension| extension != "rs") {
                        continue;
                    }
                    if !read(&path).contains("#![forbid(unsafe_code)]") {
                        gaps.push(
                            path.strip_prefix(&rust)
                                .unwrap_or(&path)
                                .to_string_lossy()
                                .into_owned(),
                        );
                    }
                }
            }
            continue;
        }
        let Ok(entries) = std::fs::read_dir(&directory) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.is_dir() && path.file_name().is_none_or(|name| name != "target") {
                stack.push(path);
            }
        }
    }
    gaps.sort();
    gaps
}

#[cfg(test)]
mod store_boundary_tests {
    use super::*;

    #[test]
    fn private_guards_are_files_only_and_new_services_are_rejected() {
        for module in STORE_PRIVATE {
            assert!(store_file_allowed(&format!("{module}.rs")));
            assert!(!STORE_DECLARATIONS.contains(module));
        }
        assert!(!store_file_allowed("tax_calculator.rs"));
        assert!(!STORE_DECLARATIONS.contains(&"tax_calculator"));
    }
}
