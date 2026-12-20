# engine.rs design contract

**Contract:** TRUST7-057 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/automation/src/engine.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Capture immutable qualified trigger and exact intent; dispatch only after current admission.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AutomationTriggerAmbiguous leaves no dispatch. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-057-A1

Repeat same trigger with fixed date and ID: one logical effect attempt. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Do not turn local rule evaluation into durable dispatch

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0cb80895b7e4709c6449eb48514fb42d12c2fea6`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Automation domain and worker store

**Typed input and preconditions:** RuleVersion, BookScope, exact evaluation snapshot and execution ref; pinned engine holds caller-owned state and separate Book contexts..

**Required result:** Return typed evaluation and qualified requested effects; claim and owner commitment are separate durable operations.

**Failure/no-effect boundary:** Engine success or recreation does not create committed receipt or imply safe replay.

**Acceptance cases (NotRun):**

- B111-23-A: Two independent synthetic Book configurations retain isolated results.
- B111-23-B: After crash, new engine resolves original durable state without minting successor occurrence.


## Schedule occurrence admission versus execution attempts

### Ownership

This file owns exactly one qualified logical occurrence plus append-only execution attempts.

### Does not own

This file does not own performing business effects, granting approvals, or confirming externally scheduled effects.

### Invariants

Legacy trigger creates pending and started rows under separate IDs. Qualified scheduling binds both to one occurrence keyed by schedule edition and intended instant under the approved clock policy. Replaying downtime cannot duplicate the occurrence. Two ambiguous wall-time readings must resolve via the pinned offset/fold policy, never via the worker clock or task name.

### Integration

~~~text
Schedule edition and resolved time occurrence
   ↓
Schedule occurrence admission versus execution attempts
   ↓
Pending task queue and eligible runners
~~~

### Scalability

Resume occurrence scan in bounded windows with deterministic cursor and explicit late handling.

### Determinism

Persist resolved occurrence UTC and scheduled local policy plus original operation; distinguish attempt ids.

### Resource safety

Guard admission with current schedule authority; stale worker ownership cannot change occurrence disposition.

### Errors

OccurrenceTimeUnresolved, AdmissionConflict, ScheduleRevoked.

### Serialization

Schedule/task/occurrence IDs, intended local representation, UTC, zone edition and current attempt refs.

### Testing

**Proposed; NotRun.** Duplicate timer notifications for the same resolved instant create one pending logical occurrence even if restart makes a new attempt. No downstream effect follows merely from admission.
