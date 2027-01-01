//! Old histories across the public face: every entry stamped before format 1, in the historical vectors worked out separately, still gets
//! exactly its old stamp, linked to the one before.

#![forbid(unsafe_code)]

use serde_json::Value;
use vimbai_ledger_core::integrity::hash_chains::legacy::legacy_stamp;

#[test]
fn every_old_stamp_is_reproduced_exactly() {
    let held: Value = serde_json::from_str(include_str!("../test_vectors/historical/vectors.json"))
        .expect("the vectors read");
    assert_eq!(held["version"], 1);
    let mut before = held["genesis"].as_str().expect("a genesis").to_owned();
    let vectors = held["vectors"].as_array().expect("a list");
    assert_eq!(vectors.len(), 3);
    for one in vectors {
        assert_eq!(one["prev_hash"].as_str(), Some(before.as_str()));
        let stamp = legacy_stamp(&before, &one["entry"]).expect("a stamp");
        assert_eq!(
            Some(stamp.as_str()),
            one["entry_hash"].as_str(),
            "{}",
            one["entry"]["id"]
        );
        before = stamp;
    }
}

#[test]
fn every_vector_set_matches_the_manifest_and_none_is_missing() {
    use sha2::{Digest, Sha256};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test_vectors");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("manifest.json")).expect("the manifest reads"),
    )
    .expect("the manifest parses");
    let listed: Vec<&Value> = manifest["sets"]
        .as_array()
        .expect("a list")
        .iter()
        .collect();
    for set in &listed {
        let path = set["path"].as_str().expect("a path");
        let bytes = std::fs::read(root.join(path))
            .unwrap_or_else(|_| panic!("{path} is listed but missing"));
        let digest: String = Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(digest, set["sha256"], "{path} changed without the manifest");
        let doc: Value = serde_json::from_slice(&bytes).expect("a set parses");
        assert_eq!(
            doc["version"].as_u64().unwrap_or(1),
            set["version"].as_u64().expect("a version"),
            "{path}"
        );
    }
    let mut on_disk = Vec::new();
    for folder in std::fs::read_dir(&root)
        .expect("the folder reads")
        .flatten()
        .filter(|one| one.path().is_dir())
    {
        for file in std::fs::read_dir(folder.path())
            .expect("a folder reads")
            .flatten()
        {
            let name = file.file_name().into_string().expect("a name");
            if name.ends_with(".json") {
                on_disk.push(format!(
                    "{}/{name}",
                    folder.file_name().into_string().expect("a name")
                ));
            }
        }
    }
    on_disk.sort();
    let mut named: Vec<String> = listed
        .iter()
        .map(|set| set["path"].as_str().expect("a path").to_owned())
        .collect();
    named.sort();
    assert_eq!(on_disk, named, "every vector set is listed once");
}
