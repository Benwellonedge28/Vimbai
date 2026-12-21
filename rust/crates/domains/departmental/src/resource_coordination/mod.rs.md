<!-- Src Resource Coordination module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named resource coordination module interfaces, including `reconciliation.rs`, `resource_availability_reference.rs`, `resource_conflict.rs`, `resource_priority.rs`, `resource_receipt.rs`, `resource_release.rs`, `resource_request.rs`, `resource_requirement.rs`, `resource_sharing.rs`, `resource_transfer_request.rs`. The pinned owner design declares `src/resource_coordination/mod.rs` at line 1313.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose and expose the designated family contracts without reinterpreting owner outcomes. Immediate siblings in scope: `reconciliation`, `resource_availability_reference`, `resource_conflict`, `resource_priority`, `resource_receipt`, `resource_release`, `resource_request`, `resource_requirement`, `resource_sharing`, `resource_transfer_request`. Require callers to use the individual contract for state transitions; module initialization produces no domain effect. Scope every state or reference to the authoritative organization and, where applicable, Book and tenant. Disallow mutations unless the exact expected revision, applicable authority and prerequisite evidence match. Expose each previously verified child interface only in its declared role: `reconciliation.rs`, `resource_availability_reference.rs`, `resource_conflict.rs`, `resource_priority.rs`, `resource_receipt.rs`, `resource_release.rs`, `resource_request.rs`, `resource_requirement.rs`, `resource_sharing.rs`, `resource_transfer_request.rs`. Importing the group dispatches no work.

# Integration

~~~text
Requesting department and resource owner
   ↓
Src Resource Coordination module boundary
   ↓
Assignment coordinator
~~~

# Scalability

No semantic limit is imposed on valid resource coordination records. Read by scoped index and pinned snapshot; apply execution budgets and return explicit continuation or unavailable coverage rather than partial silent success.

# Determinism

Pin the declared input editions, effective instant and cutoff. Order by resource identity, effective interval start, owner receipt ID. Compare canonical values, not display labels or wall-clock arrival. Keep effective history when later corrections arrive.

# Resource safety

Use safe Rust. Scope buffers to bounded pages and avoid write locks across owner calls. Use checked exact arithmetic where quantities apply, and release uncommitted resources on cancellation; reconcile dispatched effects before retrying.

# Errors

Separate InvalidInput, ScopeDenied, StaleRevision, Conflict, EvidenceMissing and OutcomeUnknown. Report definitive rejection separately from unresolved downstream state; never coerce ambiguity to completion or zero. Rejected transitions leave prior committed state unchanged.

# Serialization

Versioned boundary fields: `request_id`, `resource_ref`, `window`, `quantity`, `owner_receipt`. Keep stable scoped identifiers, explicit units and exact values without binary float conversion. For external dates retain governing zone/calendar where applicable. Unrecognized required evidence or enum revisions must not activate state.

# Testing

**Proposed; NotRun.** Resource conservation and destination receipts (NotRun). A department requests ten stock units. Inventory confirms seven dispatched and six accepted by destination; visible states are seven dispatched, six accepted, one unresolved in transit, three not dispatched. A simultaneous attempt to exclusively reassign the in-transit resources must not commit. Asset and Facilities assignments never create ledger, disposal or maintenance clearance. On timeout, reconcile using the original request before retry. In a synthetic composition fixture, import each previously qualified child (`reconciliation.rs`, `resource_availability_reference.rs`, `resource_conflict.rs`, `resource_priority.rs`, `resource_receipt.rs`, `resource_release.rs`, `resource_request.rs`, `resource_requirement.rs`, `resource_sharing.rs`, `resource_transfer_request.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
