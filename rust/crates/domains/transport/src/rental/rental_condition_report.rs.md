<!-- Transport rental condition report contract; planned design only, no implementation claimed. -->

# Ownership

This file owns rental condition report for Transport `rental`. Planned Rust target: `src/rental/rental_condition_report.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Preserve independently reviewed pre/post reports and times; changed findings do not overwrite history.

# Integration

~~~text
approved rental agreements, owned resource and receipt evidence
   ↓
Transport rental condition report contract
   ↓
reservation and returns readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by rental ID, effective bounds and accepted disposition revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for rental and asset ID, period, allocation, condition and receipts. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Assignment to closure.** A carrier accepts seven of ten requested units and provides competent proof for five. Keep two accepted but unfulfilled and three not accepted. For rental return or charter completion, retain earlier condition/usage evidence and recognize no payment from the status. Verify the rental condition report result tracks its own scoped evidence; an unavailable owner result stays unresolved.
