# Ownership

This file owns changeover for Manufacturing `work_centres`. Planned Rust target: `src/work_centres/changeover.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../MANUFACTURING-DESIGN.md) line 759 for `rust/crates/domains/manufacturing/src/work_centres/changeover.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Record accepted external changeover window/reference without machine steps. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Work centre administrative calendar references remain independent of physical setup, readiness and actual production events.

# Integration

```text
qualified civilian equipment and staffing references
   ↓
changeover
   ↓
scheduling and capacity readers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by centre, window and authority edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for centre ID, capability/restriction refs, window and accepted disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): A calendar records ordinary stationery changeover note C with no external readiness receipt; expect calendar note visible and readiness unresolved.

Case trace: [m132-b](../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-b).

See [M132-B](../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
