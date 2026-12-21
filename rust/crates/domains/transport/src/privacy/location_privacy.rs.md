# Ownership

This file owns location privacy for Transport `privacy`. Planned Rust target: `src/privacy/location_privacy.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:2576](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L2576).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Minimize position precision, retention and recipients; unauthorized users receive no tracking details. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** An ordinary paper-goods delivery summary excludes precise locations and tracking details unless independently authorized and necessary; it never collects location data itself.

# Integration

```text
verified current permissions and owner retention policy
   ↓
location privacy
   ↓
minimum authorized Transport projections
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by policy epoch, source edition and purpose. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for purpose, recipient, field scope, data revision and receipt kind. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T126-E](../../TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-e) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** A shipment summary has a permitted administrative report ID and withheld synthetic location field. Reader returns report ID only, withheld location is not disclosed or inferred.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-AUTHORITY-AND-RECOVERY-ACCEPTANCE-126.md#t126-e`. This is design qualification only; execution and owner acceptance remain NotRun.
