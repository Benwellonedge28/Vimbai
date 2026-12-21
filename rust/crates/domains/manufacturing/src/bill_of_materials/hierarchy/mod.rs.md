# Ownership

This file owns bill of materials / hierarchy module boundary for Manufacturing `bill_of_materials/hierarchy`. Planned Rust target: `src/bill_of_materials/hierarchy/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 589; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export stable approved interfaces for `cycle_detection.rs`, `multi_level.rs`, `nested_assembly.rs`, `phantom_assembly.rs`, `single_level.rs`, `traversal.rs`. Module registration must neither create records nor choose defaults for missing authorities. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts single_level.rs, multi_level.rs, phantom_assembly.rs, nested_assembly.rs, traversal.rs, cycle_detection.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
approved ordinary component metadata owners
   ↓
bill of materials / hierarchy module boundary
   ↓
inventory and administrative planning
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by product edition and component occurrence. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for civil product edition, scoped component ref, exact amount/unit and validity. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For manufacturing bill_of_materials hierarchy load exactly 6 registered child descriptors from the approved catalogue; withhold cycle_detection.rs and observe incomplete closure, no owner write or confirmed operation.

See [M132-F](../../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-f) (NotRun). In isolation, instantiate the boundary against a capability-limited in-memory port and prove importing or registering it performs no domain write.
