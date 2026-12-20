<!-- Src Approvals interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_requirement_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `budget_request_approval.rs`, `closure_approval.rs`, `delegation_approval.rs`, `department_creation_approval.rs`, `hierarchy_change_approval.rs`, `internal_charge_approval.rs`, `internal_service_approval.rs`, `manager_assignment_approval.rs`, `resource_transfer_approval.rs`, `restructuring_approval.rs`, `validation.rs`. The pinned owner design declares `src/approvals/mod.rs` at line 2482.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation_requirement_approval`, `approval_evidence`, `approval_requirement`, `budget_request_approval`, `closure_approval`, `delegation_approval`, `department_creation_approval`, `hierarchy_change_approval`, `internal_charge_approval`, `internal_service_approval`, `manager_assignment_approval`, `resource_transfer_approval`, `restructuring_approval`, `validation`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation_requirement_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `budget_request_approval.rs`, `closure_approval.rs`, `delegation_approval.rs`, `department_creation_approval.rs`, `hierarchy_change_approval.rs`, `internal_charge_approval.rs`, `internal_service_approval.rs`, `manager_assignment_approval.rs`, `resource_transfer_approval.rs`, `restructuring_approval.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Independent approval authority and draft intent
   ↓
Src Approvals interface composition
   ↓
Departmental transition owners
~~~

# Scalability

No semantic limit is imposed on valid approvals records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `operation_id`, `intent_revision`, `decision_ref`, `scope`, `decision_state`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Authority and disclosure (NotRun). An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero. For this module, compare closure over `allocation_requirement_approval.rs`, `approval_evidence.rs`, `approval_requirement.rs`, `budget_request_approval.rs`, `closure_approval.rs`, `delegation_approval.rs`, `department_creation_approval.rs`, `hierarchy_change_approval.rs`, `internal_charge_approval.rs`, `internal_service_approval.rs`, `manager_assignment_approval.rs`, `resource_transfer_approval.rs`, `restructuring_approval.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
