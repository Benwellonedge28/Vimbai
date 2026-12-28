#![forbid(unsafe_code)]

//! What every version of this crate has to answer, on every kind of computer. The questions and answers are in `test_vectors`; the
//! answers were worked out without this crate.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use vimbai_common::cryptography::hashing::sha256;
use vimbai_common::errors::CommonError;
use vimbai_common::foundation::{Name, SemanticEdition};
use vimbai_common::numeric::decimal::{canonical_decimal, parse_decimal, Decimal};
use vimbai_common::numeric::decimal::{CANONICAL_EDITION, CANONICAL_NAME};
use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::{WorkBudget, WorkCost};

#[path = "allocation/cases.rs"]
mod allocation;
#[path = "arithmetic/cases.rs"]
mod arithmetic;
#[path = "compatibility/cases.rs"]
mod compatibility;
#[path = "concurrency/cases.rs"]
mod concurrency;
#[path = "conformance/cases.rs"]
mod conformance;
#[path = "cryptography/cases.rs"]
mod cryptography;
#[path = "determinism/cases.rs"]
mod determinism;
#[path = "encoding/cases.rs"]
mod encoding;
#[path = "identifiers/cases.rs"]
mod identifiers;
#[path = "monetary/cases.rs"]
mod monetary;
#[path = "precision/cases.rs"]
mod precision;
#[path = "properties/cases.rs"]
mod properties;
#[path = "resource_limits/cases.rs"]
mod resource_limits;
#[path = "temporal/cases.rs"]
mod temporal;

/// The answer as text. A failure is written as its code.
type Answer = Result<String, CommonError>;
/// `None` for an operation the group does not know, which is not a pass.
type Group = fn(&Case) -> Option<Answer>;

const GROUPS: [(&str, Group); 14] = [
    ("allocation", allocation::run),
    ("arithmetic", arithmetic::run),
    ("compatibility", compatibility::run),
    ("concurrency", concurrency::run),
    ("conformance", conformance::run),
    ("cryptography", cryptography::run),
    ("determinism", determinism::run),
    ("encoding", encoding::run),
    ("identifiers", identifiers::run),
    ("monetary", monetary::run),
    ("precision", precision::run),
    ("properties", properties::run),
    ("resource_limits", resource_limits::run),
    ("temporal", temporal::run),
];

/// One question. Numbers in it are text, because a JSON number may lose digits.
struct Case {
    id: String,
    operation: String,
    given: Value,
    expected: String,
}

impl Case {
    fn read(case: &Value) -> Self {
        let text = |name: &str| {
            case[name]
                .as_str()
                .expect("a case has text here")
                .to_string()
        };
        Case {
            id: text("id"),
            operation: text("operation"),
            given: case["given"].clone(),
            expected: text("expected"),
        }
    }

    fn text(&self, name: &str) -> &str {
        let text = self.given[name].as_str();
        text.unwrap_or_else(|| panic!("{} needs the text {name}", self.id))
    }

    fn list(&self, name: &str) -> Vec<&str> {
        let list = self.given[name].as_array();
        let list = list.unwrap_or_else(|| panic!("{} needs the list {name}", self.id));
        list.iter()
            .map(|entry| entry.as_str().expect("a list of texts"))
            .collect()
    }

    fn number<T: std::str::FromStr>(&self, name: &str) -> T {
        let number = self.text(name).parse().ok();
        number.unwrap_or_else(|| panic!("{} needs the number {name}", self.id))
    }

    fn decimal(&self, name: &str) -> Result<Decimal, CommonError> {
        parse_decimal(self.text(name), &mut budget())
    }
}

/// Enough for every case that is not about running out.
fn budget() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: 100_000_000,
        bytes: 100_000_000,
    })
}

fn written(value: &Decimal) -> Answer {
    let edition = SemanticEdition::new(Name::new(CANONICAL_NAME)?, CANONICAL_EDITION)?;
    canonical_decimal(value, &edition, &mut budget())
}

fn fraction(value: &Rational) -> String {
    format!("{}/{}", value.numerator(), value.denominator())
}

fn vectors() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("test_vectors")
}

fn read(path: &Path) -> (Vec<u8>, Value) {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let value = serde_json::from_slice(&bytes).expect("the vectors are JSON");
    (bytes, value)
}

type Inventory<'a> = Vec<(&'a str, Vec<&'a str>)>;

/// Everything that is wrong between the groups that must be there, the cases the manifest lists and the cases that were found.
fn inventory_faults(required: &[&str], listed: &Inventory, found: &Inventory) -> Vec<String> {
    let mut faults = Vec::new();
    for (group, _) in listed {
        if !required.contains(group) {
            faults.push(format!("unknown group {group}"));
        }
    }
    let mut ids = BTreeSet::new();
    for group in required {
        let named = |inventory: &Inventory| -> Vec<Vec<String>> {
            let of_group = inventory.iter().filter(|(name, _)| name == group);
            of_group
                .map(|(_, cases)| cases.iter().map(ToString::to_string).collect())
                .collect()
        };
        let (listed, found) = (named(listed), named(found));
        let ([listed], [found]) = (&listed[..], &found[..]) else {
            faults.push(format!("group {group} is not there exactly once"));
            continue;
        };
        if found.is_empty() {
            faults.push(format!("group {group} is empty"));
        }
        for id in found {
            if !ids.insert(id.clone()) {
                faults.push(format!("case {id} is there twice"));
            }
            if !listed.contains(id) {
                faults.push(format!("case {id} is not listed"));
            }
        }
        for id in listed.iter().filter(|id| !found.contains(id)) {
            faults.push(format!("case {id} is missing"));
        }
    }
    faults
}

#[test]
fn every_case_passes_and_none_is_missing() {
    let (_, manifest) = read(&vectors().join("manifest.json"));
    assert_eq!(
        manifest["edition"], "1",
        "an unknown edition is not guessed at"
    );
    let entries = manifest["groups"].as_array().expect("a list of groups");
    let files: Vec<(&str, Value)> = entries
        .iter()
        .map(|entry| {
            let name = entry["name"].as_str().expect("a name");
            let (bytes, file) = read(&vectors().join(name).join("vectors.json"));
            let digest = sha256(&bytes).hex();
            assert_eq!(entry["sha256"], digest.as_str(), "{name} was changed");
            assert_eq!(file["edition"], "1", "{name}");
            (name, file)
        })
        .collect();

    let ids = |cases: &'_ Value, id: fn(&Value) -> Option<&str>| -> Vec<String> {
        let cases = cases.as_array().expect("a list of cases");
        cases
            .iter()
            .map(|case| id(case).expect("an id").to_string())
            .collect()
    };
    let listed: Vec<_> = entries
        .iter()
        .map(|entry| {
            (
                entry["name"].as_str().expect("a name"),
                ids(&entry["cases"], Value::as_str),
            )
        })
        .collect();
    let found: Vec<_> = files
        .iter()
        .map(|(name, file)| (*name, ids(&file["cases"], |case| case["id"].as_str())))
        .collect();
    fn borrowed<'a>(owned: &'a [(&'a str, Vec<String>)]) -> Inventory<'a> {
        let each = owned.iter();
        each.map(|(name, ids)| (*name, ids.iter().map(String::as_str).collect()))
            .collect()
    }
    let required = GROUPS.map(|(name, _)| name);
    let faults = inventory_faults(&required, &borrowed(&listed), &borrowed(&found));
    assert!(faults.is_empty(), "{faults:#?}");

    let mut failures = Vec::new();
    for (name, run) in GROUPS {
        let (_, file) = files
            .iter()
            .find(|(group, _)| *group == name)
            .expect("checked above");
        for case in file["cases"]
            .as_array()
            .expect("a list of cases")
            .iter()
            .map(Case::read)
        {
            let answer = match run(&case) {
                Some(Ok(answer)) => answer,
                Some(Err(error)) => error.code().to_string(),
                None => "unsupported".to_string(),
            };
            if answer != case.expected {
                failures.push(format!("{}: {answer}, not {}", case.id, case.expected));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
