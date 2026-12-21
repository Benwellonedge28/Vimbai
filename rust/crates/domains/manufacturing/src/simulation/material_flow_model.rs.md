# Ownership

This file owns material flow model for Manufacturing `simulation`. Planned Rust target: `src/simulation/material_flow_model.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../MANUFACTURING-DESIGN.md) line 1931 for `rust/crates/domains/manufacturing/src/simulation/material_flow_model.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Use abstract inventory bookkeeping of approved ordinary goods units, no mixing/process transformation. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: An ordinary stationery stock-report simulation links opaque hypothetical inventory-report references without process pathways, physical flow or manufacturing parameters.

# Integration

```text
authorized synthetic administrative scenarios and read-only capacity facts
   ↓
material flow model
   ↓
human advisory readers
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scenario edition and qualified result revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for scenario, synthetic premise, allowed record states and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Scenario M has an inventory receipt reference marked hypothetical; real inventory report lacks a receipt. Expect M simulated, actual inventory unchanged.

Case trace: [m133-e](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-e).

See [M133-E](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-e) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
