<!-- Webhook Source case boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns inbound event admission binding. The pinned owner design declares `src/ingestion/sources/webhook_source.rs` at line 1136.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1136 of the pinned master; no implementation at this path. Proposed qualified behavior: Bind approved issuer scope/schema and event ID to raw bytes, reject unsupported variants before invoking any consumer.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Webhook Source case boundary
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

**Proposed; NotRun.** Shared synthetic case. Given: Two retries contain same scoped id/digest and one contains changed bytes under same ID. Expected: One admission and same durable receipt, conflicting payload refused without side effect. Verify this module preserves its declared local stage and evidence without recording any new owner-side effect.
