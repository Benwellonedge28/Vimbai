#![forbid(unsafe_code)]

//! No binary fractions where a figure is worked out.
//!
//! An `f64` cannot hold a tenth, and past sixteen digits it cannot hold a cent, so an amount, a rate or a percentage that
//! passes through one may come out changed. Every such figure is `Money`. A moment in time counted in seconds may stay a float:
//! a millionth of a second more or less changes no one's money.

use std::path::Path;

/// Why a file may name a binary fraction. A folder ends in `/` and stands for everything below it.
pub const ALLOWED: &[(&str, &str)] = &[
    (
        "rust/crates/common/src/clock.rs",
        "the time now, in seconds",
    ),
    ("rust/crates/common/src/dates.rs", "moments in seconds"),
    (
        "rust/crates/common/src/encoding/structured/extraction.rs",
        "the JSON reader must accept any number in a field it skips",
    ),
    (
        "rust/crates/adapters/database/src/read.rs",
        "`seconds` reads a moment; an amount has its own readers",
    ),
    (
        "rust/crates/adapters/database/src/neo4j_client.rs",
        "the driver's own type for a stored moment",
    ),
    (
        "rust/crates/application/automation-hands/src/",
        "when a rule is due",
    ),
    (
        "rust/crates/application/src/financial/payroll/payroll_commitment.rs",
        "the time now",
    ),
    (
        "rust/crates/domains/automation/src/",
        "how long a task took and when it is due",
    ),
    (
        "rust/crates/domains/payments/src/pos.rs",
        "when a sale was made",
    ),
    (
        "rust/crates/domains/payroll/src/payroll_runs/",
        "when a run was locked and posted",
    ),
    (
        "rust/crates/domains/payroll/tests/payroll_runs.rs",
        "the time now",
    ),
    (
        "rust/crates/platform/admin/src/admin.rs",
        "when a record was made or changed",
    ),
    (
        "rust/crates/platform/events/src/realtime.rs",
        "when somebody was last seen",
    ),
    (
        "rust/crates/platform/identity/src/claims.rs",
        "when a sign-in begins and ends",
    ),
    (
        "rust/crates/platform/identity/src/saml.rs",
        "when a sign-in begins and ends",
    ),
    (
        "rust/crates/platform/offline-sync/src/sync.rs",
        "when a record was changed",
    ),
    (
        "rust/apps/api-server/src/idempotency.rs",
        "how long a claim lives",
    ),
    (
        "rust/apps/api-server/tests/parity.rs",
        "compares answers with those of the old services, which were floats",
    ),
    ("rust/apps/worker/", "when a rule is due"),
];

/// Every line of Rust that names a binary fraction outside the files above, and every file above that no longer needs to be there.
pub fn binary_fractions(root: &Path) -> Vec<String> {
    let mut findings = Vec::new();
    let mut used = vec![false; ALLOWED.len()];
    let mut scanned = 0usize;
    for file in crate::repository::files(root) {
        if !file.ends_with(".rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        scanned += 1;
        let name = Path::new(&file)
            .strip_prefix(root)
            .unwrap_or(Path::new(&file))
            .to_string_lossy()
            .replace('\\', "/");
        let allowed = ALLOWED.iter().position(|(place, _)| {
            name == *place || (place.ends_with('/') && name.starts_with(place))
        });
        for number in lines_with_a_float(&text) {
            match allowed {
                Some(place) => used[place] = true,
                None => findings.push(format!(
                    "{name}:{number} uses a binary fraction; an amount, a rate or a percentage is Money"
                )),
            }
        }
    }
    if scanned == 0 {
        return vec!["there is no Rust source to scan for binary fractions".to_string()];
    }
    for ((place, _), used) in ALLOWED.iter().zip(used) {
        if !used {
            findings.push(format!(
                "{place} is allowed binary fractions and has none; take it off the list"
            ));
        }
    }
    findings
}

/// The numbers of the lines whose code, leaving out text and comments, names a float type or asks JSON for a float.
fn lines_with_a_float(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            let code = crate::crates::strip_strings(line);
            let code = code.split("//").next().unwrap_or("");
            code.split(|character: char| !(character.is_alphanumeric() || character == '_'))
                .any(|word| {
                    // 1.0_f64 splits at the point, so a number may stand before the type
                    let word = word.trim_start_matches(|character: char| {
                        character.is_ascii_digit() || character == '_'
                    });
                    matches!(word, "f64" | "f32" | "as_f64" | "to_f64" | "from_f64")
                })
        })
        .map(|(at, _)| at + 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_float_in_code_is_found_and_one_in_a_comment_or_a_text_is_not() {
        let source = "let a: f64 = 1.0;\n// f64 is a type\nlet b = \"f64\";\nlet c = 2.5_f32;\nlet d = v.as_f64();\nlet e = 3f64;\nlet buf64 = 1;\n";
        assert_eq!(lines_with_a_float(source), [1, 4, 5, 6]);
    }

    #[test]
    fn a_file_outside_the_list_is_reported_and_a_place_without_floats_is_as_well() {
        let root = std::env::temp_dir().join(format!("vimbai-floats-{}", std::process::id()));
        let source = root.join("rust/crates/domains/money/src");
        std::fs::create_dir_all(&source).expect("a folder");
        std::fs::write(source.join("lib.rs"), "pub fn owed() -> f64 { 0.1 }\n").expect("a file");
        let found = binary_fractions(&root);
        std::fs::remove_dir_all(&root).expect("cleared");
        assert!(
            found[0].starts_with("rust/crates/domains/money/src/lib.rs:1 "),
            "{found:?}"
        );
        assert_eq!(found.len(), 1 + ALLOWED.len());
    }

    #[test]
    fn the_repository_works_out_every_figure_exactly() {
        let found = binary_fractions(&crate::catalog::repo_root());
        assert!(found.is_empty(), "{}", found.join("\n"));
    }

    #[test]
    fn every_place_on_the_list_says_why() {
        for (place, why) in ALLOWED {
            assert!(!why.trim().is_empty(), "{place}");
        }
    }
}
