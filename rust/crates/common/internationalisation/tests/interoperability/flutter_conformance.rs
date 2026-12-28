//! The app's table of languages and its expected cases are what the engine writes. Set `VIMBAI_WRITE_LOCALES=1` to write them again
//! after the register changes.

use std::path::PathBuf;

use vimbai_internationalisation::locales::LocaleRegistry;
use vimbai_internationalisation::providers::{dart_table, expected_cases};

fn app() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../apps/flutter")
}

fn same_or_write(path: PathBuf, written: String) {
    if std::env::var_os("VIMBAI_WRITE_LOCALES").is_some() {
        std::fs::write(&path, &written).expect("written");
        return;
    }
    let held = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        held == written,
        "{} is not what the engine writes; run VIMBAI_WRITE_LOCALES=1 cargo test -p vimbai_internationalisation",
        path.display()
    );
}

#[test]
fn the_app_holds_the_engines_languages_and_is_tested_against_the_engines_own_writing() {
    let held = LocaleRegistry::bundled();
    same_or_write(
        app().join("lib/core/locale/held_locales.g.dart"),
        dart_table(&held).expect("a table"),
    );
    same_or_write(
        app().join("test/core/locale/expected_amounts.json"),
        expected_cases(&held).expect("cases"),
    );
}
