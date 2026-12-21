<!-- Transport driver operational profile contract; planned design only, no implementation claimed. -->

# Ownership

This file owns driver operational profile for Transport `personnel/drivers`. Planned Rust target: `src/personnel/drivers/driver_operational_profile.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Carry role and qualification labels using minimum disclosure; no derived health or behavioral claims.

# Integration

~~~text
authorized operator and qualification owners
   ↓
Transport driver operational profile contract
   ↓
dispatcher and restricted duty readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by worker handle, duty start and accepted revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque worker handle, role, effective time and qualification edition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Duty conflict and qualification expiry.** Person A is assigned [08:00,10:00) with qualification expiring 10:00; reject a concurrent [09:00,11:00) claim and [10:00,11:00) without an independent renewal. An unrecorded break cannot improve compliance status; approved time corrections never rewrite payroll. Verify the driver operational profile result tracks its own scoped evidence; an unavailable owner result stays unresolved.
