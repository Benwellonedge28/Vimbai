# Inventory valuation estimator

Pinned source: [rust/crates/calculations/performance_measures/src/inventory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/inventory.rs). Git blob `40d3d29c5a45b36d465ceb8affb33968815a8697`.

**Observed at the pin.** calculate orders dated purchases, handles FIFO/LIFO/weighted average; JSON decoder defaults method to weighted average and uses Money internally in value path with legacy f64 output.

**Implementation and preservation contract.** Preserve current opening-layer order, defaults and rounding; this is no stock writer and output not approved accounting method. Do not present legacy float output as exact journal evidence.

**Acceptance and floor.** Use two dated one-unit layers at 2.50 and 3.25 and one sold; each method picks or averages different value; preserve JSON invalid/missing-input baseline separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
