# transactional outbox

**Proposed / NotRun.** [Named master path, line 3066](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L3066); pinned Git blob 1fe6d47a853e8f5df8efca02328cf3e702fbf5c4. [Reconciled owner design](../../PLATFORM-EVENTS-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Store committed mutation and outbox intent under one root decision

## Ownership and preservation

Distinguish delivery or list observations from committed business facts. Preserve legacy response shape and coverage limits without overstating completeness. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Crash after decision before send preserves one immutable pending event.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns producer intent and atomic persistence boundary.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/events/src/events.rs:414` (`pub fn bus_events(`): The current event collection operation lists stored event records rather than proving producer business operations.

Revision 65 source observation at 2187ba166dcc (blob 6270a9953f22305c76615f9d743dbed447ae10da): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Use outbox in same store/transaction or recover from independent verified committed feed; never claim atomic across stores.

Reconciliation rule: Separate producer business reference, observed event record and delivery outcome in outbox diagnostics; a listed event cannot supply producer receipt automatically.

# Integration

```text
authorized scoped connector or event evidence
   ↓
producer intent and atomic persistence boundary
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

File-specific proposed acceptance (NotRun): Mock event E listed with absent producer-effect receipt and a later observed delivery; display event and delivery references, producer effect remains unverified.

Proposed acceptance IDs ECX02, ECX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]