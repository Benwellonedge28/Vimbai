# Ownership

This file owns licence reference for Purchases `intangible_resources`. Planned Rust target: `src/intangible_resources/licence_reference.rs`. This is a design contract, not an existing callable interface.


Exact planned placement: [pinned master](../../PURCHASES-DESIGN.md) at source line 935; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Use approved legal entitlement reference without embedding credential/material. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: A licence purchase reference carries product edition and opaque entitlement record identifier independently of observed price; it must never embed licence secrets.

# Integration

```text
approved right/licence owners and Accounting
   ↓
licence reference
   ↓
acquisition evidence and recognition review
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by right and accepted decision version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for rights scope/date, access state and receipt references. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific acceptance (NotRun): Read administrative purchase P for office software with entitlement E version 2 and no receipt from entitlement owner; output E:2 unqualified and no entitlement token or activated status.

See [P131-C](../../PURCHASES-OWNER-HANDOFFS-ACCEPTANCE-131.md#p131-c) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
