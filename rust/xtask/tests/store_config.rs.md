# Store configuration parity fixtures

Pinned source: [rust/xtask/tests/store_config.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/tests/store_config.rs). Git blob `7f76ab4456a2443af156303c19be48937dc66924`.

**Observed at the pin.** Tests real estate matched declarations, missing Secret key and missing service for configured store address.

**Implementation and preservation contract.** Never request real secrets or connect to database during static audit. Runtime store connectivity requires isolated execution separately.

**Acceptance and floor.** Mismatched secret key and unresolved service address surface distinct findings without disclosing values.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
