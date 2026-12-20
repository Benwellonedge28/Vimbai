# dump.rs design contract

**Contract:** TRUST6-007 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/dump.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Export exactly authorized scope/cut and manifest with integrity evidence; export does not authorize restore.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DumpCoverageIncomplete cannot be certified complete. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-007-A1

Interrupted dump cannot present shared artifact as complete; foreign scope never serialized. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Version intentional restore transformations and fail on missing lineage

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `460719f631875ef8d0f735d6a12f91d8787c3a35`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store owns raw record/edge custody; identity owners decide safe reactivation.

**Typed input and preconditions:** ManifestFormat, cut, ordered per-kind records, typed stable endpoints, before/after transformation decisions, digest and independent readback..

**Required result:** Preserve opaque records and recorded relationships, not graph reconstruction. Explicitly log the pinned inactive-session and restored protected-workflow transformations by record/rule while retaining origin references.

**Failure/no-effect boundary:** Line-valid JSONL is not completeness. Require count, root digest and explicit end marker; incomplete edge endpoints, unknown duplicate identities or transform drift block activation.

**Acceptance cases (NotRun):**

- B105-05-A: Truncate export on a valid line boundary: parser may read complete lines but qualification rejects missing close manifest.
- B105-05-B: Session preserved historically as inactive while protected workflow retains original ID and restored evidence marker; neither reactivates automatically.


## Batch 110 readiness rider: Version full scope versus ledger-only archive

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `460719f631875ef8d0f735d6a12f91d8787c3a35`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Store dump owns raw entries and edges; policy governs restored state

**Typed input and preconditions:** ScopeSet, family list, archive kind, cut, approved transformations and exact authenticated file bytes; pinned bundle serializes records and edges separately and transforms restored authority records..

**Required result:** Require immutable manifest and typed coverage; compare original IDs plus every declared transform and endpoint after load.

**Failure/no-effect boundary:** Never reconstruct relationships from numeric equality or elevate archived grants into current authority.

**Acceptance cases (NotRun):**

- B110-06-A: A ledger-only artifact verifies its three families but cannot assert identity or device recovery.
- B110-06-B: Same totals with missing journal/account edge blocks qualified parity.


## Export frontier and edge closure evidence

### Ownership

This file owns complete authorized archive cut and independently reopened bytes.

### Does not own

This file does not own restoring grants, activating target writers, or claiming posting from export.

### Invariants

Legacy Dump::take reads each kind under label limits and exports edges. Qualified archive checks exhaustion per kind at one snapshot and all edge endpoints under approved scope, preserving missing endpoints as incomplete evidence rather than dropping edges. Manifest requires byte-verification and independent restore qualification; export itself is not activation.

### Integration

~~~text
Authorized store snapshot, full scoped rows and relationships
   ↓
Export frontier and edge closure evidence
   ↓
Restore verifier and migration reviewer
~~~

### Scalability

Page records/edges on pinned cut; a full page is not terminal unless an independently observed exhaustion marker confirms it.

### Determinism

Use stable scoped identity and direction for every edge, ordered source positions and explicit type manifests.

### Resource safety

Keep intended privacy filters explicit and never preserve active grant status through a restore.

### Errors

ArchiveCoverageIncomplete, MissingEdgeEndpoint, ReopenMismatch.

### Serialization

Cut/schema IDs, exact file checksums, by-kind exhaustion and directed edge inventories.

### Testing

**Proposed; NotRun.** Required row lies just past per-kind limit and an edge references it. Archive cannot certify Complete until continuation reads it and reopened archive matches the inventory.
