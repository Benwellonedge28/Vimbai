<!-- Src Workflow interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_authority_reference.rs`, `approval_decision.rs`, `approval_evidence.rs`, `approval_policy_reference.rs`, `approval_revocation.rs`, `approval_scope.rs`, `approval_threshold_reference.rs`, `budget_activation.rs`, `budget_approval_request.rs`, `budget_closure.rs`, `budget_negotiation.rs`, `budget_preparation.rs`, `budget_publication.rs`, `budget_reopening.rs`, `budget_review.rs`, `budget_revision.rs`, `budget_submission.rs`, `budget_workflow_reference.rs`, `segregation_of_duties_reference.rs`. The pinned owner design declares `src/workflow/mod.rs` at line 1579.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Approval, current grant, consumption and financial posting are separate checks. Evidence refers to an exact scoped source revision. A workflow status or valid checksum does not certify actuals, payout or compliance. Expose declared child interfaces: `approval_authority_reference.rs`, `approval_decision.rs`, `approval_evidence.rs`, `approval_policy_reference.rs`, `approval_revocation.rs`, `approval_scope.rs`, `approval_threshold_reference.rs`, `budget_activation.rs`, `budget_approval_request.rs`, `budget_closure.rs`, `budget_negotiation.rs`, `budget_preparation.rs`, `budget_publication.rs`, `budget_reopening.rs`, `budget_review.rs`, `budget_revision.rs`, `budget_submission.rs`, `budget_workflow_reference.rs`, `segregation_of_duties_reference.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `approval_authority_reference.rs`, `approval_decision.rs`, `approval_evidence.rs`, `approval_policy_reference.rs`, `approval_revocation.rs`, `approval_scope.rs`, `approval_threshold_reference.rs`, `budget_activation.rs`, `budget_approval_request.rs`, `budget_closure.rs`, `budget_negotiation.rs`, `budget_preparation.rs`, `budget_publication.rs`, `budget_reopening.rs`, `budget_review.rs`, `budget_revision.rs`, `budget_submission.rs`, `budget_workflow_reference.rs`, `segregation_of_duties_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scope, policy and source results
   ↓
Src Workflow interface composition
   ↓
qualified control review and owner ports
~~~

# Scalability

No semantic limit is imposed on eligible workflow module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `OwnerEvidenceMissing`, `ReceiptMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `DecisionRef`, `PolicyEdition`, `Scope`, `SourceRef`, `CommandRevision`, `ReceiptKind`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve budget edition R1, then change an amount under R2. R1 cannot admit R2, and the existing Accounting statement is unchanged. For this module, compare closure over `approval_authority_reference.rs`, `approval_decision.rs`, `approval_evidence.rs`, `approval_policy_reference.rs`, `approval_revocation.rs`, `approval_scope.rs`, `approval_threshold_reference.rs`, `budget_activation.rs`, `budget_approval_request.rs`, `budget_closure.rs`, `budget_negotiation.rs`, `budget_preparation.rs`, `budget_publication.rs`, `budget_reopening.rs`, `budget_review.rs`, `budget_revision.rs`, `budget_submission.rs`, `budget_workflow_reference.rs`, `segregation_of_duties_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
