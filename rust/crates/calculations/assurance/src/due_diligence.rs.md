# Due diligence heuristic

Pinned source: [rust/crates/calculations/assurance/src/due_diligence.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/due_diligence.rs). Git blob `82e76cfe4ebc993b1128b394e7e96470353fd2f7`.

**Observed at the pin.** assess derives ratios and fixed points including negative margin20, debt ratio above0.7 adds15 and legal/regulatory items add5 each; bands strictly above25 and50; date echoed.

**Implementation and preservation contract.** Preserve exact thresholds and fallback labels. Heuristic input is not verified evidence or due diligence clearance.

**Acceptance and floor.** Exercise exactly25 and50 versus above, negative margin with legal count, and missing date with no clock minting.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
