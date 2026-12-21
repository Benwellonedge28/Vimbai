<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `allocation_driver_evidence.rs`, `approval_evidence.rs`, `evidence_reference.rs`, `financial_reference_evidence.rs`, `hierarchy_change_evidence.rs`, `integrity_reference.rs`, `management_assignment_evidence.rs`, `membership_evidence.rs`, `provenance.rs`, `registration_evidence.rs`, `resource_assignment_evidence.rs`, `restructuring_evidence.rs`, `service_delivery_evidence.rs`, `verification.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2509.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Expose the declared sibling contracts (`allocation_driver_evidence`, `approval_evidence`, `evidence_reference`, `financial_reference_evidence`, `hierarchy_change_evidence`, `integrity_reference`, `management_assignment_evidence`, `membership_evidence`, `provenance`, `registration_evidence`, `resource_assignment_evidence`, `restructuring_evidence`, `service_delivery_evidence`, `verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Expose each previously verified child interface only in its declared role: `allocation_driver_evidence.rs`, `approval_evidence.rs`, `evidence_reference.rs`, `financial_reference_evidence.rs`, `hierarchy_change_evidence.rs`, `integrity_reference.rs`, `management_assignment_evidence.rs`, `membership_evidence.rs`, `provenance.rs`, `registration_evidence.rs`, `resource_assignment_evidence.rs`, `restructuring_evidence.rs`, `service_delivery_evidence.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
Owning records and verification receipts
   ↓
Src Evidence module boundary
   ↓
Departmental evidence index
~~~

# Scalability

No semantic limit is imposed on valid evidence records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `evidence_ref`, `issuer_ref`, `owner_revision`, `scope`, `qualification`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Authority and disclosure (NotRun). An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero. In a synthetic composition fixture, import each previously qualified child (`allocation_driver_evidence.rs`, `approval_evidence.rs`, `evidence_reference.rs`, `financial_reference_evidence.rs`, `hierarchy_change_evidence.rs`, `integrity_reference.rs`, `management_assignment_evidence.rs`, `membership_evidence.rs`, `provenance.rs`, `registration_evidence.rs`, `resource_assignment_evidence.rs`, `restructuring_evidence.rs`, `service_delivery_evidence.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
