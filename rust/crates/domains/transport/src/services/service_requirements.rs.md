# Ownership

This file owns service requirements for Transport `services`. Planned Rust target: `src/services/service_requirements.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 598; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Bind approved capacity, accessibility, crew and resource prerequisites; unknown prerequisites do not qualify. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Preserve service occurrence ID, requirement-document edition and coverage reference independently of service outcome; missing coverage is distinct from an empty requirement list.

# Integration

```text
approved schedule, demand and owner acknowledgments
   ↓
service requirements
   ↓
trip planning and fulfilment readers
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by service occurrence, operation ID and evidence revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for service ID, occurrence, source revision and fulfilment kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic library shuttle service descriptions have the same public display name but separate occurrence and requirement identifiers; missing coverage remains unknown and no trip is created.

See [T123-E](../../TRANSPORT-PLANNING-AND-DISPATCH-ACCEPTANCE-123.md#t123-e) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
