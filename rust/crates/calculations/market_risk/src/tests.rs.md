# Market model parity fixtures

Pinned source: [rust/crates/calculations/market_risk/src/tests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/tests.rs). Git blob `53e899be1f8a703464f6765643c73c8f80fed537`.

**Observed at the pin.** Tests cover pricing/Greeks, empty VaR, distress, credit grades/historical PD, fraud and capital outputs.

**Implementation and preservation contract.** Keep parity expectations separate from actual candidate execution and financial validation.

**Acceptance and floor.** Run exact-target fixture tests with separate pass receipts for empty portfolio and options/credit cases.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
