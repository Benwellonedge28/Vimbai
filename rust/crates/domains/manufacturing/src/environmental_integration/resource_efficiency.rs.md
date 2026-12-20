<!-- Manufacturing resource efficiency contract; planned design only, no implementation claimed. -->

# Ownership

This file owns resource efficiency for Manufacturing `environmental_integration`. Planned Rust target: `src/environmental_integration/resource_efficiency.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Carry owner-qualified aggregate comparison with denominator/basis/coverage, no operating recommendations.

# Integration

~~~text
authorized environmental owners and approved aggregate facts
   ↓
Manufacturing resource efficiency contract
   ↓
civilian reporting readers
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by source, applicable period and receipt edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for activity, typed quantity, coverage and qualification. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Zero versus unknown coverage.** Use compatible authorized aggregate totals with one missing observation and one verified zero. Report zero for its observed portion, incomplete coverage for missing, and don't extrapolate or call waste recycled without the separate owner receipt. Verify the resource efficiency result tracks its own scoped evidence; an unavailable owner result stays unresolved.
