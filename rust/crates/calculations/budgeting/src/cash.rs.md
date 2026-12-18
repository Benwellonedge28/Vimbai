# Twelve-month cash projection

Pinned source: [rust/crates/calculations/budgeting/src/cash.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/cash.rs). Git blob `447913e0ddaff243ada5455b3bb33823ed71efbe`.

**Observed at the pin.** prepare_cash_budget applies quarter timing tags and separates cumulative flows from financing-adjusted closing; absent numeric JSON values default zero.

**Implementation and preservation contract.** Model only; preserve financing, closing and cumulative concepts. No financing or settlement authority.

**Acceptance and floor.** Pinned first month closing5000 with financing5000 and cumulative0; cash receipts60000 payments90000 peak financing10000; Q4 starts month10.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).
