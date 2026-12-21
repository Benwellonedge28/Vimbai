# Ownership

This file owns the capital strategy module surface contract for Finance `capital_strategy`. The planned target `src/capital_strategy/mod.rs` appears in the [pinned master](../../FINANCE-DESIGN.md) at source line 787.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

A finance plan cannot move money; recording a proposed refinancing, fee or arrangement does not settle an obligation. Qualified observations require independently scoped receipts. Expose only the mapped local interfaces: `capital_constraints.rs`, `capital_objective.rs`, `capital_structure_scenario.rs`, `cost_of_capital_binding.rs`, `debt_impact_binding.rs`, `equity_impact_binding.rs`, `external_capital.rs`, `financing_mix.rs`, `internal_capital.rs`, `leverage_binding.rs`, `recommendation.rs`, `target_structure.rs`. Importing the module makes no provider call and records no financial effect.

A proposed financing mix must preserve its component source references and exact currencies; no money movement follows.

# Integration

```text
approved financing terms and verified external records
   ↓
capital strategy module surface
   ↓
Finance scenario review and Treasury observations
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible capital strategy module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsIncomplete`, `ReceiptUnverified`, `IncompatibleCurrency`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `financing_edition`, `term_window`, `cash_flow_ref`, `settlement_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A planned USD60 internal and USD40 external scenario returns USD100 proposed capital; independently verified proceeds remain absent.

Apply [F03](../../FINANCE-ACCEPTANCE-166.md#f03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
