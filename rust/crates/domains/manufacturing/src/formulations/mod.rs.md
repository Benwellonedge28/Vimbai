# Ownership

This file owns mod for Manufacturing `formulations`. Planned Rust target: `src/formulations/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against [pinned master](../../MANUFACTURING-DESIGN.md) line 653 for `rust/crates/domains/manufacturing/src/formulations/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Export only restricted document reference, purpose authorization and review status for ordinary benign goods, without domain recipe logic. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

Reconciliation rule: Expose only the complete set of ordinary pantry product administrative document-reference interfaces and explicit review states; import neither retrieves source content nor performs computation.

Exact direct planned child contracts: `approval.rs.md`, `balancing/mod.rs.md`, `composition.rs.md`, `concentration.rs.md`, `formula.rs.md`, `ingredient.rs.md`, `outputs/mod.rs.md`, `potency.rs.md`, `process_parameters/mod.rs.md`, `recipe.rs.md`, `revision.rs.md`, `scaling/mod.rs.md`, `validation.rs.md`.

# Integration

```text
authorized opaque external civilian document metadata
   ↓
mod
   ↓
restricted administrative registry
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by opaque record and accepted review edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for opaque approved external record ID, revision, tenant/Book, review/authority state and authorized dates only; reject raw operational payloads and parameters. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Given reviewed document identity D and pending independent approval metadata A, reader exposes both references but no operational knowledge or effective manufacturing action.

Case trace: [m133-e](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-e).

See [M133-E](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-e) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
