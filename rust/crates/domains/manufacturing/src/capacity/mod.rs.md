# Ownership

This file owns mod for Manufacturing `capacity`. Planned Rust target: `src/capacity/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 795; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose resource-qualified capacity windows and candidate allocation/committed receipt distinctions under owner identity and revision. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts definitions.rs, available_capacity.rs, required_capacity.rs, calendars.rs, shifts.rs, utilisation.rs, constraints.rs, bottlenecks.rs, finite_capacity.rs, infinite_capacity.rs, rough_cut_capacity.rs, capacity_requirements.rs, load_balancing.rs, expansion_scenarios.rs, validation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
qualified resource owner evidence
   ↓
mod
   ↓
ordinary planning and reservation review
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by resource and owner revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for resource, time bounds, quantity/unit and evidence kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For manufacturing capacity load exactly 15 registered child descriptors from the approved catalogue; withhold validation.rs and observe incomplete closure, no owner write or confirmed operation.

See [M132-B](../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
