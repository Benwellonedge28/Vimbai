# Ownership

This file owns acceptance for 1,458 new Budgeting file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

The current [appropriation control](src/appropriation_control.rs) writes a transaction before its balance update and allows spending beyond committed amounts in its legacy route. The new qualified route must use original-operation reconciliation, atomic controls and separately approved exceptions. Current [Budget Register](src/budget_register.rs) treats absent account keys in the supplied spending map as zero; require a complete qualified source before treating absence as verified zero. Existing [rolling forecast](src/rolling_forecast.rs) permits a caller-provided actual; never carry it into qualified actuals without Accounting evidence.

- `src/activity_based_budget/mod.rs` (planned; not in the current draft) overlaps [activity_based_budget.rs](src/activity_based_budget.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/appropriation_control/mod.rs` (planned; not in the current draft) overlaps [appropriation_control.rs](src/appropriation_control.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/budget_register/mod.rs` (planned; not in the current draft) overlaps [budget_register.rs](src/budget_register.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/figures/mod.rs` (planned; not in the current draft) overlaps [figures.rs](src/figures.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/master_budget/mod.rs` (planned; not in the current draft) overlaps [master_budget.rs](src/master_budget.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/profit_loss/mod.rs` (planned; not in the current draft) overlaps [profit_loss.rs](src/profit_loss.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/rolling_forecast/mod.rs` (planned; not in the current draft) overlaps [rolling_forecast.rs](src/rolling_forecast.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/scenario_budget/mod.rs` (planned; not in the current draft) overlaps [scenario_budget.rs](src/scenario_budget.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/scenario_modeling/mod.rs` (planned; not in the current draft) overlaps [scenario_modeling.rs](src/scenario_modeling.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/sensitivity_analysis/mod.rs` (planned; not in the current draft) overlaps [sensitivity_analysis.rs](src/sensitivity_analysis.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.
- `src/zero_based_budget/mod.rs` (planned; not in the current draft) overlaps [zero_based_budget.rs](src/zero_based_budget.rs); introduce children first, keep the flat root active and make any root move atomically with compatibility coverage.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Budgeting qualification and recovery
   ↓
authorized consumers and independent financial evidence
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with explicit configured budgets and complete contents.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Never carry out live financial transfers, source mutation beyond owned test records, or real regulatory/authority actions.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

Case D allocates USD 100.01 as USD 33.34, 33.34 and 33.33 by stable recipient identity; no eligible nonzero weight means the original amount stays unallocated. Approved budget, reserved amount and posted spend never collapse into one field. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## A

**NotRun.** Two lines share an account but use different department IDs. Both remain retrievable and a USD 0.00 line stays explicit after an approved revision.

## B

**NotRun.** USD 100 approved budget, USD 70 qualified actual and USD 20 unverified receipt give USD 70 verified actual and a separate pending USD 20, not USD 90.

## C

**NotRun.** Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice.

## D

**NotRun.** Allocate USD 100.01 equally using 2dp and stable recipient IDs: 33.34, 33.34, 33.33. A zero total driver leaves USD 100.01 unallocated and returns UndefinedBasis.

## E

**NotRun.** A fixed-budget forecast is USD 100 with no confidence evidence. Report point estimate and IntervalUnavailable, not ±10%. Reject a cyclic scenario plan before evaluating any node.

## F

**NotRun.** USD 100 and EUR 100 remain a currency basket. A qualified rate 1.20 USD/EUR yields a USD 220 projected view with originals retained and no movement or posting.

## G

**NotRun.** A USD 0 budget with USD 15 verified actual gives an absolute difference of USD 15 under the fixture convention and an undefined relative percentage, never 0%.

## H

**NotRun.** Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again.

## J

**NotRun.** Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged.

## K

**NotRun.** Two projections have equal amounts but one maps to the wrong Book. Refuse qualified cutover; leave legacy reads and approved writer intact.

## W

**NotRun.** Read 501 matching lines from a pinned snapshot, including two pages. The complete result remains 501; cancellation returns incomplete coverage.
