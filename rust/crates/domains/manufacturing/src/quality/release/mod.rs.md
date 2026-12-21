# Ownership

This file owns mod for Manufacturing `quality/release`. Planned Rust target: `src/quality/release/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../../MANUFACTURING-DESIGN.md) line 1304 for `rust/crates/domains/manufacturing/src/quality/release/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose separate competent approval, qualified release and Inventory receipt states; no machine or stock effect. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose ordinary stationery hold/review record metadata independently of Inventory acceptance without performing releases or commanding equipment.

Exact direct planned child contracts: `acceptance.rs.md`, `conditional_release.rs.md`, `quality_hold.rs.md`, `quarantine_request.rs.md`, `rejection.rs.md`.

# Integration

```text
competent external civilian authorities and report references
   ↓
mod
   ↓
quality and Inventory reconciliation readers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lot and authorized qualification revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for lot, opaque report, qualified disposition, validity and approved portion. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): A paper-goods quality release document is recorded but the Inventory receipt is absent; reader retains release reference without reporting stock accepted.

Case trace: [m133-g](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-g).

See [M133-G](../../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-g) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
