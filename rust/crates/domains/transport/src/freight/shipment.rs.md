# Ownership

This file owns transport freight identity and source scope.

Exact repository placement verified against [pinned master](../../TRANSPORT-DESIGN.md) line 1260 for `rust/crates/domains/transport/src/freight/shipment.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 2fa01aa130572c9f6ff259171e87680e29e74063): Planned module named on line 1260 of the pinned master; no implementation at this path.
Proposed qualified behavior: Use scoped carrier/leg/shipment projection with observed authority, preserve links to Logistics and don't duplicate core source record.

Reconciliation rule: Transport keeps a read-only ordinary consignment projection linked to the owning Logistics record edition rather than copying the authoritative shipment state.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
transport freight identity and source scope
   ↓
qualified transport, stock or commercial consumers
```

# Scalability

No semantic limit is imposed on eligible shipments, legs or records. Use explicit resource budgets and resumable continuations.

# Determinism

Pin stable identity, authority/version and actual temporal basis.

# Resource safety

Use Safe Rust, bounded buffers, checked units and cancellation.

# Errors

Distinguish refused, ambiguous, incomplete, stale and unknown outcomes.

# Serialization

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

# Testing

File-specific proposed acceptance (NotRun): Two transport leg reports reference Logistics shipment S edition 5. Expect one source shipment identity with both linked legs; no second shipment creation.

Case trace: [PROFILE-ACCEPTANCE.md](../../../../platform/books/PROFILE-ACCEPTANCE.md) / DLX05.

Proposed acceptance IDs DLX05, DLX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/freight/shipment.rs is named in **rust/crates/domains/transport/TRANSPORT-DESIGN.md**, line 1260. No Rust implementation exists at the pinned path.
