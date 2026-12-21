# Ownership

This file owns the integration / investment module surface contract for Finance `integration/investment`. The planned target `src/integration/investment/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 1505.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Finance owns advisory plan records only; actor identity and ownership come from independent ports. Use effective dates and stable IDs instead of labels. Expose only the mapped local interfaces: `investment_exposure.rs`, `investment_income.rs`, `investment_performance.rs`, `portfolio_position.rs`. Importing the module makes no provider call and records no financial effect.

Investment observations preserve currency and owner date; projected value does not become booked income.

# Integration

```text
authorized Book context and independent financial references
   ↓
integration / investment module surface
   ↓
Finance planning and authorized applications
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible integration / investment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `SourceUnavailable`, `UnsupportedEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `context_revision`, `effective_date`, `observation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A portfolio observation USD40 plus projected income USD5 remain separate and no posting is emitted.

Apply [F01](../../../FINANCE-ACCEPTANCE-166.md#f01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
