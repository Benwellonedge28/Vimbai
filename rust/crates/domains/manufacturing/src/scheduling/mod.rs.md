# Ownership

This file owns mod for Manufacturing `scheduling`. Planned Rust target: `src/scheduling/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../MANUFACTURING-DESIGN.md) line 957 for `rust/crates/domains/manufacturing/src/scheduling/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose versioned ordinary plans, scoped reservation status, schedule constraints and approved publication; no dispatch effect on module import. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose ordinary paper-goods administrative calendar references, priority notes and schedule revisions, with no operational sequencing instructions beyond reviewed labels.

Exact direct planned child contracts: `backward_scheduling.rs.md`, `bottlenecks.rs.md`, `changeovers.rs.md`, `critical_path.rs.md`, `dependencies.rs.md`, `dispatch_rules.rs.md`, `disruption_response.rs.md`, `finite_scheduling.rs.md`, `forward_scheduling.rs.md`, `operation_schedule.rs.md`, `priorities.rs.md`, `rescheduling.rs.md`, `resource_conflicts.rs.md`, `schedule.rs.md`, `schedule_baseline.rs.md`, `sequencing.rs.md`, `validation.rs.md`.

# Integration

```text
qualified plan and authoritative availability references
   ↓
mod
   ↓
approved work allocations and review
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by schedule version and stable time order. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scope/date, candidate or published schedule and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Calendar C edition 2 and priority note P edition 1 exist. Composed read reports both and requires matching revision review instead of rewriting calendar C.

Case trace: [m132-b](../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-b).

See [M132-B](../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
