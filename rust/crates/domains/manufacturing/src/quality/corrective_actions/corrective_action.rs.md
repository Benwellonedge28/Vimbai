<!-- Manufacturing corrective action contract; planned design only, no implementation claimed. -->

# Ownership

This file owns corrective action for Manufacturing `quality/corrective_actions`. Planned Rust target: `src/quality/corrective_actions/corrective_action.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Track approved external action ID and independent outcome; no physical corrective guidance.

# Integration

~~~text
competent external civilian authorities and report references
   ↓
Manufacturing corrective action contract
   ↓
quality and Inventory reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lot and authorized qualification revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for lot, opaque report, qualified disposition, validity and approved portion. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Completion independent of lot release.** Record reviewed completion of ten ordinary units and independently qualified release of eight. Inventory accepts six; display ten complete, eight released, six in stock and applicable two still held. Missing quality data or external test report must not become released. Verify the corrective action result tracks its own scoped evidence; an unavailable owner result stays unresolved.
