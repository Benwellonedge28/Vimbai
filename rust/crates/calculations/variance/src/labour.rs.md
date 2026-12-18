# Labour variance sign by endpoint

Pinned source: [rust/crates/calculations/variance/src/labour.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/variance/src/labour.rs). Git blob `1d1ce6474f7995b15d4bb94c9df31e0dadca8d15`.

**Observed at the pin.** labour_variance rate=(SR−AR)×AH and efficiency=(SH−AH)×SR; zero standard hours substitutes actual output×hours per unit; idle negative. Department labour uses opposite cost sign.

**Implementation and preservation contract.** Keep route-specific signs and flex rule, no payroll/time ledger writes; qualified data provenance stays external.

**Acceptance and floor.** SR10 AR12 AH5 rate−10 in variance main and +10 in department convention; include zero SH and idle-hour checks.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
