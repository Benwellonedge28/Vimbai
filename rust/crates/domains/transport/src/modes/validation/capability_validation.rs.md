<!-- Transport capability validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns capability validation for Transport `modes/validation`. Planned Rust target: `src/modes/validation/capability_validation.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Require every requested capability to be present and effective; distinguish a known unsupported capability from missing evidence.

# Integration

~~~text
approved profile/configuration owner
   ↓
Transport capability validation contract
   ↓
service planner and validator
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by mode ID, effective time and edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for mode ID, configuration edition, capability and constraint status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Unknown capability and unsupported configuration.** Define a civilian service requiring an approved accessibility capability. Give the resource an unknown, then an incompatible, then a qualified supported result. Only the third can feed a candidate; none creates a booking. Reject unknown mandatory schema majors and mixed-unit capacity without a qualified conversion. Verify the capability validation result tracks its own scoped evidence; an unavailable owner result stays unresolved.
