# Ownership

This file owns the integration / treasury module surface contract for Finance `integration/treasury`. The planned target `src/integration/treasury/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 1498.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Finance owns advisory plan records only; actor identity and ownership come from independent ports. Use effective dates and stable IDs instead of labels. Expose only the mapped local interfaces: `debt_management.rs`, `financing_execution.rs`, `funding.rs`, `liquidity.rs`. Importing the module makes no provider call and records no financial effect.

# Integration

```text
authorized Book context and independent financial references
   ↓
integration / treasury module surface
   ↓
Finance planning and authorized applications
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible integration / treasury module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `SourceUnavailable`, `UnsupportedEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `context_revision`, `effective_date`, `observation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Retain [F01](../../../FINANCE-ACCEPTANCE-166.md#f01) as related regression evidence; it does not independently qualify this module. For its primary module case, apply [F03](../../../FINANCE-ACCEPTANCE-166.md#f03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/finance/FINANCE-DESIGN.md#L1498). This file documents a planned module, not current runtime behavior. Extend [F03](../../../FINANCE-ACCEPTANCE-166.md#f03) with an isolated synthetic fixture:

A legacy paid label with no matched scoped bank receipt leaves settlement unverified. Preserve Treasury's prior verified position and make no transfer or balance effect.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
