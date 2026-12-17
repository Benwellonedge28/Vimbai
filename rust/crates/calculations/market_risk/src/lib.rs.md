# Market risk facade

Pinned source: [rust/crates/calculations/market_risk/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/lib.rs). Git blob `e851005b5db0751cb4d79b7a766bcc95b845489f`.

**Observed at the pin.** Exports options, VaR, credit, fraud, distress, regulatory and operational logic including operational JSON adapter.

**Implementation and preservation contract.** Keep pure exports and propagate parse errors; no trading, credit or mounted route authority.

**Acceptance and floor.** Compare direct and wrapper results with valid/invalid synthetic payloads.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
