<!-- Purchases obligation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns obligation reference for Purchases `contract_based_purchases`. Planned Rust target: `src/contract_based_purchases/obligation_reference.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Attach qualified eligible scope and owned status; no copying legal lifecycle

# Integration

~~~text
approved contract/releases and qualified receipt evidence
   ↓
Purchases obligation reference contract
   ↓
purchase intent and remaining commitment readers
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by contract edition and qualified release operation. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for contract/call-off, original scope, terms, exact units and approval state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Agreement headroom and lost reply. Procurement approved release for four units and only two remain after previous qualified acquisition. Two simultaneous attempts contend for final two. Only one consumes the qualified remainder; resolve lost reply by original operation, never reuse headroom until outcome known. Check the archived obligation reference invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
