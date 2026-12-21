# Ownership

This file owns mod for Purchases `mixed_settlement`. Planned Rust target: `src/mixed_settlement/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 757; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose distinct qualified tenders and non-monetary legs, exact currency or typed unit, allocation and posting references without combining unlike denominations or moving funds. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Keep externally supplied monetary and nonmonetary receipt categories and their denominations independently identified; no aggregate implies independent posting or application. Exact direct child interfaces: settlement_components.rs, immediate_component.rs, deferred_component.rs, advance_component.rs, non_monetary_component.rs, settlement_evidence.rs, reconciliation.rs.

# Integration

```text
independent external settlement and consideration evidence
   ↓
mod
   ↓
purchase allocations and reconciliation
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by leg and qualified owner receipt. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for leg ID, denomination, exact typed amount and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): A stationery invoice has a descriptive receipt for USD 20 and a separately recorded return of two packs; preserve their distinct units and no settlement effect is inferred.

See [P131-B](../../PURCHASES-OWNER-HANDOFFS-ACCEPTANCE-131.md#p131-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
