# recovery model

**Proposed / NotRun.** [Named master path, line 3090](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L3090); pinned Git blob 1fe6d47a853e8f5df8efca02328cf3e702fbf5c4. [Reconciled owner design](../../PLATFORM-EVENTS-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Rebuild from verified contiguous progress and preserve unresolved attempt identity

## Ownership and preservation

Distinguish delivery or list observations from committed business facts. Preserve legacy response shape and coverage limits without overstating completeness. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Crash after send before acknowledgment restores pending original event.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns isolated readback and failover.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/events/src/events.rs:451` (`pub fn event_deliveries(`): The events owner exposes a delivery history read surface separately from event lookup.

Revision 65 source observation at 2187ba166dcc (blob 5bd7e06ca34b188eeba127ed25218a4985d68369): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Validate event bytes AND business receipts with independent activation authorisation; restore can't grant permission or repeat an action.

Reconciliation rule: Recovery review preserves original event identity and previously observed delivery-attempt records, while absent independent consumer outcome remains unresolved.

# Integration

```text
authorized scoped connector or event evidence
   ↓
isolated readback and failover
   ↓
qualified consumer or delivery boundary
```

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

File-specific proposed acceptance (NotRun): Given mock event E with attempt A recorded before restart and no observed consumer result afterward, display A and its original event reference without inventing a successful replay or consumer effect.

Proposed acceptance IDs ECX07, ECX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]