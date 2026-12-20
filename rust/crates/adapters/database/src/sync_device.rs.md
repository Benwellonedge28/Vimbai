# sync_device.rs design contract

**Contract:** TRUST6-022 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/sync_device.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind device eligibility to exact scope, incarnation and generation; enforce stale-device fence at protected boundary.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DeviceIncarnationNotCurrent rejects grandfathering by label. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-022-A1

New device with same name cannot continue old revoked incarnation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Requalify owner after restore or retirement

[Review scope](../../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `be7d9007593cb17de9fbdf5b37b486fa0656986c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Device lifecycle authority and scoped store

**Typed input and preconditions:** Actor, Book, DeviceId, enrollment generation and device record; pinned scope/owner checks bind stored evidence..

**Required result:** Bind fresh admission to current owner/enrollment and preserve retired/restored history independently.

**Failure/no-effect boundary:** Recovered or retired devices cannot originate new protected commands from historical artifacts.

**Acceptance cases (NotRun):**

- B111-14-A: Active enrolled fixture qualifies under current policy.
- B111-14-B: Retired device remains readable as eligible history but cannot obtain new admission.


## Current registered device at the storage boundary

### Ownership

This file owns validation of restored, revoked, quarantined and wrong-owner device records.

### Does not own

This file does not own membership policy or offline content storage.

### Invariants

Current scoped device record and supplied fence must agree. A restored row remains marked restored and inactive; changing last_seen_seq does not admit it.

### Integration

~~~text
Scoped operation with device fence
   ↓
Current registered device at the storage boundary
   ↓
Offline commit admission
~~~

### Scalability

Validate one exact device row per admission; do not use membership page order to select the device.

### Determinism

Read the device row for the expected Book and compare its exact identifier, actor and expected revision.

### Resource safety

A failure must leave queued local work intact and must not release protected rows.

### Errors

Return not admitted for missing or wrong-owner device; preserve conflict classification for an invalidated fence.

### Serialization

Keep device and member identifiers distinct, and serialize restored and active state independently of last-seen progression.

### Testing

Proposed; NotRun. Capture an admitted fence, revoke the device, then reconnect using that fence. Both fresh owner validation and the old fence must not admit the write; a ordinary last-seen update does not reactivate it.

Provenance: pinned owner source, line 21; original design case `rust/crates/platform/offline-sync/OFFLINE-SYNC-ACCEPTANCE-167.md#S02`.
