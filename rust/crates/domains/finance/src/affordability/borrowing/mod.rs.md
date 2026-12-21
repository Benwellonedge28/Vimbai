# Ownership

This file owns the affordability / borrowing module surface contract for Finance `affordability/borrowing`. The planned target `src/affordability/borrowing/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 651.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `borrowing_capacity.rs`, `debt_service_binding.rs`, `eligibility_evidence.rs`, `repayment_capacity.rs`, `repayment_stress.rs`. Importing the module makes no provider call and records no financial effect.

Capacity is an advisory estimate and must retain the exact debt service and income evidence basis.

# Integration

```text
qualified cash and obligations plus user assumptions
   ↓
affordability / borrowing module surface
   ↓
scoped planning review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible affordability / borrowing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture estimates monthly capacity USD30 with one missing debt record; result is incomplete, never an approved borrowing amount.

Apply [F02](../../../FINANCE-ACCEPTANCE-166.md#f02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
