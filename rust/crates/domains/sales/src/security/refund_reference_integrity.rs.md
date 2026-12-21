# Ownership

This file owns refund reference integrity for Sales `security`. Planned Rust target: `src/security/refund_reference_integrity.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../SALES-DESIGN.md) line 2599 for `rust/crates/domains/sales/src/security/refund_reference_integrity.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Reject unrelated payment/return evidence or duplicate refund receipt; cannot execute payment. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: An ordinary retail refund report is only a separately received reference linked to its exact return note and original sale; it never initiates reimbursement.

# Integration

```text
verified Identity, access, Security and owner decisions
   ↓
refund reference integrity
   ↓
qualified Sales mutations and protected reads
```

# Scalability

No semantic limit is imposed on valid Sales records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by policy epoch, action revision and accepted decision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for actor, tenant, Book, precise action, revision and expiry. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): A refund metadata record relates to sale S1 and return R1, while current request is S2/R2. Show mismatch and no settled status.

Case trace: [s129-h](../../SALES-AUTHORITY-AND-RECOVERY-ACCEPTANCE-129.md#s129-h).

See [S129-H](../../SALES-AUTHORITY-AND-RECOVERY-ACCEPTANCE-129.md#s129-h) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
