# Ownership

This file owns the decisions / operating alternatives module surface contract for Finance `decisions/operating_alternatives`. The planned target `src/decisions/operating_alternatives/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 955.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Commercial and nonfinancial assumptions remain versioned and explainable. Never synthesize rates or reinterpret an advisory decision as recognized value or regulatory approval. Expose only the mapped local interfaces: `capacity_decision_binding.rs`, `expand_or_contract.rs`, `lease_or_purchase.rs`, `make_or_buy_binding.rs`, `outsource_or_retain.rs`, `replace_or_repair.rs`, `special_order_binding.rs`. Importing the module makes no provider call and records no financial effect.

Comparable alternatives must use equal horizon and distinguish nonfinancial constraints from numeric results.

# Integration

```text
dated cash-flow assumptions and qualified reference observations
   ↓
decisions / operating alternatives module surface
   ↓
decision review, never an execution adapter
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible decisions / operating alternatives module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AssumptionsIncomplete`, `FundingUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_revision`, `valuation_basis`, `assumption_ref`, `risk_status`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One option has one-month estimate USD10, the other two-month estimate USD10; report not directly comparable.

Apply [F04](../../../FINANCE-ACCEPTANCE-166.md#f04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
