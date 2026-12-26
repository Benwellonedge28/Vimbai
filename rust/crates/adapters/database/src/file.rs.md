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

---

## Reconciled contract: file.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## file.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/file.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `6cccbcb29fb65ca6618f3f593292dcea10a26df6`. Full source inspected. Proposed interfaces require consumer reconciliation.

Own legacy snapshot adapter and migration interoperability, not production ledger authority. FileGraph uses MemoryGraph, process-local Mutex only in write_out, mutates memory before writing, uses predictable .writing temporary path, sync_all then rename without directory sync, treats existing empty file as new, exposes snapshot; capabilities transactions=false. Mutation detection is substring matching on Cypher. Preserve SQLite as local runtime authority; do not promote this adapter to authentication or ledger transaction backend without conformance.

Proposed open_legacy(path: &ValidatedPath, mode: LegacyMode, budget: &SnapshotBudget) -> Result<LegacySnapshot, FileFault>; export_snapshot(snapshot: &VerifiedSnapshot, target: &ExclusiveTarget) -> Result<SnapshotReceipt, FileFault>. Default read-only import/export. Require explicit create for absent file; empty existing file is corruption. Validate version, digest, node/edge identities, scope and referential integrity before publishing. Bound input size and decode work; stream or migrate oversized snapshots. Refuse unsafe path aliases and unsupported filesystem semantics. Acquire OS-backed exclusive ownership for any writable compatibility mode; stage mutation on isolated state under lock, validate, write unique exclusively created temporary file with restrictive permissions, flush file, atomically replace on same filesystem, flush parent where supported, then publish memory. If outcome uncertain, fence writer and reopen verified generation; never continue with divergent state. No mutation detection by query substring: typed operation declares read/write. Keep old generation or independent backup until verified; protect encryption keys separately; never claim encryption where absent. Use checked generation and receipt digest. If platform cannot prove durability, refuse authoritative writes. No silent fallback to empty state or another database.

Migration: freeze source writes, capture consistent verified snapshot, import into SQLite/PostgreSQL staging, compare record/edge counts and canonical digests, reconcile balances and replay watermarks, atomically activate target with explicit operator approval. Retain source read-only. Dependencies MemoryGraph, Graph capability contract, dump, migration and filesystem adapter; full consumers pending. Errors CorruptSnapshot, OwnershipConflict, UnsupportedDurability, Io, CommitUnknown, BudgetExceeded; redact paths in public errors. Test disk-full, crash and concurrent processes on supported platforms.

Acceptance criteria:
1. Existing empty file is refused.
2. Invalid snapshot cannot publish state.
3. Failed write leaves prior committed memory visible.
4. Concurrent process cannot acquire writable ownership.
5. Temporary file collision cannot overwrite unrelated data.
6. Crash before replace retains prior generation.
7. Uncertain post-replace outcome fences writes.
8. Unsupported durability cannot advertise transactions.
9. Migration preserves edges and exact financial values.
10. Oversized snapshot fails or streams within budget.

Freeze gate: resolve canonical types, nested instructions and actual consumers; verify acceptance criteria and approve exact digest before freeze.
