<!-- Src Figures interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `ageing_total.rs`, `allocation_total.rs`, `creditor_total.rs`, `currency_total_binding.rs`, `discount_entitlement.rs`, `instalment_total.rs`, `monetary_reconciliation.rs`, `obligation_total.rs`, `outstanding_amount.rs`, `residual_allocation.rs`, `retention_amount.rs`, `settlement_total.rs`, `unapplied_amount.rs`. The pinned owner design declares `src/figures/mod.rs` at line 1937.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Expose declared child interfaces: `ageing_total.rs`, `allocation_total.rs`, `creditor_total.rs`, `currency_total_binding.rs`, `discount_entitlement.rs`, `instalment_total.rs`, `monetary_reconciliation.rs`, `obligation_total.rs`, `outstanding_amount.rs`, `residual_allocation.rs`, `retention_amount.rs`, `settlement_total.rs`, `unapplied_amount.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `ageing_total.rs`, `allocation_total.rs`, `creditor_total.rs`, `currency_total_binding.rs`, `discount_entitlement.rs`, `instalment_total.rs`, `monetary_reconciliation.rs`, `obligation_total.rs`, `outstanding_amount.rs`, `residual_allocation.rs`, `retention_amount.rs`, `settlement_total.rs`, `unapplied_amount.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current scoped policy editions and qualified owner evidence
   ↓
Src Figures interface composition
   ↓
approved decision and secure disclosure
~~~

# Scalability

No semantic limit is imposed on eligible figures module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision. For this module, compare closure over `ageing_total.rs`, `allocation_total.rs`, `creditor_total.rs`, `currency_total_binding.rs`, `discount_entitlement.rs`, `instalment_total.rs`, `monetary_reconciliation.rs`, `obligation_total.rs`, `outstanding_amount.rs`, `residual_allocation.rs`, `retention_amount.rs`, `settlement_total.rs`, `unapplied_amount.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
