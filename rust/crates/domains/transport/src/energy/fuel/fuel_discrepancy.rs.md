# Ownership

This file owns fuel discrepancy for Transport `energy/fuel`. Planned Rust target: `src/energy/fuel/fuel_discrepancy.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../../TRANSPORT-DESIGN.md) line 1591 for `rust/crates/domains/transport/src/energy/fuel/fuel_discrepancy.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Treat difference between issued and measured as discrepancy, not theft or adjustment authorization. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: An ordinary civilian delivery administrative discrepancy record preserves source evidence identity separately from allegation, adjustment or reimbursement.

# Integration

```text
qualified meter, purchase and stock issue evidence
   ↓
fuel discrepancy
   ↓
fleet cost/resource readers
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by session, observed sequence and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for vehicle/session, measurement basis, unit, source revision and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Supplier statement and driver expense voucher disagree; expect discrepancy metadata awaiting review and neither theft classification nor reimbursement approval.

Case trace: [t125-f](../../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-f).

See [T125-F](../../../TRANSPORT-FLEET-AND-READINESS-ACCEPTANCE-125.md#t125-f) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
