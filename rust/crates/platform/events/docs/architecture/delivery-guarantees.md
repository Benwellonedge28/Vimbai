# delivery guarantees

**Proposed / NotRun.** [Named master path, line 3073](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L3073); pinned Git blob 1fe6d47a853e8f5df8efca02328cf3e702fbf5c4. [Reconciled owner design](../../PLATFORM-EVENTS-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Distinguish accepted-for-transport, destination applied and durable acknowledgment

## Ownership and preservation

Distinguish delivery or list observations from committed business facts. Preserve legacy response shape and coverage limits without overstating completeness. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A transport ACK after application rejection must not count as delivered-and-applied.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns precise effective-once constraints.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/events/src/events.rs:451` (`pub fn event_deliveries(`): The delivery view exposes recorded delivery observations for specific events.

Revision 65 source observation at 2187ba166dcc (blob 28a62d657588ba1ac369c229019276ff76b3de68): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Transport can redeliver. Owner-level persistence alone can guarantee one business effect and independent validity.

Reconciliation rule: Preserve recorded attempts and explicit result status without interpreting total attempt count as successful consumer acceptance or business effect.

# Integration

```text
authorized scoped connector or event evidence
   ↓
precise effective-once constraints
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

File-specific proposed acceptance (NotRun): Mock an event with two attempts and no consumer-result reference; count two attempts, accepted-delivery and business result unresolved.

Proposed acceptance IDs ECX04, ECX06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]