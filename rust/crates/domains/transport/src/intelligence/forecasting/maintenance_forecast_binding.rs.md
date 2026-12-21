<!-- Transport maintenance forecast binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns maintenance forecast binding for Transport `intelligence/forecasting`. Planned Rust target: `src/intelligence/forecasting/maintenance_forecast_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Refer approved prediction and due review without deciding serviceability or work.

# Integration

~~~text
approved aggregate data and advisory result sources
   ↓
Transport maintenance forecast binding contract
   ↓
human or governed planner review
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scenario, observation cutoff and result edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scenario ID, edition, recommendations and qualification state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Advisory result and capability.** Inject absent provider and newer unknown mandatory schema. Report Unsupported/Unavailable separately; a lower-cost but unqualified recommendation never changes routing, availability or assignment. Verify the maintenance forecast binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
