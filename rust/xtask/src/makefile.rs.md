# Makefile wrapper consistency

Pinned source: [rust/xtask/src/makefile.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/makefile.rs). Git blob `730790b50f02e18c8084e20707de601c8595cdd4`.

**Observed at the pin.** targets, phony_targets, described_targets and xtask_commands feed makefile_claims for declared, documented and dispatched wrappers.

**Implementation and preservation contract.** Preserve static format scope and check otherwise-shadowed phony targets. Running Make or its recipes is separate from text validity.

**Acceptance and floor.** Fixtures omit .PHONY or help text and reference nonexistent xtask command; each has its own finding.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).
