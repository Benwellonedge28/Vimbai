<!-- Src Controls interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_eligibility_control.rs`, `control_definition.rs`, `delegation_control.rs`, `department_identity_control.rs`, `duplicate_operation_control.rs`, `expenditure_authority_control.rs`, `hierarchy_integrity_control.rs`, `internal_charge_control.rs`, `management_authority_control.rs`, `membership_control.rs`, `resource_assignment_control.rs`, `restructuring_control.rs`, `segregation_of_duties.rs`, `verification.rs`. The pinned owner design declares `src/controls/mod.rs` at line 2461.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation_eligibility_control`, `control_definition`, `delegation_control`, `department_identity_control`, `duplicate_operation_control`, `expenditure_authority_control`, `hierarchy_integrity_control`, `internal_charge_control`, `management_authority_control`, `membership_control`, `resource_assignment_control`, `restructuring_control`, `segregation_of_duties`, `verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation_eligibility_control.rs`, `control_definition.rs`, `delegation_control.rs`, `department_identity_control.rs`, `duplicate_operation_control.rs`, `expenditure_authority_control.rs`, `hierarchy_integrity_control.rs`, `internal_charge_control.rs`, `management_authority_control.rs`, `membership_control.rs`, `resource_assignment_control.rs`, `restructuring_control.rs`, `segregation_of_duties.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Versioned policy and authoritative evidence
   ↓
Src Controls interface composition
   ↓
Conditional Departmental effect admission
~~~

# Scalability

No semantic limit is imposed on valid controls records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `claim_id`, `expected_revision`, `policy_revision`, `evidence_refs`, `control_result`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Authority and disclosure (NotRun). An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero. For this module, compare closure over `allocation_eligibility_control.rs`, `control_definition.rs`, `delegation_control.rs`, `department_identity_control.rs`, `duplicate_operation_control.rs`, `expenditure_authority_control.rs`, `hierarchy_integrity_control.rs`, `internal_charge_control.rs`, `management_authority_control.rs`, `membership_control.rs`, `resource_assignment_control.rs`, `restructuring_control.rs`, `segregation_of_duties.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
