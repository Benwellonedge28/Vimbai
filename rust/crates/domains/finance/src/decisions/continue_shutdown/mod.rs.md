# Ownership

This file owns the decisions / continue shutdown module surface contract for Finance `decisions/continue_shutdown`. The planned target `src/decisions/continue_shutdown/mod.rs` appears in the [pinned master](../../../FINANCE-DESIGN.md) at source line 944.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Commercial and nonfinancial assumptions remain versioned and explainable. Never synthesize rates or reinterpret an advisory decision as recognized value or regulatory approval. Expose only the mapped local interfaces: `alternative_use.rs`, `avoidable_cost_binding.rs`, `contribution_binding.rs`, `decision_request.rs`, `evaluation.rs`, `restart_costs.rs`, `shutdown_costs.rs`, `unavoidable_cost_binding.rs`. Importing the module makes no provider call and records no financial effect.

Compare alternatives only on compatible scope and distinguish avoidable and unavoidable cost inputs.

# Integration

```text
dated cash-flow assumptions and qualified reference observations
   ↓
decisions / continue shutdown module surface
   ↓
decision review, never an execution adapter
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible decisions / continue shutdown module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AssumptionsIncomplete`, `FundingUnverified`, `ReviewRequired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `case_revision`, `valuation_basis`, `assumption_ref`, `risk_status`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A shutdown scenario has USD5 avoidable expense and USD3 continuing expense; the latter stays in both alternatives.

Apply [F04](../../../FINANCE-ACCEPTANCE-166.md#f04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
