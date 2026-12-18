# Going concern compatibility heuristic

Pinned source: [rust/crates/calculations/assurance/src/going_concern.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/going_concern.rs). Git blob `58309205844d8b0d6072b88a18ca5e81534b8cb4`.

**Observed at the pin.** assess derives clamped liquidity/solvency metrics, counts four risk indicators; reports arrears/extensions without counting them; fixed date 2024-06-30.

**Implementation and preservation contract.** Keep legacy verdict and date without claiming freshness, actual viability or audit opinion.

**Acceptance and floor.** Arrears/extensions alter disclosures not verdict; check fixed date and boundaries around liquidity30 and50.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
