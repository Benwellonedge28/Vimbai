# Ownership

This file owns price override evidence for Sales `security`. Planned Rust target: `src/security/price_override_evidence.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../SALES-DESIGN.md) line 2593 for `rust/crates/domains/sales/src/security/price_override_evidence.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Require approved exact original/new amount, currency, scope and revision. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Ordinary retail price amendment evidence is a separate review document bound to the exact order revision and does not change existing financial records.

# Integration

```text
verified Identity, access, Security and owner decisions
   ↓
price override evidence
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

File-specific proposed acceptance (NotRun): Order O@1 has a reviewed price-amendment note, O@2 has a different price and no matching review. Reader retains O@1 review and O@2 unresolved.

Case trace: [s129-h](../../SALES-AUTHORITY-AND-RECOVERY-ACCEPTANCE-129.md#s129-h).

See [S129-H](../../SALES-AUTHORITY-AND-RECOVERY-ACCEPTANCE-129.md#s129-h) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
