# schema evolution

**Proposed / NotRun.** [Named master path, line 3064](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L3064); pinned Git blob 1fe6d47a853e8f5df8efca02328cf3e702fbf5c4. [Reconciled owner design](../../PLATFORM-EVENTS-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Permit verified compatible decoding under exact registered versions and required fields

## Ownership and preservation

Distinguish delivery or list observations from committed business facts. Preserve legacy response shape and coverage limits without overstating completeness. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Older consumer refuses newer mandatory field without advancing cursor.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns versioned producer/consumer compatibility.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/events/src/events.rs:468` (`pub fn event_types() -> Value {`): The events module exposes a distinct event-type catalogue result.

Revision 65 source observation at 2187ba166dcc (blob bde82836de26a245372560d104123b17b1a5e59a): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Preserve raw content and isolate unsupported variants. Do not drop unknown durable events and mark complete.

Reconciliation rule: Retain event schema edition and registered type identity independently from event instance result and observed consumer compatibility.

# Integration

```text
authorized scoped connector or event evidence
   ↓
versioned producer/consumer compatibility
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

File-specific proposed acceptance (NotRun): Mock two editions of event type T with the same label; catalogue preserves both editions and no consumer compatibility implied without observed test.

Proposed acceptance IDs ECX03, ECX10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]