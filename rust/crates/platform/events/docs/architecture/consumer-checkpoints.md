# consumer checkpoints

**Proposed / NotRun.** [Named master path, line 3075](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/PLATFORM-EVENTS-DESIGN.md#L3075); pinned Git blob 1fe6d47a853e8f5df8efca02328cf3e702fbf5c4. [Reconciled owner design](../../PLATFORM-EVENTS-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Persist checkpoints under consumer generation and verified scope before reclaiming eligible history

## Ownership and preservation

Distinguish delivery or list observations from committed business facts. Preserve legacy response shape and coverage limits without overstating completeness. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/events/src/events.rs). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Delayed ACK from replaced device cannot update the successor generation.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns durable consumer offset coverage.

# Does not own

This file does not own independent accounting, settlement, disclosure or consumer effects outside its lane.

# Invariants

Observed pinned source `rust/crates/platform/events/src/events.rs:414` (`pub fn bus_events(`): The events module has an explicit event listing operation separate from subscription and delivery operations.

Revision 65 source observation at 2187ba166dcc (blob 005a578ea4a58bfcd340fb093eee6f1ed0577a3c): The pinned design gives this subject its own component contract.
Proposed qualified behavior: Fenced current writer advances only through contiguous qualified effects; no use of stale cached offset after failover.

Reconciliation rule: A consumer-view checkpoint must retain exact event identity and observed source cut independently of event list position or event count.

# Integration

```text
authorized scoped connector or event evidence
   ↓
durable consumer offset coverage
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

File-specific proposed acceptance (NotRun): Mock event list E1 and E2 with same timestamp and checkpoint referencing only E1; preserve explicit checkpoint identity and E2 processing unknown.

Proposed acceptance IDs ECX03, ECX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]