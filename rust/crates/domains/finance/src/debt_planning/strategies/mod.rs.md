<!-- Src Debt Planning Strategies module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named strategies module interfaces, including `accelerated_repayment.rs`, `custom_strategy.rs`, `highest_interest_first.rs`, `minimum_payment.rs`, `proportional_repayment.rs`, `smallest_balance_first.rs`. The pinned owner design declares `src/debt_planning/strategies/mod.rs` at line 688.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

A finance plan cannot move money; recording a proposed refinancing, fee or arrangement does not settle an obligation. Qualified observations require independently scoped receipts. Expose only the mapped local interfaces: `accelerated_repayment.rs`, `custom_strategy.rs`, `highest_interest_first.rs`, `minimum_payment.rs`, `proportional_repayment.rs`, `smallest_balance_first.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `accelerated_repayment.rs`, `custom_strategy.rs`, `highest_interest_first.rs`, `minimum_payment.rs`, `proportional_repayment.rs`, `smallest_balance_first.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved financing terms and verified external records
   ↓
Src Debt Planning Strategies module boundary
   ↓
Finance scenario review and Treasury observations
~~~

# Scalability

No semantic limit is imposed on eligible debt planning / strategies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsIncomplete`, `ReceiptUnverified`, `IncompatibleCurrency`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `financing_edition`, `term_window`, `cash_flow_ref`, `settlement_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A trade-finance record carries a legacy paid label but no matched bank receipt. Show settlement unverified and leave owner balance unchanged. In a synthetic composition fixture, import each previously qualified child (`accelerated_repayment.rs`, `custom_strategy.rs`, `highest_interest_first.rs`, `minimum_payment.rs`, `proportional_repayment.rs`, `smallest_balance_first.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
