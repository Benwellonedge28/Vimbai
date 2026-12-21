# Ownership

This file owns signature binding for Transport `ticketing/protection`. Planned Rust target: `src/ticketing/protection/signature_binding.rs`. This is a design contract, not an existing callable interface.

Exact owning design pin: [rust/crates/domains/transport/TRANSPORT-DESIGN.md:1186](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/transport/TRANSPORT-DESIGN.md#L1186).

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Pass opaque signed ticket evidence to established verifier; match issuer, ticket and payload edition without altering primitive or protocol. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

**File-specific invariant:** Retain only opaque independently issued ordinary passenger-ticket review document identity, issuer reference and edition; no cryptographic protocol, signing or ticket validation action is performed.

# Integration

```text
qualified issuance, redemption and validation authorities
   ↓
signature binding
   ↓
boarding and entitlement readers
```

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scoped ticket ID, writer epoch and committed revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for ticket ID, product edition, applicable leg, remaining quantity and receipt state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

See [T124-B](../../../TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-b) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.

**File-specific proposed acceptance (NotRun):** A fictional ticket administration report has reviewed external signature-evidence document S@1; S@2 amended. Reader returns S@1 metadata only, S@2 unresolved; no travel or ticket decision.

Original acceptance trace: `rust/crates/domains/transport/TRANSPORT-PASSENGER-AND-FREIGHT-ACCEPTANCE-124.md#t124-b`. This is design qualification only; execution and owner acceptance remain NotRun.
