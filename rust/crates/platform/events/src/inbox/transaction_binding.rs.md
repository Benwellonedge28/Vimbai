<!-- Transaction Binding; planned design only, no implementation claimed. -->

# Ownership

This file owns effect and inbox storage consistency. The pinned owner design declares `src/inbox/transaction_binding.rs` at line 1227.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1227 of the pinned master; no implementation at this path. Proposed qualified behavior: Declare atomic boundary or recoverable equivalent and refuse double claim across concurrent consumers. Revision 89: Require atomic inbox plus effect only within same store or use an idempotent authoritative owner with original-key lookup.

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

**Proposed; NotRun.** Given Crash a consumer after effect commit and before checkpoint; redeliver the same event. Expected: Resolve stable effect key, advance checkpoint once and do not apply the business effect twice. Changed digest is quarantined. At this module boundary, assert: Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1227 of the pinned master; no implementation at this path. Proposed qualified behavior: Declare atomic boundary or recoverable equivalent and refuse double claim across concurrent consumers. Revision 89: Require atomic inbox plus effect only within same store or use an idempotent authoritative owner with original-key lookup.
