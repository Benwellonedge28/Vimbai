# Ownership

This file owns authorized notification target data.

Exact repository placement verified against pinned master line 710; planned design only, not implementation evidence.

# Does not own

This file does not own independent inventory, custody, authorization or financial action outside the stated lane.

# Invariants

Revision 63 source observation at 2187ba166dcc (blob 05a83b31aa9815e329dd4942e877dbdf2506b795): Planned module named on line 710 of the pinned master; no implementation at this path.
Proposed qualified behavior: Keep intended disclosure target independent of signing or accepting authority; recheck at release and minimize evidence.

Reconciliation rule: Retain an opaque nominated party descriptor independently of communication or delivery state.

# Integration

```text
authorized shipment, custody or receipt evidence
   ↓
authorized notification target data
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

File-specific proposed acceptance (NotRun): A stationery consignment has party P1 listed while receipt lists P2; retain both and do not send any notice.

Proposed acceptance IDs DLX11, DLX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

**Planned file contract; NotRun.** src/consignments/notify_party.rs is named in **rust/crates/domains/logistics/LOGISTICS-DESIGN.md**, line 710. No Rust implementation exists at the pinned path.
