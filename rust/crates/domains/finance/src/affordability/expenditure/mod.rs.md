# Ownership

This file owns the affordability / expenditure module surface contract for Finance `affordability/expenditure`. The planned target `src/affordability/expenditure/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 659.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `opportunity_cost_binding.rs`, `project_affordability.rs`, `purchase_affordability.rs`, `recurring_affordability.rs`. Importing the module makes no provider call and records no financial effect.

Separate one-off purchase scenarios from recurring commitments and compare equal currency and horizon.

# Integration

```text
qualified cash and obligations plus user assumptions
   ↓
affordability / expenditure module surface
   ↓
scoped planning review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible affordability / expenditure module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A USD20 purchase plus USD5 monthly recurring cost yields different one-month and three-month plans, with neither booked as actual.

Apply [F02](../../../FINANCE-ACCEPTANCE-166.md#f02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
