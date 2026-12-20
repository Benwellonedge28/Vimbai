<!-- Src Offline interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority_expiry.rs`, `cached_department_registry.rs`, `cached_hierarchy.rs`, `cached_management_assignments.rs`, `cached_responsibility_dimensions.rs`, `capabilities.rs`, `delegated_authority.rs`, `local_authority.rs`, `offline_driver_observation.rs`, `offline_resource_assignment.rs`, `offline_restrictions.rs`, `offline_service_evidence.rs`, `offline_service_request.rs`, `pending_operations.rs`, `verification.rs`. The pinned owner design declares `src/offline/mod.rs` at line 2992.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`authority_expiry`, `cached_department_registry`, `cached_hierarchy`, `cached_management_assignments`, `cached_responsibility_dimensions`, `capabilities`, `delegated_authority`, `local_authority`, `offline_driver_observation`, `offline_resource_assignment`, `offline_restrictions`, `offline_service_evidence`, `offline_service_request`, `pending_operations`, `verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `authority_expiry.rs`, `cached_department_registry.rs`, `cached_hierarchy.rs`, `cached_management_assignments.rs`, `cached_responsibility_dimensions.rs`, `capabilities.rs`, `delegated_authority.rs`, `local_authority.rs`, `offline_driver_observation.rs`, `offline_resource_assignment.rs`, `offline_restrictions.rs`, `offline_service_evidence.rs`, `offline_service_request.rs`, `pending_operations.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Departmental client and cached owner evidence
   ↓
Src Offline interface composition
   ↓
Offline Sync reconciliation
~~~

# Scalability

No semantic limit is imposed on valid offline records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites followed by stable owner operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist outbox and eligible local transition together; release locks before remote queries and use bounded resumable queues.

# Errors

Use typed outcomes for DependencyMissing / RevisionConflict / AuthorityRevoked / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `operation_id`, `snapshot_revision`, `permission_ref`, `observed_at`, `pending_state`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lost replies and offline replay (NotRun). Device D records operation U on revision 7 while offline; owner advances to revision 8 and rejects applying old authority. Preserve provisional draft. A separate authorized operation writes once but loses its reply: resolving original U2 returns one committed effect, while a changed intent with same ID returns conflict. No retry to a downstream owner while outcome is unknown. For this module, compare closure over `authority_expiry.rs`, `cached_department_registry.rs`, `cached_hierarchy.rs`, `cached_management_assignments.rs`, `cached_responsibility_dimensions.rs`, `capabilities.rs`, `delegated_authority.rs`, `local_authority.rs`, `offline_driver_observation.rs`, `offline_resource_assignment.rs`, `offline_restrictions.rs`, `offline_service_evidence.rs`, `offline_service_request.rs`, `pending_operations.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
