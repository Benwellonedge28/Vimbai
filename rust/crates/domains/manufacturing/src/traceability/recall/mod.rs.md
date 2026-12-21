# Ownership

This file owns mod for Manufacturing `traceability/recall`. Planned Rust target: `src/traceability/recall/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1343; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose scoped administrative lot tracing and approved authority recall references; no communications or physical response procedure on import. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts impact_assessment.rs, affected_batches.rs, containment_request.rs, recall_evidence.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
approved ordinary input and output lineage records
   ↓
mod
   ↓
authorized tracing and review
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by lineage edge/occurrence and qualified revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for lot/serial, source IDs, quantity basis and coverage. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For manufacturing traceability recall load exactly 4 registered child descriptors from the approved catalogue; withhold recall_evidence.rs and observe incomplete closure, no owner write or confirmed operation.

See [M132-F](../../../MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md#m132-f) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
