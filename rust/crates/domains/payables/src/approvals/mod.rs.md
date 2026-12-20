<!-- Src Approvals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `adjustment_approval_binding.rs`, `approval_context.rs`, `approval_evidence.rs`, `approval_expiry.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revocation.rs`, `batch_approval_binding.rs`, `delegated_approval_binding.rs`, `exception_approval_binding.rs`, `expense_approval_binding.rs`, `invoice_approval_binding.rs`, `obligation_approval_binding.rs`, `settlement_approval_binding.rs`. The pinned owner design declares `src/approvals/mod.rs` at line 1983.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Current authorization and approved revision govern scoped effect. Risk signals and arithmetic results are not accusations, permission or evidence of controlled obligations; unauthorized outputs reveal neither amount nor existence. Expose declared child interfaces: `adjustment_approval_binding.rs`, `approval_context.rs`, `approval_evidence.rs`, `approval_expiry.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revocation.rs`, `batch_approval_binding.rs`, `delegated_approval_binding.rs`, `exception_approval_binding.rs`, `expense_approval_binding.rs`, `invoice_approval_binding.rs`, `obligation_approval_binding.rs`, `settlement_approval_binding.rs`. Import is inert and cannot approve or move money. Verify the declared composition of these previously qualified child contracts: `adjustment_approval_binding.rs`, `approval_context.rs`, `approval_evidence.rs`, `approval_expiry.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revocation.rs`, `batch_approval_binding.rs`, `delegated_approval_binding.rs`, `exception_approval_binding.rs`, `expense_approval_binding.rs`, `invoice_approval_binding.rs`, `obligation_approval_binding.rs`, `settlement_approval_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
current scoped policy editions and qualified owner evidence
   ↓
Src Approvals interface composition
   ↓
approved decision and secure disclosure
~~~

# Scalability

No semantic limit is imposed on eligible approvals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `ScopeRevoked`, `PolicyUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AuthorityRef`, `PolicyEdition`, `SubjectScope`, `ExactAmount`, `Currency`, `Purpose`, `DecisionRevision`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An amended bill is R2 while an approved digest applies to R1. Revalidate current scope and require R2 approval; do not execute a payment from either decision. For this module, compare closure over `adjustment_approval_binding.rs`, `approval_context.rs`, `approval_evidence.rs`, `approval_expiry.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revocation.rs`, `batch_approval_binding.rs`, `delegated_approval_binding.rs`, `exception_approval_binding.rs`, `expense_approval_binding.rs`, `invoice_approval_binding.rs`, `obligation_approval_binding.rs`, `settlement_approval_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
