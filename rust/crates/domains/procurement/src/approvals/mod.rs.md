<!-- Src Approvals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revision.rs`, `approval_scope.rs`, `award_approval.rs`, `cancellation_approval.rs`, `exception_approval.rs`, `invalidation.rs`, `order_approval.rs`, `requisition_approval.rs`, `supplier_approval.rs`, `tender_approval.rs`. The pinned owner design declares `src/approvals/mod.rs` at line 1896.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Expose the mapped child interfaces: `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revision.rs`, `approval_scope.rs`, `award_approval.rs`, `cancellation_approval.rs`, `exception_approval.rs`, `invalidation.rs`, `order_approval.rs`, `requisition_approval.rs`, `supplier_approval.rs`, `tender_approval.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revision.rs`, `approval_scope.rs`, `award_approval.rs`, `cancellation_approval.rs`, `exception_approval.rs`, `invalidation.rs`, `order_approval.rs`, `requisition_approval.rs`, `supplier_approval.rs`, `tender_approval.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Src Approvals interface composition
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible approvals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. For this module, compare closure over `amendment_approval.rs`, `approval_evidence.rs`, `approval_reference.rs`, `approval_request.rs`, `approval_requirement.rs`, `approval_revision.rs`, `approval_scope.rs`, `award_approval.rs`, `cancellation_approval.rs`, `exception_approval.rs`, `invalidation.rs`, `order_approval.rs`, `requisition_approval.rs`, `supplier_approval.rs`, `tender_approval.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
