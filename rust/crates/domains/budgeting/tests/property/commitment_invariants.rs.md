# Ownership

This file owns the commitment invariants verification fixture for Budgeting `tests/property`. The planned target `tests/property/commitment_invariants.rs` appears in the [pinned master](../../BUDGETING-DESIGN.md) at pinned source line 3504.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Use an isolated scoped fixture for commitment invariants. Assert exact input and output status, receipt owner and whether the configured backend qualified; absence of evidence is never a pass.

For each replayable committed state, original held amount equals exact remaining plus separately applied liquidations and releases, with each outcome idempotent.

# Integration

```text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
commitment invariants
   ↓
budgeted allocations and independent approval
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible commitment invariants work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Generate bounded combinations of positive scale-six increments below hold USD10. Check invariant on every operation, order, replay and deliberate one-unit overshoot, where overshoot preserves previous receipt and balances.

Shared acceptance context: Apply [D](../../BUDGETING-ACCEPTANCE-154.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
