<!-- Recovery module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the restructuring / recovery module surface contract for Finance `restructuring/recovery`. The pinned owner design declares `src/restructuring/recovery/mod.rs` at line 1219.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

A finance plan cannot move money; recording a proposed refinancing, fee or arrangement does not settle an obligation. Qualified observations require independently scoped receipts. Expose only the mapped local interfaces: `contingency_plan.rs`, `financial_recovery_plan.rs`, `funding_requirements.rs`, `recovery_milestones.rs`, `recovery_projection.rs`. Importing the module makes no provider call and records no financial effect. Verify these unchanged named child design contracts: `contingency_plan.rs`, `financial_recovery_plan.rs`, `funding_requirements.rs`, `recovery_milestones.rs`, `recovery_projection.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
approved financing terms and verified external records
   ↓
Recovery module composition
   ↓
Finance scenario review and Treasury observations
~~~

# Scalability

No semantic limit is imposed on eligible restructuring / recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TermsIncomplete`, `ReceiptUnverified`, `IncompatibleCurrency`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `financing_edition`, `term_window`, `cash_flow_ref`, `settlement_evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A trade-finance record carries a legacy paid label but no matched bank receipt. Show settlement unverified and leave owner balance unchanged. Exercise `contingency_plan.rs`, `financial_recovery_plan.rs`, `funding_requirements.rs`, `recovery_milestones.rs`, `recovery_projection.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
