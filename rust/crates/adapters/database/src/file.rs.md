# file.rs design contract

**Contract:** TRUST6-009 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/file.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Stage intended generation and publish only after qualified atomic filesystem barrier. Restore old qualified root unless verified successor.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FileCommitUnknown requires recovery, not new overwrite. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-009-A1

Interrupt before/after durable publication and reopen only proven root. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Check file replacement and power-loss evidence separately

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `27c7ae43797c0420632056ba58ce56de99f1d45d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** File store owns local snapshot, no cross-process guarantee inferred

**Typed input and preconditions:** Paths, file digest, durability capability and prior cut; pinned writes temporary snapshot, flushes then renames under instance lock..

**Required result:** Versioned qualified profile proves old-or-new visibility on same required platform and independent reopen; filesystem/directory durability capabilities must be tested for claimed boundary.

**Failure/no-effect boundary:** No claim for multi-writer processes or power-loss guarantees from instance lock and staging-file flush alone.

**Acceptance cases (NotRun):**

- B110-04-A: Interrupt before rename: previous confirmed digest remains visible; temporary bytes not qualified.
- B110-04-B: Successfully replaced file verified on restart independently; unfurnished power-loss case remains NotRun.


## File snapshot promotion and directory durability

### Ownership

This file owns file-generation staging, publication and power-loss recovery qualification.

### Does not own

This file does not own protected atomic financial capability or storage-device guarantees without qualification.

### Invariants

Legacy write_out flushes the staged file and renames it. Keep legacy file behavior; protected durability requires independently verified file and metadata barriers appropriate to the filesystem, plus stable operation identity. A successful reopen immediately after rename does not by itself prove crash durability. Preserve valid generation provenance and never silently initialise an empty replacement.

### Integration

~~~text
Prior qualified generation and complete staged snapshot
   ↓
File snapshot promotion and directory durability
   ↓
Readers and isolated recovery
~~~

### Scalability

Allow bounded I/O and pin old generation while authorized readers are using it.

### Determinism

Persist intent, generation and expected predecessor before promotion; observe either original or qualified successor after restart.

### Resource safety

Use safe Rust, isolated staging and no concurrent unsynchronized updates; gate capabilities on tested backend profile.

### Errors

PromotionUnknown, SnapshotIncomplete, DurabilityNotQualified.

### Serialization

Generation and operation IDs, exact archive checksum, reopen and barrier evidence.

### Testing

**Proposed; NotRun.** Crash after staging retains original. Simulated power loss after rename but before proven directory barrier remains unqualified until original intent resolves.
