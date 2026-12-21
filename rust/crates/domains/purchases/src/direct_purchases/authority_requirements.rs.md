# Ownership

This file owns authority requirements for Purchases `direct_purchases`. Planned Rust target: `src/direct_purchases/authority_requirements.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/purchases/PURCHASES-DESIGN.md:709](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/purchases/PURCHASES-DESIGN.md#L709).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Enforce scoped direct-purchase approvals and limits supplied by competent owner, not absent PO waiver. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary direct-purchase proposal preserves external review document reference and original requested quantity separately from owner-approved order or stock receipt.

# Integration

```text
authorized direct policy and buyer evidence
   ↓
authority requirements
   ↓
purchase capture and qualification readers
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by operation and authority revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for intent, scope, source receipt type/edition and status. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [P130-A](../../PURCHASES-ACQUISITION-AND-MATCHING-ACCEPTANCE-130.md#p130-a) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Direct-purchase note D@1 proposes five packs, D@2 six; D@2 lacks review. Reader returns D@1 historical and D@2 pending, no stock or payment action.

Original acceptance trace: `rust/crates/domains/purchases/PURCHASES-ACQUISITION-AND-MATCHING-ACCEPTANCE-130.md#p130-a`. This is design qualification only; execution and owner acceptance remain NotRun.
