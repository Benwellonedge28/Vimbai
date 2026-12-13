#![forbid(unsafe_code)]

//! The rules the repository keeps without a gate, so that keeping them is not a matter of memory.
//!
//! Safe Rust only, and no Python, are two standing requirements the deleted pytest suite used to enforce. Both are true today,
//! and that is exactly the state a rule stops being true in: a new integration test crate without the attribute builds, passes
//! every test it contains, and quietly brings back the ability to write `unsafe` in that file.

use std::path::{Path, PathBuf};

use xtask::{book_policy, safety};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("the repository root")
        .to_path_buf()
}

fn scratch(name: &str) -> PathBuf {
    // one directory per test: these run in parallel in one process, and a shared one means one test deleting another's files
    let mut directory = std::env::temp_dir();
    directory.push(format!(
        "vimbai-standing-rules-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a scratch directory");
    directory
}

fn write(root: &Path, path: &str, contents: &str) {
    let file = root.join(path);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).expect("a directory for the file");
    }
    std::fs::write(file, contents).expect("a written file");
}

#[test]
fn every_crate_root_forbids_unsafe_code() {
    let root = repository();
    assert_eq!(
        safety::roots_without_the_attribute(&root),
        Vec::<String>::new(),
        "a crate root does not begin with #![forbid(unsafe_code)]"
    );
    let roots = safety::crate_roots(&root);
    assert!(
        roots.len() >= 90,
        "only {} crate roots were found, so the scan is not reading the workspace",
        roots.len()
    );
    for expected in [
        "rust/apps/api-server/src/main.rs",
        "rust/crates/kernel/ledger-core/src/lib.rs",
        "rust/tests/financial-integrity/tests/invariants.rs",
    ] {
        assert!(
            roots.iter().any(|root| root.ends_with(expected)),
            "{expected} was not recognised as a crate root"
        );
    }
}

#[test]
fn a_crate_root_without_the_attribute_is_reported_including_a_test_crate() {
    let root = scratch("attribute");
    write(&root, "rust/apps/x/src/lib.rs", "pub fn one() {}\n");
    write(
        &root,
        "rust/apps/x/tests/check.rs",
        "#![forbid(unsafe_code)]\n#[test]\nfn one() {}\n",
    );
    let missing = safety::roots_without_the_attribute(&root);
    assert_eq!(
        missing.len(),
        1,
        "one crate root was written without the attribute: {missing:?}"
    );
    assert!(missing[0].contains("rust/apps/x/src/lib.rs"));

    // the test crate is a crate: its own `unsafe` would be nobody's lint, so it is held to the same rule
    write(
        &root,
        "rust/apps/x/src/lib.rs",
        "#![forbid(unsafe_code)]\npub fn one() {}\n",
    );
    write(
        &root,
        "rust/apps/x/tests/check.rs",
        "#[test]\nfn one() {}\n",
    );
    let missing = safety::roots_without_the_attribute(&root);
    assert!(
        missing
            .iter()
            .any(|problem| problem.contains("tests/check.rs")),
        "an integration test crate without the attribute went unnoticed: {missing:?}"
    );

    std::fs::remove_dir_all(&root).expect("the scratch directory goes");
}

#[test]
fn real_unsafe_code_is_reported_and_discussion_of_it_is_not() {
    let root = scratch("unsafe");
    write(
        &root,
        "rust/apps/x/src/lib.rs",
        "#![forbid(unsafe_code)]\n// this crate holds no unsafe blocks, and the comment says so\nconst NOTE: &str = \"no unsafe code here\";\npub fn one() {}\n",
    );
    assert_eq!(
        safety::unsafe_that_does_something(&root),
        Vec::<String>::new(),
        "prose about unsafe code was read as unsafe code"
    );

    write(
        &root,
        "rust/apps/x/src/lib.rs",
        "#![forbid(unsafe_code)]\npub fn one() {\n    let value = unsafe { 1 };\n}\n",
    );
    let findings = safety::unsafe_that_does_something(&root);
    assert_eq!(
        findings.len(),
        1,
        "one unsafe block was written: {findings:?}"
    );
    assert!(
        findings[0].contains(":3"),
        "the finding names the line: {findings:?}"
    );

    std::fs::remove_dir_all(&root).expect("the scratch directory goes");
}

#[test]
fn python_in_the_repository_is_reported_and_absent_from_this_one() {
    let root = repository();
    assert_eq!(
        safety::python_files(&root),
        Vec::<String>::new(),
        "the repository is meant to be free of Python"
    );

    let scratch = scratch("python");
    write(&scratch, "catalog/build.py", "print('hi')\n");
    write(&scratch, "requirements-test.txt", "pytest\n");
    write(&scratch, "requirements.py", "import os\n");
    write(
        &scratch,
        "rust/apps/x/src/requirements.rs",
        "pub struct Requirement;\n",
    );
    write(
        &scratch,
        "rust/apps/x/src/lib.rs",
        "#![forbid(unsafe_code)]\n",
    );
    let found = safety::python_files(&scratch);
    assert_eq!(found.len(), 3, "three Python files were written: {found:?}");
    assert!(found.iter().any(|problem| problem.contains("build.py")));
    assert!(found
        .iter()
        .any(|problem| problem.contains("requirements.py")));
    assert!(!found
        .iter()
        .any(|problem| problem.contains("requirements.rs")));
    assert!(found
        .iter()
        .any(|problem| problem.contains("requirements-test.txt")));

    std::fs::remove_dir_all(&scratch).expect("the scratch directory goes");
}

const RULES_FILE: &str = "rust/xtask/tests/fixtures/book-policy/rules.json";
const PROGRESS_FILE: &str = "rust/crates/domains/accounting/src/progress.rs";
const ACCOUNTING_FILE: &str = "rust/crates/domains/accounting/src/lib.rs";

fn policy_repository(name: &str) -> (PathBuf, serde_json::Value) {
    let root = scratch(name);
    for directory in book_policy::SOURCE_ROOTS {
        write(&root, &format!("{directory}/lib.rs"), "fn book() {}\n");
    }
    write(
        &root,
        PROGRESS_FILE,
        include_str!("../../crates/domains/accounting/src/progress.rs"),
    );
    let mut rules: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/book-policy/rules.json"))
            .expect("Book policy fixture");
    rules["legacy"] = serde_json::json!({});
    rules["default_sources"] = serde_json::json!([]);
    write(&root, RULES_FILE, &rules.to_string());
    (root, rules)
}

#[test]
fn the_book_policy_gate_holds_on_the_actual_repository() {
    let report =
        book_policy::check(&repository()).expect("read the Book policy and production sources");
    assert!(report.files > book_policy::SOURCE_ROOTS.len());
    assert!(report.findings.is_empty(), "{:#?}", report.findings);
}

#[test]
fn refuses_book_specific_literals_in_production_branches() {
    let (root, _) = policy_repository("book-policy-protected-literals");
    write(
        &root,
        ACCOUNTING_FILE,
        r#"fn report(currency: &str) -> bool {
            match currency {
                "ZWL" => true,
                other => other.eq_ignore_ascii_case("USD"),
            }
        }"#,
    );
    let report = book_policy::check(&root).expect("valid Rust and fixture");
    assert_eq!(report.findings.len(), 2, "{:#?}", report.findings);
    assert!(report.findings[0].contains("src/lib.rs:3: Book-specific literal \"ZWL\""));
    assert!(report.findings[1].contains("Read the currency from this Book"));
    std::fs::remove_dir_all(root).expect("remove the fixture repository");
}

#[test]
fn accepts_default_data_tests_and_protocol_literals() {
    let (root, mut rules) = policy_repository("book-policy-permitted-literals");
    let chart = "rust/crates/domains/accounting/src/chart.rs";
    rules["default_sources"] = serde_json::json!([chart]);
    write(&root, RULES_FILE, &rules.to_string());
    write(
        &root,
        chart,
        r#"fn default_money() { let currency = "USD"; }"#,
    );
    write(
        &root,
        ACCOUNTING_FILE,
        r#"// let currency = "USD";
        #[cfg(all(test, feature = "fixture"))]
        mod fixtures {
            fn data() { let currency = "USD"; }
        }
        fn read(fields: &serde_json::Value) {
            let currency = fields.get("currency");
            let date = "2026-01-01";
            let zero = "0";
        }"#,
    );
    let report = book_policy::check(&root).expect("valid Rust and fixture");
    assert!(report.findings.is_empty(), "{:#?}", report.findings);
    std::fs::remove_dir_all(root).expect("remove the fixture repository");
}

#[test]
fn fails_when_scan_is_empty_or_a_baseline_entry_is_stale() {
    let (root, mut rules) = policy_repository("book-policy-stale-and-empty");
    rules["legacy"] = serde_json::json!({
        "rust/crates/domains/accounting/src/lib.rs::book::usd": "Test exception"
    });
    write(&root, RULES_FILE, &rules.to_string());
    let report = book_policy::check(&root).expect("valid Rust and fixture");
    assert_eq!(report.findings.len(), 1, "{:#?}", report.findings);
    assert!(report.findings[0].contains("stale exception"));
    std::fs::remove_dir_all(root.join(book_policy::SOURCE_ROOTS[2])).expect("empty a source root");
    let error = book_policy::check(&root)
        .err()
        .expect("an empty scan must fail");
    assert!(error.contains("no Rust production sources read"), "{error}");
    std::fs::remove_dir_all(root).expect("remove the fixture repository");
}

#[test]
fn rejects_new_compatibility_fields_and_invalid_source() {
    let (root, _) = policy_repository("book-policy-progress-compatibility");
    let progress = std::fs::read_to_string(root.join(PROGRESS_FILE)).expect("read fixture");
    let progress = progress.replacen(
        "\"total\": wire(&cash)",
        "\"total\": wire(&cash), \"custom_margin\": 0",
        1,
    );
    write(&root, PROGRESS_FILE, &progress);
    let report = book_policy::check(&root).expect("valid Rust and fixture");
    assert_eq!(report.findings.len(), 1, "{:#?}", report.findings);
    assert!(report.findings[0].contains("cash.custom_margin"));
    write(&root, PROGRESS_FILE, "fn incomplete(");
    let error = book_policy::check(&root)
        .err()
        .expect("invalid source must fail");
    assert!(error.contains(PROGRESS_FILE), "{error}");
    std::fs::remove_dir_all(root).expect("remove the fixture repository");
}
