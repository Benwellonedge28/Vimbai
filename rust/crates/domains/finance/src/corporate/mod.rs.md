# Ownership

This file owns the corporate module surface contract for Finance `corporate`. The planned target `src/corporate/mod.rs` appears in the [pinned master](../../FINANCE-DESIGN.md) at source line 1407.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

A finance plan cannot move money; recording a proposed refinancing, fee or arrangement does not settle an obligation. Qualified observations require independently scoped receipts. Expose only the mapped local interfaces: `acquisition_financing_binding.rs`, `capital_allocation_strategy.rs`, `capital_investment_strategy.rs`, `corporate_financial_context.rs`, `dividend_strategy_binding.rs`, `financial_objectives.rs`, `financial_restructuring.rs`, `financial_strategy.rs`, `financing_strategy.rs`, `growth_financing.rs`, `strategic_financial_review.rs`, `working_capital_strategy.rs`. Importing the module makes no provider call and records no financial effect.

Capital allocation strategy remains distinct from actual funded projects and recognised positions.

# Integration

```text
approved financing terms and verified external records
   ↓
corporate module surface
   ↓
Finance scenario review and Treasury observations
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible corporate module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsIncomplete`, `ReceiptUnverified`, `IncompatibleCurrency`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `financing_edition`, `term_window`, `cash_flow_ref`, `settlement_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A corporate plan proposes USD70 for project A, but no independent capital receipt exists; allocation remains proposed.

Apply [F03](../../FINANCE-ACCEPTANCE-166.md#f03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
