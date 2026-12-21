<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `aggregate_revision.rs`, `conflict_detection.rs`, `department_code_claim.rs`, `department_identity_claim.rs`, `exclusive_resource_claim.rs`, `hierarchy_change_claim.rs`, `management_assignment_claim.rs`, `operation_preconditions.rs`, `optimistic_control.rs`, `restructuring_claim.rs`, `service_operation_claim.rs`, `verification.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 3054.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `aggregate_revision`, `conflict_detection`, `department_code_claim`, `department_identity_claim`, `exclusive_resource_claim`, `hierarchy_change_claim`, `management_assignment_claim`, `operation_preconditions`, `optimistic_control`, `restructuring_claim`, `service_operation_claim`, `verification`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep the previously verified interfaces `aggregate_revision.rs`, `conflict_detection.rs`, `department_code_claim.rs`, `department_identity_claim.rs`, `exclusive_resource_claim.rs`, `hierarchy_change_claim.rs`, `management_assignment_claim.rs`, `operation_preconditions.rs`, `optimistic_control.rs`, `restructuring_claim.rs`, `service_operation_claim.rs`, `verification.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Parallel Departmental operations
   ↓
Src Concurrency composition boundary
   ↓
Authorized persistence coordinator
~~~

# Scalability

No semantic limit is imposed on valid concurrency records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by aggregate revision or owner commit sequence, then operation ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `scope`, `claim_id`, `expected_revision`, `interval`, `outcome_ref`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Durable recovery and migration (NotRun). Inject a lost reply after the Departmental local commit and restart: same operation+intent returns the existing ID, changed intent conflicts and no second mutation occurs. Inject missing downstream receipt after request dispatch: remain OutcomeUnknown until lookup; no statement of rejection or posting. Migrate snapshots with equal counts but one reassigned stable identity; block activation. Revoked permission stops a resumed pageable read without changing the saved snapshot. Exercise the composition with the verified neighboring interfaces `aggregate_revision.rs`, `conflict_detection.rs`, `department_code_claim.rs`, `department_identity_claim.rs`, `exclusive_resource_claim.rs`, `hierarchy_change_claim.rs`, `management_assignment_claim.rs`, `operation_preconditions.rs`, `optimistic_control.rs`, `restructuring_claim.rs`, `service_operation_claim.rs`, `verification.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
