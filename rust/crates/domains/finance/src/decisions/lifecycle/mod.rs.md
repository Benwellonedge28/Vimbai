# Ownership

This file owns the decisions / lifecycle module surface contract for Finance `decisions/lifecycle`. The planned target `src/decisions/lifecycle/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 974.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Commercial and nonfinancial assumptions remain versioned and explainable. Never synthesize rates or reinterpret an advisory decision as recognized value or regulatory approval. Expose only the mapped local interfaces: `approval_binding.rs`, `evaluation.rs`, `implementation_binding.rs`, `outcome_review.rs`, `preparation.rs`, `review.rs`, `selection.rs`. Importing the module makes no provider call and records no financial effect.

Selection requires an explicitly supplied decision revision; no actual outcome inferred from selected status.

# Integration

```text
dated cash-flow assumptions and qualified reference observations
   ↓
decisions / lifecycle module surface
   ↓
decision review, never an execution adapter
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible decisions / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AssumptionsIncomplete`, `FundingUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_revision`, `valuation_basis`, `assumption_ref`, `risk_status`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A selected proposal has no implementation evidence; outcome remains pending when reviewed.

Apply [F04](../../../FINANCE-ACCEPTANCE-166.md#f04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
