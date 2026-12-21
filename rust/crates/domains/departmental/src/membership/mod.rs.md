# Ownership

This file owns mod for Departmental `membership`. Planned Rust target: `src/membership/mod.rs`. This is a design contract, not an existing callable interface.


Exact planned placement: [pinned master](../../DEPARTMENTAL-DESIGN.md) at source line 871; this is a design contract, not a source implementation or execution assertion.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Link explicitly granted current operational membership without storing Identity/Access Control membership as authority. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Authority assigned for one purpose, action and effective version cannot confer unrelated rights. Every match and write stays within authorized tenant, Book and organizational scope.

Reconciliation rule: Administrative membership history preserves explicitly evidenced source assignments by department, effective interval and revision; a historical directory query does not produce a new membership or owner grant. Explicit child contracts: `fractional_assignment.rs`, `member_reference.rs`, `membership.rs`, `membership_history.rs`, `membership_revision.rs`, `membership_termination.rs`, `membership_transfer.rs`, `primary_membership.rs`, `secondary_membership.rs`, `temporary_membership.rs`, `verification.rs`.

# Integration

```text
qualified owner assignments and grants
   ↓
mod
   ↓
Departmental scope check
```

# Scalability

No semantic limit is imposed on valid Departmental records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, member and qualified version. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for peer scope, time, authorized relationship/grant and revision. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific acceptance (NotRun): A synthetic department D1 retains its original ID across rename, and E1 recorded assignment references D1 at revision M1. Historical directory view retains M1 and D1, with no new assignment or grant after rename.

See [D134-A](../../DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md#d134-a) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
