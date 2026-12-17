# Performance measure module exports

Pinned source: [rust/crates/calculations/performance_measures/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/lib.rs). Git blob `aa616326dbfc8c4b42f3d4f842d501213f92231e`.

**Observed at the pin.** Exports controls, scorecard, profit, realization, inventory and FX functions; shared numeric helpers come from Common.

**Implementation and preservation contract.** Keep exports and no state/clock I/O; callers supply dates. Do not introduce another numeric authority or treat module export as mounted API.

**Acceptance and floor.** Compile all existing import paths and compare public wire parity fixtures independently of routed capability.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
