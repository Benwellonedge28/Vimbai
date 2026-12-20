<!-- Src Stewardship interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `correction_request.rs`, `dataset_assignment.rs`, `dispute.rs`, `quality_issue.rs`, `remediation.rs`, `resolution_evidence.rs`, `review_status.rs`, `steward_reference.rs`. The pinned owner design declares `src/stewardship/mod.rs` at line 1274.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Validation, approval, activation and permission to redistribute are separate. Overrides have scope, reason and expiry without modifying upstream or historical originals. Expose the mapped local interfaces: `correction_request.rs`, `dataset_assignment.rs`, `dispute.rs`, `quality_issue.rs`, `remediation.rs`, `resolution_evidence.rs`, `review_status.rs`, `steward_reference.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `correction_request.rs`, `dataset_assignment.rs`, `dispute.rs`, `quality_issue.rs`, `remediation.rs`, `resolution_evidence.rs`, `review_status.rs`, `steward_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved dataset change and current versioned governance decisions
   ↓
Src Stewardship interface composition
   ↓
publication and qualified reader admission
~~~

# Scalability

No semantic limit is imposed on eligible stewardship module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActivationUnapproved`, `LicenceScopeDenied`, `OverrideExpired`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_edition`, `approval_ref`, `licence_scope`, `override_revision`, `decision_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A verified package allows local use but not export. Do not publish its contents, even when an operator can see registry metadata. For this module, compare closure over `correction_request.rs`, `dataset_assignment.rs`, `dispute.rs`, `quality_issue.rs`, `remediation.rs`, `resolution_evidence.rs`, `review_status.rs`, `steward_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
