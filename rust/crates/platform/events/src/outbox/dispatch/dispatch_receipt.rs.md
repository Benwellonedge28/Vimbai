<!-- Dispatch Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns outbox attempt result evidence. The pinned owner design declares `src/outbox/dispatch/dispatch_receipt.rs` at line 759.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 759 of the pinned master; no implementation at this path. Proposed qualified behavior: Separate attempt from event logical ID/consumer effect; a timed-out attempt requires lookup/reference support before retry decision. Revision 89: Record what the broker or local store confirmed; it is not consumer processing or domain commit evidence.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Dispatch Receipt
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

**Proposed; NotRun.** Given Lose the process between source commitment and broker response. Expected: If outbox intent committed atomically it remains recoverable. Query by original ID. If using separate stores, use verified source feed rather than claiming a shared commit. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.
