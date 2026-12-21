<!-- Manufacturing material substitution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns material substitution for Manufacturing `approvals`. Planned Rust target: `src/approvals/material_substitution.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, equipment, process or vehicle control, technical procedures, physical handling, custody, stock or financial effects.

# Invariants

Require separate authorization for eligible civilian stock substitute and lineage; no chemical or functional recipe

# Integration

~~~text
competent review and workflow/security owners
   ↓
Manufacturing material substitution contract
   ↓
scope and write guards
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by operation and qualified decision edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for action, approval kind, frozen inputs and expiry. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Scenario anchor—not runtime evidence: Scope and current approval. Plan an ordinary civilian household goods job under explicitly granted Book and site. After approval for V1 change scope to V2 and attempt release using V1; deny without starting work, stock effects or reviving revoked rights. Exercise Personal, Household, Community, Hustle, Sole Trader and Company through same explicit authorities. Check the material substitution boundary against the named owner proof.
