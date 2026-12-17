# Partnership allocations and goodwill

Pinned source: [rust/crates/calculations/equity_payroll/src/partnership.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/partnership.rs). Git blob `dc559c9cb2edcde097a255ebd9caef322c4e2dd2`.

**Observed at the pin.** partner_buyout compares payable/payment and allocates adjustments by remaining shares; goodwill uses super-profit times years; allocate_profit deducts salary/interest then floors residual.

**Implementation and preservation contract.** Keep signs and zero-share behavior. No ownership changes or financial effects.

**Acceptance and floor.** All-zero shares branch, loss residual zero and profit below benchmark.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
