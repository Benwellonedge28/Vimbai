# Exposure-weighted risk bands

Pinned source: [rust/crates/calculations/tax/src/risk.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/risk.rs). Git blob `a5df45fba305c2200909c03bd0e00adf57824e76`.

**Observed at the pin.** Risk multiplies input exposure by probability and uses strict overall 25k/100k/500k and per-risk10k/50k/250k bands.

**Implementation and preservation contract.** Retain threshold equality and empty semantics, no compliance outcome based on score.

**Acceptance and floor.** Overall exactly25000 stays lower; just above changes; empty set low.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
