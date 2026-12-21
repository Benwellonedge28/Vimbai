<!-- Src Verification interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_driver_verification.rs`, `department_identity_verification.rs`, `financial_reference_verification.rs`, `hierarchy_verification.rs`, `independent_verification.rs`, `internal_service_verification.rs`, `invariant_verification.rs`, `management_verification.rs`, `membership_verification.rs`, `recovery_verification.rs`, `relationship_verification.rs`, `resource_assignment_verification.rs`, `responsibility_centre_verification.rs`, `restructuring_verification.rs`. The pinned owner design declares `src/verification/mod.rs` at line 3428.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation_driver_verification`, `department_identity_verification`, `financial_reference_verification`, `hierarchy_verification`, `independent_verification`, `internal_service_verification`, `invariant_verification`, `management_verification`, `membership_verification`, `recovery_verification`, `relationship_verification`, `resource_assignment_verification`, `responsibility_centre_verification`, `restructuring_verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation_driver_verification.rs`, `department_identity_verification.rs`, `financial_reference_verification.rs`, `hierarchy_verification.rs`, `independent_verification.rs`, `internal_service_verification.rs`, `invariant_verification.rs`, `management_verification.rs`, `membership_verification.rs`, `recovery_verification.rs`, `relationship_verification.rs`, `resource_assignment_verification.rs`, `responsibility_centre_verification.rs`, `restructuring_verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved fixtures and authoritative evidence
   ↓
Src Verification interface composition
   ↓
Independent Departmental acceptance
~~~

# Scalability

No semantic limit is imposed on valid verification records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by source namespace, scoped stable key and effective interval. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Stage separate output and never delete the old edition during comparison. Keep manifest and durable checkpoints for rollback.

# Errors

Use typed outcomes for AmbiguousMapping / MissingReference / SemanticMismatch / ActivationBlocked. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `fixture_id`, `pin`, `scope`, `expected_outcome`, `observed_outcome`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Compatibility and cutover (NotRun). Two same-named departments have distinct stable IDs in the same Book. Import the same row count and USD total but map a historical allocation receipt to the wrong department. Block target activation; preserve source and re-run against a revised explicit mapping. Confirm old headcount control still returns equal shares where legacy does, and don't present it as measured allocation. For this module, compare closure over `allocation_driver_verification.rs`, `department_identity_verification.rs`, `financial_reference_verification.rs`, `hierarchy_verification.rs`, `independent_verification.rs`, `internal_service_verification.rs`, `invariant_verification.rs`, `management_verification.rs`, `membership_verification.rs`, `recovery_verification.rs`, `relationship_verification.rs`, `resource_assignment_verification.rs`, `responsibility_centre_verification.rs`, `restructuring_verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
