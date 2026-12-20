<!-- Transaction Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns valid storage transaction composition. The pinned owner design declares `src/outbox/transaction_binding.rs` at line 751.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 751 of the pinned master; no implementation at this path. Proposed qualified behavior: Declare one transaction boundary and capability. If different stores, recover from durable committed fact rather than simulate cross-store atomicity. Revision 89: Reject claims of atomicity across stores and use recoverable feed with source sequence when direct binding is unavailable.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Transaction Binding
   ↓
qualified consumer or delivery boundary
~~~

# Scalability

No semantic limit is imposed on eligible observations or deliveries. Bound storage, processing and retransmission explicitly without silent truncation.

# Determinism

Pin stable identity, effective policy, payload type, version and ordering.

# Resource safety

Use Safe Rust, checked bounds, backpressure and active generation fencing.

# Errors

Distinguish invalid, unauthorized, conflict, incomplete and unknown outcome.

# Serialization

Encode scoped producer, intent and audience identities, policy/version, digest, generation and independent receipt/outcome class.

# Testing

**Proposed; NotRun.** Given Lose the process between source commitment and broker response. Expected: If outbox intent committed atomically it remains recoverable. Query by original ID. If using separate stores, use verified source feed rather than claiming a shared commit. Observe this boundary separately: Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 751 of the pinned master; no implementation at this path. Proposed qualified behavior: Declare one transaction boundary and capability. If different stores, recover from durable committed fact rather than simulate cross-store atomicity. Revision 89: Reject claims of atomicity across stores and use recoverable feed with source sequence when direct binding is unavailable.
