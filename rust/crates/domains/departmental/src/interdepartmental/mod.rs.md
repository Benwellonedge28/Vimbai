<!-- Src Interdepartmental composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src interdepartmental module surface and declared child composition, including `internal_request.rs`, `internal_service_reference.rs`, `operation_acceptance.rs`, `operation_completion.rs`, `operation_dispute.rs`, `operation_identity.rs`, `operation_revision.rs`, `operation_scope.rs`, `originating_department.rs`, `receiving_department.rs`, `reconciliation.rs`, `resource_transfer_reference.rs`. The pinned owner design declares `src/interdepartmental/mod.rs` at line 1555.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `authority_receipts`, `internal_request`, `internal_service_reference`, `operation_acceptance`, `operation_completion`, `operation_dispute`, `operation_identity`, `operation_revision`, `operation_scope`, `originating_department`, `receiving_department`, `reconciliation`, `resource_transfer_reference`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Keep the previously verified interfaces `internal_request.rs`, `internal_service_reference.rs`, `operation_acceptance.rs`, `operation_completion.rs`, `operation_dispute.rs`, `operation_identity.rs`, `operation_revision.rs`, `operation_scope.rs`, `originating_department.rs`, `receiving_department.rs`, `reconciliation.rs`, `resource_transfer_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Origin and destination departments
   ↓
Src Interdepartmental composition boundary
   ↓
Interdepartmental operation register
~~~

# Scalability

No semantic limit is imposed on valid interdepartmental records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by Book, currency, applicable period, financial source identity. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `operation_id`, `sender_ref`, `recipient_ref`, `scope`, `source_receipts`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Charging, costing and finance (NotRun). At approved USD2.50 per accepted unit for C, the supported draft amount is USD15.00; no receipt means not posted. Legacy approved bill with a proposed entry remains a legacy response, not Ledger confirmation. For a USD90.00 pool, certified headcounts 2:1 yield Costing USD60.00/USD30.00; an equal-share USD45/USD45 legacy response stays compatible but does not qualify as headcount allocation. A per-line Costing record without final pool outcome remains incomplete. Exercise the composition with the verified neighboring interfaces `internal_request.rs`, `internal_service_reference.rs`, `operation_acceptance.rs`, `operation_completion.rs`, `operation_dispute.rs`, `operation_identity.rs`, `operation_revision.rs`, `operation_scope.rs`, `originating_department.rs`, `receiving_department.rs`, `reconciliation.rs`, `resource_transfer_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
