# Partner closure and revaluation model

Pinned source: [rust/crates/calculations/equity_payroll/src/partnership_closure.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/equity_payroll/src/partnership_closure.rs). Git blob `0b026997ee2baaf055ed8c5087f6f45015670d58`.

**Observed at the pin.** dissolve_partnership models realization and settlements; revalue_partnership generates gain/loss suggestions under goodwill setting.

**Implementation and preservation contract.** Keep zero-loss and creditor fallback and goodwill branches, no dissolution or payment.

**Acceptance and floor.** Equal book value and proceeds, missing creditor cash input and distinct goodwill branches.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).
