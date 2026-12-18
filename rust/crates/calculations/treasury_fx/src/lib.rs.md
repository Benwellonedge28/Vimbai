# Treasury numerical facade

Pinned source: [rust/crates/calculations/treasury_fx/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/lib.rs). Git blob `2fb690a8709349a85b7c183dec631719e8a5a68e`.

**Observed at the pin.** Exports analytics, cash, FX, liquidity and derivative model modules under stable public paths.

**Implementation and preservation contract.** Preserve facade and Common ownership; no settlement or currently mounted API inferred.

**Acceptance and floor.** Verify existing imports and dispatch parity on direct fixture; no external calls.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
