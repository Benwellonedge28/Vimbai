# Historical stamp vectors

`vectors.json` holds three entries stamped the way entries were stamped before format 1, each with the stamp before it and its own. The
stamps were worked out with Python's `hashlib` and `json`, separately from this crate. `tests/compatibility.rs` checks that the crate
still gives every old stamp exactly, so histories written before format 1 keep verifying.
