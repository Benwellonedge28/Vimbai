# Ownership

This file owns cross border handover for Transport `cross_border`. Planned Rust target: `src/cross_border/cross_border_handover.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:1909](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1909).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Require independent release and accepted custody with appropriate authority scope; crossing alone is insufficient. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary stationery shipment handover-report metadata entry retains externally reported origin and independently received destination document references; crossing alone does not establish acceptance or permission.

# Integration

```text
external authorities and qualified administrative evidence
   ↓
cross border handover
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

See [T124-H](../../TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-h) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** A fictional paper-goods consignment records origin handover note and crossing observation but destination receipt missing. Reader displays origin and crossing separately, destination unknown.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-h`. This is design qualification only; execution and owner acceptance remain NotRun.
