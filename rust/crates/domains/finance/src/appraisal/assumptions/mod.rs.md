# Ownership

This file owns the appraisal / assumptions module surface contract for Finance `appraisal/assumptions`. The planned target `src/appraisal/assumptions/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 841.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Commercial and nonfinancial assumptions remain versioned and explainable. Never synthesize rates or reinterpret an advisory decision as recognized value or regulatory approval. Expose only the mapped local interfaces: `discount_rate.rs`, `exchange_rate.rs`, `growth_rate.rs`, `inflation.rs`, `project_lifetime.rs`, `uncertainty.rs`. Importing the module makes no provider call and records no financial effect.

Each assumption is explicit and versioned; missing assumptions cannot silently use an active edition.

# Integration

```text
dated cash-flow assumptions and qualified reference observations
   ↓
appraisal / assumptions module surface
   ↓
decision review, never an execution adapter
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible appraisal / assumptions module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AssumptionsIncomplete`, `FundingUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_revision`, `valuation_basis`, `assumption_ref`, `risk_status`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A scenario pinned to rate A replayed after publication of B remains pinned to A, or incomplete if A is unavailable.

Apply [F04](../../../FINANCE-ACCEPTANCE-166.md#f04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
