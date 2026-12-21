<!-- Src Policies interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_driver_policy.rs`, `closure_policy.rs`, `delegation_policy.rs`, `department_creation_policy.rs`, `effective_policy.rs`, `hierarchy_policy.rs`, `internal_service_policy.rs`, `management_policy.rs`, `membership_policy.rs`, `offline_policy.rs`, `performance_policy.rs`, `policy_definition.rs`, `policy_registry.rs`, `policy_resolution.rs`, `policy_revision.rs`, `resource_assignment_policy.rs`, `restructuring_policy.rs`, `validation.rs`. The pinned owner design declares `src/policies/mod.rs` at line 536.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation_driver_policy`, `closure_policy`, `delegation_policy`, `department_creation_policy`, `effective_policy`, `hierarchy_policy`, `internal_service_policy`, `management_policy`, `membership_policy`, `offline_policy`, `performance_policy`, `policy_definition`, `policy_registry`, `policy_resolution`, `policy_revision`, `resource_assignment_policy`, `restructuring_policy`, `validation`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation_driver_policy.rs`, `closure_policy.rs`, `delegation_policy.rs`, `department_creation_policy.rs`, `effective_policy.rs`, `hierarchy_policy.rs`, `internal_service_policy.rs`, `management_policy.rs`, `membership_policy.rs`, `offline_policy.rs`, `performance_policy.rs`, `policy_definition.rs`, `policy_registry.rs`, `policy_resolution.rs`, `policy_revision.rs`, `resource_assignment_policy.rs`, `restructuring_policy.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized policy publisher
   ↓
Src Policies interface composition
   ↓
Departmental decision modules
~~~

# Scalability

No semantic limit is imposed on valid policies records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by effective authority edition and operation identity. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Validate scoped authorization before acquiring a mutation claim and at its conditional commit; do not persist credentials.

# Errors

Use typed outcomes for MissingAuthority / AuthorityExpired / StaleIntent / ScopeDenied. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `policy_id`, `edition`, `scope`, `valid_interval`, `decision_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Authority and disclosure (NotRun). An appointment ends at 12:00; a queued action at 12:01 has one correctly scoped old approval and a current authorization for another Book. Deny effect, record reasons internally, and do not reveal the unrelated Book. Unchanged cached department listing remains explicitly stale where view is permitted. Export after a revocation is blocked, not an approved file with redacted values mapped to zero. For this module, compare closure over `allocation_driver_policy.rs`, `closure_policy.rs`, `delegation_policy.rs`, `department_creation_policy.rs`, `effective_policy.rs`, `hierarchy_policy.rs`, `internal_service_policy.rs`, `management_policy.rs`, `membership_policy.rs`, `offline_policy.rs`, `performance_policy.rs`, `policy_definition.rs`, `policy_registry.rs`, `policy_resolution.rs`, `policy_revision.rs`, `resource_assignment_policy.rs`, `restructuring_policy.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
