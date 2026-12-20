<!-- Src Controls interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `approval_integrity.rs`, `budget_control_reference.rs`, `conflict_of_interest.rs`, `control_evidence.rs`, `control_policy.rs`, `control_result.rs`, `duplicate_invoice.rs`, `duplicate_purchase.rs`, `emergency_control.rs`, `exception_control.rs`, `matching_control.rs`, `order_revision_control.rs`, `receipt_integrity.rs`, `related_party_check.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_eligibility.rs`. The pinned owner design declares `src/controls/mod.rs` at line 1918.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Expose the mapped child interfaces: `approval_integrity.rs`, `budget_control_reference.rs`, `conflict_of_interest.rs`, `control_evidence.rs`, `control_policy.rs`, `control_result.rs`, `duplicate_invoice.rs`, `duplicate_purchase.rs`, `emergency_control.rs`, `exception_control.rs`, `matching_control.rs`, `order_revision_control.rs`, `receipt_integrity.rs`, `related_party_check.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_eligibility.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `approval_integrity.rs`, `budget_control_reference.rs`, `conflict_of_interest.rs`, `control_evidence.rs`, `control_policy.rs`, `control_result.rs`, `duplicate_invoice.rs`, `duplicate_purchase.rs`, `emergency_control.rs`, `exception_control.rs`, `matching_control.rs`, `order_revision_control.rs`, `receipt_integrity.rs`, `related_party_check.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_eligibility.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Src Controls interface composition
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible controls module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. For this module, compare closure over `approval_integrity.rs`, `budget_control_reference.rs`, `conflict_of_interest.rs`, `control_evidence.rs`, `control_policy.rs`, `control_result.rs`, `duplicate_invoice.rs`, `duplicate_purchase.rs`, `emergency_control.rs`, `exception_control.rs`, `matching_control.rs`, `order_revision_control.rs`, `receipt_integrity.rs`, `related_party_check.rs`, `segregation_of_duties.rs`, `split_purchase_detection.rs`, `supplier_eligibility.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
