# Ownership

This file owns tool life for Manufacturing `tooling`. Planned Rust target: `src/tooling/tool_life.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md:1482](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md#L1482).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Reference approved administrative reviewed limit status without numerical operating instructions. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. This contract is administrative software for ordinary civilian goods; no procedures, setpoints, process formulas, tool designs or device actuation are in scope. Every match and write stays within authorized tenant, Book and site scope.

**File-specific invariant:** Retain only externally authored administrative review-document record and version for an ordinary facilities tool; no operating limits or numerical use guidance.

# Integration

```text
qualified ordinary equipment/tool administrative evidence
   ↓
tool life
   ↓
civilian capacity and review records
```

# Scalability

No semantic limit is imposed on valid Manufacturing records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by qualified tool/reference and scope revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for tool ID, availability and opaque independent qualification. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [M133-B](../../MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** Tool record T links reviewed document L@1; amended L@2 pending. Reader returns review status per edition, rejects numerical operating-limit fields.

Original acceptance trace: `rust/crates/domains/manufacturing/MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md#m133-b`. This is design qualification only; execution and owner acceptance remain NotRun.
