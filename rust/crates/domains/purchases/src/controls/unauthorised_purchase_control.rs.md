<!-- Purchases unauthorised purchase control contract; planned design only, no implementation claimed. -->

# Ownership

This file owns unauthorised purchase control for Purchases `controls`. Planned Rust target: `src/controls/unauthorised_purchase_control.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Flag missing authority and block qualified mutation while allowing policy-approved drafts. This contract represents scoped observation/intake or evidence of an independently qualified decision only; it executes no external action, contract change, state of funds, or physical effect

# Integration

~~~text
approved scopes and independent qualification outcomes
   ↓
Purchases unauthorised purchase control contract
   ↓
purchase transition validators
~~~

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage

# Determinism

Pin input revisions and effective instants; order by scope and qualified input version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known

# Serialization

Use versioned serialization for policy edition, authority, evaluated revision and decision kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Approval tied to exact revision. Approve PO for 12 units at USD 2.50. Change supplier or price on revision V2 and replay V1 approval. Refuse the stale approval and do not reserve, receive, match or post. New scoped approval qualifies only after proper owner checks. Exercise the archived unauthorised purchase control invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
