<!-- Src Management interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `acting_assignment.rs`, `appointment_evidence.rs`, `assignment_termination.rs`, `assignment_validity.rs`, `deputy_assignment.rs`, `management_history.rs`, `management_position.rs`, `management_scope.rs`, `manager_assignment.rs`, `manager_reference.rs`, `temporary_assignment.rs`, `verification.rs`. The pinned owner design declares `src/management/mod.rs` at line 826.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`acting_assignment`, `appointment_evidence`, `assignment_termination`, `assignment_validity`, `deputy_assignment`, `management_history`, `management_position`, `management_scope`, `manager_assignment`, `manager_reference`, `temporary_assignment`, `verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `acting_assignment.rs`, `appointment_evidence.rs`, `assignment_termination.rs`, `assignment_validity.rs`, `deputy_assignment.rs`, `management_history.rs`, `management_position.rs`, `management_scope.rs`, `manager_assignment.rs`, `manager_reference.rs`, `temporary_assignment.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Organization mandate and appointment approval
   ↓
Src Management interface composition
   ↓
Departmental appointment register
~~~

# Scalability

No semantic limit is imposed on valid management records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `position_ref`, `person_ref`, `interval`, `mandate_revision`, `appointment_receipt`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Authority and disclosure (NotRun). An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero. For this module, compare closure over `acting_assignment.rs`, `appointment_evidence.rs`, `assignment_termination.rs`, `assignment_validity.rs`, `deputy_assignment.rs`, `management_history.rs`, `management_position.rs`, `management_scope.rs`, `manager_assignment.rs`, `manager_reference.rs`, `temporary_assignment.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
