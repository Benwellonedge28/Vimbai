# Independent financial-integrity test crate

Pinned source: [rust/tests/financial-integrity/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/tests/financial-integrity/src/lib.rs). Git blob `1a3745c7df3c093e8ad84d0ebdf78fbcb91bbeeb`.

**Observed at the pin.** The root hosts the independent suite contract; executable fixtures sit in tests rather than service or kernel modules.

**Implementation and preservation contract.** Keep independent public-surface boundary and Safe Rust. No merging checks into production module to hide regression.

**Acceptance and floor.** Build fixture crate as a distinct candidate target and verify named tests are actually inventoried and run.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
