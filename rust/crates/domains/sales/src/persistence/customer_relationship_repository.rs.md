<!-- Sales customer relationship repository contract; planned design only, no implementation claimed. -->

# Ownership

This file owns customer relationship repository for Sales `persistence`. Planned Rust target: `src/persistence/customer_relationship_repository.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Persist verified relationship version and residency authorization, not raw Identity ownership

# Integration

~~~text
qualified storage capabilities and scoped Sales commands
   ↓
Sales customer relationship repository contract
   ↓
Sales write/read and recovery owners
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by authoritative committed revision and operation ID. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for scope, aggregate ID, expected revision, validated effect and receipt. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Parallel sale and return guards. Run two accepted return requests against one remaining unit and same base revision. One qualifying owner commits; loser gets conflict, no return or credit. Capture exact idempotent winning receipt and reject payload change under same ID. Exercise the archived customer relationship repository invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
