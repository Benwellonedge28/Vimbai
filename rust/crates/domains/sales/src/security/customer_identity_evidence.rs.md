# Ownership

This file owns customer identity evidence for Sales `security`. Planned Rust target: `src/security/customer_identity_evidence.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/sales/SALES-DESIGN.md:2592](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/sales/SALES-DESIGN.md#L2592).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Use authorized qualified identity, purpose and scoped role; raw identity not embedded in commercial event. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** Only an opaque separately reviewed commercial customer-reference metadata record is attached to an ordinary sales report; no identity resolution, credential material or personal details.

# Integration

```text
verified Identity, access, Security and owner decisions
   ↓
customer identity evidence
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

See [S129-H](../../SALES-AUTHORITY-AND-RECOVERY-ACCEPTANCE-129.md#s129-h) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Synthetic sales report S1 references external review-document pointer C; S2 has none. Reader reports S2 unresolved and no personal data or access.

Original acceptance trace: `rust/crates/domains/sales/SALES-AUTHORITY-AND-RECOVERY-ACCEPTANCE-129.md#s129-h`. This is design qualification only; execution and owner acceptance remain NotRun.
