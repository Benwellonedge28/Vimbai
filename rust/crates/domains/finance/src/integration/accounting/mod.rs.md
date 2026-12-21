# Ownership

This file owns the integration / accounting module surface contract for Finance `integration/accounting`. The planned target `src/integration/accounting/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 1490.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Finance owns advisory plan records only; actor identity and ownership come from independent ports. Use effective dates and stable IDs instead of labels. Expose only the mapped local interfaces: `financial_position.rs`, `financial_snapshot.rs`, `recognised_cash_flows.rs`, `recognised_expenses.rs`, `recognised_income.rs`. Importing the module makes no provider call and records no financial effect.

# Integration

```text
authorized Book context and independent financial references
   ↓
integration / accounting module surface
   ↓
Finance planning and authorized applications
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible integration / accounting module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `SourceUnavailable`, `UnsupportedEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `context_revision`, `effective_date`, `observation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Retain [F01](../../../FINANCE-ACCEPTANCE-166.md#f01) as related regression evidence; it does not independently qualify this module. For its primary module case, apply [F02](../../../FINANCE-ACCEPTANCE-166.md#f02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/finance/FINANCE-DESIGN.md#L1490). This file documents a planned module, not current runtime behavior. Extend [F02](../../../FINANCE-ACCEPTANCE-166.md#f02) with an isolated synthetic fixture:

Qualify USD100 verified cash, USD40 commitments and USD50 forecast as three separate facts. Compute USD60 uncommitted without posting or assigning forecast revenue to Accounting.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
