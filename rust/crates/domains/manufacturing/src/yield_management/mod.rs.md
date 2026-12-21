# Ownership

This file owns mod for Manufacturing `yield_management`. Planned Rust target: `src/yield_management/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1383; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose measured ordinary output and accepted input quantities with coverage, qualified yield reference and exact owner basis, not process optimization. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts expected_yield.rs, actual_yield.rs, first_pass_yield.rs, rolled_throughput_yield.rs, material_efficiency.rs, process_loss.rs, normal_loss.rs, abnormal_loss.rs, quantity_variance.rs, reconciliation.rs, validation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
qualified ordinary goods count and consumption facts
   ↓
mod
   ↓
advisory reporting readers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by job, material and owner evidence edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for typed inputs and outputs, as-of, coverage and independent qualifications. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For manufacturing yield_management load exactly 11 registered child descriptors from the approved catalogue; withhold validation.rs and observe incomplete closure, no owner write or confirmed operation.

See [M132-I](../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-i) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
