# Ownership

This file owns the income module surface contract for Finance `income`. The planned target `src/income/mod.rs` appears in the [pinned master](../../FINANCE-DESIGN.md) at source line 614.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `expected_income.rs`, `income_frequency.rs`, `income_normalisation.rs`, `income_reliability.rs`, `income_source.rs`, `recognised_income_binding.rs`, `reconciliation.rs`, `recurring_income_binding.rs`, `seasonal_income.rs`, `source_classification.rs`, `source_registry.rs`, `taxation_binding.rs`, `variable_income.rs`. Importing the module makes no provider call and records no financial effect.

Recognised income and expected recurring income use distinct status and frequency basis.

# Integration

```text
qualified cash and obligations plus user assumptions
   ↓
income module surface
   ↓
scoped planning review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible income module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A schedule estimates USD50 income and independent observation confirms USD30; recognised total remains USD30.

Apply [F02](../../FINANCE-ACCEPTANCE-166.md#f02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
