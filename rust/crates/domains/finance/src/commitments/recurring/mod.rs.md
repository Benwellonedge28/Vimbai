# Ownership

This file owns the commitments / recurring module surface contract for Finance `commitments/recurring`. The planned target `src/commitments/recurring/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 570.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `arrangement.rs`, `calendar_binding.rs`, `due_occurrence.rs`, `occurrence_identity.rs`, `recurrence_policy.rs`, `recurring_contribution.rs`, `recurring_expense.rs`, `recurring_income.rs`, `subscription.rs`. Importing the module makes no provider call and records no financial effect.

Occurrences derive from the declared recurrence version and period identity, not retrieval time.

# Integration

```text
qualified cash and obligations plus user assumptions
   ↓
commitments / recurring module surface
   ↓
scoped planning review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible commitments / recurring module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A monthly arrangement produces one March occurrence despite two repeated queries, and one distinct April occurrence.

Apply [F02](../../../FINANCE-ACCEPTANCE-166.md#f02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
