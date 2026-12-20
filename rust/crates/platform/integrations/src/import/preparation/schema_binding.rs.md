<!-- Schema Binding case boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns source and destination version admission. The pinned owner design declares `src/import/preparation/schema_binding.rs` at line 1557.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1557 of the pinned master; no implementation at this path. Proposed qualified behavior: Retain raw records, missing fields and unsupported versions typed as exception for appropriate scope rather than guessing schema.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Schema Binding case boundary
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

**Proposed; NotRun.** Shared synthetic case. Given: Connector emits malformed/unsupported schema version with previously verified other rows. Expected: Quarantine only affected compatible unit or hold whole atomic batch per contract; no silent fallback or success for incomplete group. Verify this module preserves its declared local stage and evidence without recording any new owner-side effect.
