<!-- Inbox Recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns resume after ambiguous effect. The pinned owner design declares `src/inbox/inbox_recovery.rs` at line 1229.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1229 of the pinned master; no implementation at this path. Proposed qualified behavior: Probe native scoped receipt and original event from committed state before reprocessing; no certified integration based on restored inbox files only. Revision 89: Sweep unfinished claims with fencing and restore original identity, never replaying a known completed effect.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Inbox Recovery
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

**Proposed; NotRun.** Given Crash a consumer after effect commit and before checkpoint; redeliver the same event. Expected: Resolve stable effect key, advance checkpoint once and do not apply the business effect twice. Changed digest is quarantined. At this module boundary, assert: Revision 65 source observation at 2187ba166dcc (blob 9e033c9dad740249b8b8c75c785a9fa5d5255c5f): Planned module named on line 1229 of the pinned master; no implementation at this path. Proposed qualified behavior: Probe native scoped receipt and original event from committed state before reprocessing; no certified integration based on restored inbox files only. Revision 89: Sweep unfinished claims with fencing and restore original identity, never replaying a known completed effect.
