<!-- Transport catalogue price binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns catalogue price binding for Transport `fares`. Planned Rust target: `src/fares/catalogue_price_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Read published price edition and exact currency, preserving absent vs zero vs unsupported

# Integration

~~~text
approved price catalogue, qualified usage and eligibility evidence
   ↓
Transport catalogue price binding contract
   ↓
authorized quoting and reconciliation readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by quote ID, component ID and authority revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for quote edition, eligible usage, exact currency/amount, rounding policy and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Fare versus funds. A USD 30 accepted fare with a USD 5 adjustment proposal remains USD 30 until the adjustment is recognized by its owner. An accepted USD 25 charge is not payment or posting. A reconciliation input missing collection evidence is unknown, not USD 0. Check the catalogue price binding boundary against the named owner proof.
