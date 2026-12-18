# Safe Rust and Book-policy suite

Pinned source: [rust/xtask/tests/standing_rules.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/standing_rules.rs). Git blob `3e2e7da1c410c697fe4b6b43173b87018f765fbc`.

**Observed at the pin.** Covers crate-root attribute, actual unsafe versus discussion, tracked Python, Book-specific literals, defaults, invalid rules and compatibility fields.

**Implementation and preservation contract.** Keep parsed policy scope and explicit negative cases. Tests here do not certify every feature configuration or non-first-party dependency.

**Acceptance and floor.** Malformed rule data, empty scan and added progress field all fail; safe test/protocol exemptions are scoped.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
