# Ownership

This file owns the affordability module surface contract for Finance `affordability`. The planned target `src/affordability/mod.rs` appears in the [pinned master](../../FINANCE-DESIGN.md) at source line 640.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `affordability_constraints.rs`, `assessment.rs`, `assessment_context.rs`, `available_resources.rs`, `borrowing/`, `committed_resources.rs`, `discretionary_capacity.rs`, `disposable_income.rs`, `essential_expenditure.rs`, `expenditure/`, `resilience/`. Importing the module makes no provider call and records no financial effect.

Available resources must exclude estimated but unreceived income and reserve each existing commitment only once.

# Integration

```text
qualified cash and obligations plus user assumptions
   ↓
affordability module surface
   ↓
scoped planning review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible affordability module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD100 observed balance and a repeated USD30 commitment ID produce USD70 uncommitted resources, not USD40.

Apply [F02](../../FINANCE-ACCEPTANCE-166.md#f02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
