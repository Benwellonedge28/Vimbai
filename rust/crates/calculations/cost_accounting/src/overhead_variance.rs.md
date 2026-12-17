# Capacity and overhead variance

Pinned source: [rust/crates/calculations/cost_accounting/src/overhead_variance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/overhead_variance.rs). Git blob `dd6241a2df2478db7a0a88f18e73c5b0f84b5ca8`.

**Observed at the pin.** Capacity uses rate×(actual−budget); comprehensive tracks absorbed−actual and separate spending/volume; adjustment reports net over−under plus treatment label.

**Implementation and preservation contract.** Preserve signs and zero under_absorbed; arbitrary supplied inputs may not reconcile and labels do not authorize write-offs.

**Acceptance and floor.** Rate5 capacity10/8 gives idle2, variance−10; equal absorbed/actual zero under_absorbed; over5 under8 net−3.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).
