<!-- Sales approval requirement contract; planned design only, no implementation claimed. -->

# Ownership

This file owns approval requirement for Sales `approvals`. Planned Rust target: `src/approvals/approval_requirement.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Read competent policy requirement and immutable rationale; unknown mandatory condition blocks

# Integration

~~~text
authorized request and workflow/security owners
   ↓
Sales approval requirement contract
   ↓
sales transition guards
~~~

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by operation ID and decision revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for action, expected revision, policy edition, authority and result. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Stale approval. Approve an order at quantity four with frozen revision. Change quantity to five then attempt application with original approval; reject without updates. Fresh scoped approval allows single application using expected revision. Check the archived approval requirement invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
