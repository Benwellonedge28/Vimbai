# Ownership

This file owns instructions for Manufacturing `work_orders`. Planned Rust target: `src/work_orders/instructions.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1057; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Store approved external civilian work instruction ID/revision and access status only; do not generate operational instructions. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Retain approved external instruction document ID and edition only for ordinary office supplies; do not generate instructions.

# Integration

```text
approved civilian work order owner and qualified operational observations
   ↓
instructions
   ↓
work status and accepted output readers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by work order and immutable source revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for job/task scope, qualified schedule, receipts and statuses. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Work order for ten stationery packs references revision 1; completion evidence for eight pinned to revision 1 cannot use later revision 2.

See [M132-C](../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-c) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
