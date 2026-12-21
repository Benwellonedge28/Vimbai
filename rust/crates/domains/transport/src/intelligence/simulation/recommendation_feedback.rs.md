# Ownership

This file owns recommendation feedback for Transport `intelligence/simulation`. Planned Rust target: `src/intelligence/simulation/recommendation_feedback.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../../TRANSPORT-DESIGN.md) line 2306 for `rust/crates/domains/transport/src/intelligence/simulation/recommendation_feedback.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Attach reviewed outcome to model/result version without training or automatic operational promotion. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: A recorded office delivery planning review outcome references its exact administrative model revision; no automatic promotion to operational instructions.

# Integration

```text
approved aggregate data and advisory result sources
   ↓
recommendation feedback
   ↓
human or governed planner review
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scenario, observation cutoff and result edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scenario ID, edition, recommendations and qualification state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Feedback F is reviewed for model M1, then M2 appears; expect F retained on M1 only and M2 review pending.

Case trace: [t126-h](../../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h).

See [T126-H](../../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
