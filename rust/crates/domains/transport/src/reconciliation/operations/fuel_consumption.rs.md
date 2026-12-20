<!-- Transport fuel consumption contract; planned design only, no implementation claimed. -->

# Ownership

This file owns fuel consumption for Transport `reconciliation/operations`. Planned Rust target: `src/reconciliation/operations/fuel_consumption.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Compare actual metered use, issue and purchase with compatible exact units; preserve unknowns

# Integration

~~~text
qualified financial and operational evidence sources
   ↓
Transport fuel consumption contract
   ↓
scoped review and successor receipts
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by scope, period and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for line identity, original source IDs, exact units and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Funds and operations remain independent. A USD 20 expected fare has USD 12 independently evidenced cash collection, USD 8 remittance evidence, and no posting. Preserve unpaid/unknown basis by responsible authority, report USD 4 collection-remittance gap at that cutoff, and do not report USD 20 or USD 8 posted. Check the fuel consumption boundary against the named owner proof.
