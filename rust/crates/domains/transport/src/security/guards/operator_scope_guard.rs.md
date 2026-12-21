# Ownership

This file owns operator scope guard for Transport `security/guards`. Planned Rust target: `src/security/guards/operator_scope_guard.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:2549](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2549).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Resolve explicitly authorized operator relationship and effective extent; never rely on display name. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary parcel report retains externally supplied operator-reference metadata scoped to exact consignment report edition, no actual operator assignment or eligibility determination.

# Integration

```text
approved Security and access authority responses
   ↓
operator scope guard
   ↓
qualified Transport reads and mutation guards
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, action revision and current authority edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for Book, tenant, actor, action, revision, evidence kind and decision state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T126-A](../../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-a) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Two fictional provider records share display name but have different opaque IDs. One external review applies only to provider A; B unresolved, no dispatch or personal data.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-a`. This is design qualification only; execution and owner acceptance remain NotRun.
