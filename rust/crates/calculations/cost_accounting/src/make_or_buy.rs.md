# Make or buy cost comparison

Pinned source: [rust/crates/calculations/cost_accounting/src/make_or_buy.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/make_or_buy.rs). Git blob `0a16b97b40cf8c3bd463feea9b321c8d52ca3126`.

**Observed at the pin.** Combines modeled make, buy and nonproduction costs; difference make−buy; strict cheaper selects MAKE, ties BUY; zero volume per-unit guard.

**Implementation and preservation contract.** Keep decision before rounding and qualitative ordering. Not purchase approval.

**Acceptance and floor.** Test exact tie, near ties with equal displayed cents, zero volume fixed costs and qualitative note.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
