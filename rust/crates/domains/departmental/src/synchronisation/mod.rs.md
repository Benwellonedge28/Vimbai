<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `allocation_driver_exchange.rs`, `authority_receipt_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `department_revision_exchange.rs`, `dependency_tracking.rs`, `hierarchy_revision_exchange.rs`, `management_assignment_exchange.rs`, `membership_exchange.rs`, `resource_assignment_exchange.rs`, `responsibility_dimension_exchange.rs`, `service_delivery_exchange.rs`, `service_request_exchange.rs`, `verification.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 3029.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`allocation_driver_exchange`, `authority_receipt_exchange`, `conflict_classification`, `conflict_resolution`, `department_revision_exchange`, `dependency_tracking`, `hierarchy_revision_exchange`, `management_assignment_exchange`, `membership_exchange`, `resource_assignment_exchange`, `responsibility_dimension_exchange`, `service_delivery_exchange`, `service_request_exchange`, `verification`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `allocation_driver_exchange.rs`, `authority_receipt_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `department_revision_exchange.rs`, `dependency_tracking.rs`, `hierarchy_revision_exchange.rs`, `management_assignment_exchange.rs`, `membership_exchange.rs`, `resource_assignment_exchange.rs`, `responsibility_dimension_exchange.rs`, `service_delivery_exchange.rs`, `service_request_exchange.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Departmental event stream and device outbox
   ↓
Src Synchronisation interface composition
   ↓
Current authority and offline replica
~~~

# Scalability

No semantic limit is imposed on valid synchronisation records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites followed by stable owner operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist outbox and eligible local transition together; release locks before remote queries and use bounded resumable queues.

# Errors

Use typed outcomes for DependencyMissing / RevisionConflict / AuthorityRevoked / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `operation_id`, `source_revision`, `checkpoint`, `dependency_refs`, `result_ref`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lost replies and offline replay (NotRun). Device D records operation U on revision 7 while offline; owner advances to revision 8 and rejects applying old authority. Preserve provisional draft. A separate authorized operation writes once but loses its reply: resolving original U2 returns one committed effect, while a changed intent with same ID returns conflict. No retry to a downstream owner while outcome is unknown. For this module, compare closure over `allocation_driver_exchange.rs`, `authority_receipt_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `department_revision_exchange.rs`, `dependency_tracking.rs`, `hierarchy_revision_exchange.rs`, `management_assignment_exchange.rs`, `membership_exchange.rs`, `resource_assignment_exchange.rs`, `responsibility_dimension_exchange.rs`, `service_delivery_exchange.rs`, `service_request_exchange.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
