# Ownership

This file owns dispatch recommendation for Transport `intelligence/optimisation`. Planned Rust target: `src/intelligence/optimisation/dispatch_recommendation.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:2297](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2297).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Track advisory dispatch only; exact current owner checks needed at application. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An externally supplied ordinary parcel office planning recommendation-document reference records exact report edition and review state; no dispatch recommendation is derived or operationally applied.

# Integration

```text
approved aggregate data and advisory result sources
   ↓
dispatch recommendation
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

See [T126-H](../../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Planning review note R selected externally for report P1; revised P2 pending. Reader retains R on P1 only, no route or dispatch suggestion or action.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-h`. This is design qualification only; execution and owner acceptance remain NotRun.
