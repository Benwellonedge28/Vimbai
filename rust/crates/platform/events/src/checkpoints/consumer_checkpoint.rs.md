<!-- Consumer Checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns consumer-contiguous processing marker. The pinned owner design declares `src/checkpoints/consumer_checkpoint.rs` at line 1257.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1257 of the pinned master; no implementation at this path. Proposed qualified behavior: Bind exact eligible partition and consumer version; write only after required scope proof or explicit marked exclusions. Revision 89: Record verified consumer position independently of publisher or broker offset.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Consumer Checkpoint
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

**Proposed; NotRun.** Given Two workers race to advance the same checkpoint revision and one worker is fenced. Expected: At most the current qualified compare-and-set wins. Older worker does not advance or rewrite checkpoint. At this module boundary, assert: Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1257 of the pinned master; no implementation at this path. Proposed qualified behavior: Bind exact eligible partition and consumer version; write only after required scope proof or explicit marked exclusions. Revision 89: Record verified consumer position independently of publisher or broker offset.
