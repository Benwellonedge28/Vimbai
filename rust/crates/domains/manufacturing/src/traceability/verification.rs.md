<!-- Manufacturing verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns verification for Manufacturing `traceability`. Planned Rust target: `src/traceability/verification.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Check lineages and quantities against approved owners, rejecting ambiguity or cycles without inventing input.

# Integration

~~~text
approved ordinary input and output lineage records
   ↓
Manufacturing verification contract
   ↓
authorized tracing and review
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lineage edge/occurrence and qualified revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for lot/serial, source IDs, quantity basis and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **BOM and lineage.** A normal civilian product planning BOM V1 refers to authorized component A; V2 substitutes qualified B. Existing work pinned to V1 retains A and scanned lot evidence, no inferred B. Any missing/cyclic component or Book mismatch blocks the new plan mapping. Verify the verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
