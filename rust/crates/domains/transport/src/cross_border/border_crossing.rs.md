# Ownership

This file owns border crossing for Transport `cross_border`. Planned Rust target: `src/cross_border/border_crossing.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../TRANSPORT-DESIGN.md) line 1901 for `rust/crates/domains/transport/src/cross_border/border_crossing.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Record dated reported crossing and qualified authority receipt separately; no routing or evasion guidance. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Archived ordinary-paper shipment crossing observation and an independently issued authority document retain separate record identities.

# Integration

```text
external authorities and qualified administrative evidence
   ↓
border crossing
   ↓
scoped civilian journey and handoff readers
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by leg occurrence, authority namespace and effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for leg, authority/document reference, validity, scope and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Stationery shipment C has a crossing observation but no independent clearance document metadata; expect observation only, clearance unknown.

Case trace: [t124-h](../../TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-h).

See [T124-H](../../TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-h) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
