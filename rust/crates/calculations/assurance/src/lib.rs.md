# Assurance JSON entrypoints

Pinned source: [rust/crates/calculations/assurance/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/lib.rs). Git blob `dfb9403d6ae4a438dc6d78e22162719081d26dae`.

**Observed at the pin.** Four from_json wrappers dispatch to due diligence, evidence, going concern and governance module functions.

**Implementation and preservation contract.** Preserve result/error passthrough and no authorization, posting or independent assurance effect.

**Acceptance and floor.** Compare each wrapper to direct result and negative fixture under same input; no date or metadata rewrite.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
