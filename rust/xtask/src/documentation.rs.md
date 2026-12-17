# Repository documentation index validation

Source: [rust/xtask/src/documentation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/documentation.rs). Pinned Git blob `acaf340d7c9431e6ec8073027e67cfc9c3bcd71e`.

**Observed source behavior:** Checks docs tree coverage, stale doc references, declared xtask commands against main dispatch, domain page count and named tests.

**Continuation and compatibility contract:** Leave the existing docs index contract unchanged. A future per-file companion audit must declare archive/commit scope and compare exact paths rather than substitute this general index check.

**Acceptance and proof limit:** Missing docs/README path, stale command and incorrect count retain findings. Green index code cannot prove each Rust file is fully specified.

Design-only; runtime evidence NotRun.
