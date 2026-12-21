<!-- Purchases authority receipts contract; planned design only, no implementation claimed. -->

# Ownership

This file owns authority receipts for Purchases `integration`. Planned Rust target: `src/integration/authority_receipts.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Differentiate accepted intake, mutation, qualification, recognized and posted receipt evidence, scoped to original request

# Integration

~~~text
qualified Purchases facts and independently owned authorities
   ↓
Purchases authority receipts contract
   ↓
approved domain handoff and recovery
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by original operation and authority revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for operation, authorized scope/revision, owner receipt type and outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Unknown cross-crate outcome and correction. Lose a qualified invoice or stock outcome after durable owner commit. Lookup original operation and confirm if appropriate; no duplicate invoice/stock/ledger. Wrong scope or schema stays blocked. A correction must link original effect and qualified owner revision. Exercise the archived authority receipts invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
