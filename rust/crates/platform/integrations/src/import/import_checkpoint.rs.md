<!-- Import Checkpoint case boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns owner and coverage catch-up. The pinned owner design declares `src/import/import_checkpoint.rs` at line 1551.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Revision 65 source observation at 2187ba166dcc (blob fe0677b36a241fe01bf4af9ac9b85179ebb63b16): Planned module named on line 1551 of the pinned master; no implementation at this path. Proposed qualified behavior: Read validated batch boundary under writer epoch, ensure effects in original operation before advancing after interruption.

# Integration

~~~text
authorized scoped connector or event evidence
   ↓
Import Checkpoint case boundary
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

**Proposed; NotRun.** Shared synthetic case. Given: Uploader disconnects after durable commit but before ACK. Expected: Status unknown until original owner lookup; never resubmit under new identity or assert rollback. Verify this module preserves its declared local stage and evidence without recording any new owner-side effect.
