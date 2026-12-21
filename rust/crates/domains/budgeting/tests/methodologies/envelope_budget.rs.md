# Ownership

This file owns the envelope budget verification fixture for Budgeting `tests/methodologies`. The planned target `tests/methodologies/envelope_budget.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3404.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Use an isolated scoped fixture for envelope budget. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

Respect exact envelope identity, capacity and approved residual treatment per currency. Do not transfer between envelopes on display label or let remainder disappear.

# Integration

```text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
envelope budget
   ↓
budgeted allocations and independent approval
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible envelope budget work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Allocate USD100 into E1 USD60 and E2 USD30 with residual USD10; explicitly report each bucket and residual. Attempt to allocate another USD15 from the unassigned amount and leave all buckets unchanged.

Shared acceptance context: Apply [D](../../BUDGETING-ACCEPTANCE-154.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
