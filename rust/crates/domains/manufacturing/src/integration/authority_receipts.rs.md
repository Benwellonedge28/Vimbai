<!-- Manufacturing authority receipts contract; planned design only, no implementation claimed. -->

# Ownership

This file owns authority receipts for Manufacturing `integration`. Planned Rust target: `src/integration/authority_receipts.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Bind original scoped request, owner, exact revision and receipt kind; intake never proves actual or posting.

# Integration

~~~text
approved Manufacturing facts and independent authorities
   ↓
Manufacturing authority receipts contract
   ↓
scoped domain ports
~~~

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by original operation and authoritative revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope, operation, accepted revision and typed outcome. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Durable owner handoff.** Drop reply after one qualified Inventory or Costing effect, reconcile original operation with owner receipt. Rejected mis-scoped version must not publish or retry effects. Equal quantitative totals with different job/line identifiers remain unresolved. Verify the authority receipts result tracks its own scoped evidence; an unavailable owner result stays unresolved.
