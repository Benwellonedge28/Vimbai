# backup.rs design contract

**Contract:** TRUST9-044 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/backup.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact scoped source cut, manifest and archive completeness; separate authorized restore from backup acquisition.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BackupCoverageIncomplete blocks protected promotion. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-044-A1

Archive lacks one required component; active namespace remains unchanged. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Backup metadata is not restore evidence

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `6881bcf863681d3e32d998e9c5644c944bbe2523`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Legacy metadata records remain; runtime archive owner verifies bytes and isolated readback.

**Typed input and preconditions:** BookId, ArchiveByteDigest, SignedManifest, ScopeCut, InertRestoreWitness.

**Required result:** Certify restore only when actual ciphertext and readback independently qualify.

**Failure/no-effect boundary:** Completed metadata or guessed archive size never enough; no live overwrite/dispatch from drill.

**Acceptance cases (NotRun):**

- B101-18-A: Legacy metadata appears completed but missing bytes blocks.
- B101-18-B: Valid archive with wrong Book fails even if bytes authenticate.


## Batch 102 readiness rider: Independent restore witness

[Review scope](../../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Data publishes metadata; isolated restore evidence is a distinct owner outcome.

**Typed input and preconditions:** ArchiveDigest, AuthorizedKeyHandle, IsolatedTarget, ExpectedDataset, NoEgress.

**Required result:** Require verified readback of exact synthetic scope with side effects disabled.

**Failure/no-effect boundary:** Legacy status completed is not evidence, and valid ciphertext alone does not certify restoration.

**Acceptance cases (NotRun):**

- B102-18-A: Marked-completed metadata with archive absent fails.
- B102-18-B: Real archive contains matching records but wrong Book key denies opening.


## Batch 110 readiness rider: Require actual archive and independently restored cut

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `6881bcf863681d3e32d998e9c5644c944bbe2523`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Data catalog plus backend recovery owners

**Typed input and preconditions:** BookScope, ExpectedDigest, ArtifactByteLength, observed readback and checkpoint; pinned backup record can say completed with metadata and zero bytes..

**Required result:** Keep compatibility labels and add verified archive and restore receipts only after checking actual bytes and named recovery cut.

**Failure/no-effect boundary:** Identity checksum cannot prove archive integrity or restorable state.

**Acceptance cases (NotRun):**

- B110-12-A: Legacy completed zero-byte metadata stays Unverified.
- B110-12-B: Correct identity metadata with mismatched archive bytes never passes qualification.


## Data backup bytes and isolated restored scope

### Ownership

This file owns backup metadata boundary, complete manifest and isolated restored scope check.

### Does not own

This file does not own granting restored access, selecting live writers or treating metadata as artifact bytes.

### Invariants

Legacy take_backup reports completed and metadata digest with size zero, not copied bytes. Protected verification independently reopens the actual staged bytes and checks stable tenant/dataset relationships against an approved manifest. Matching digest and counts cannot admit crossed scope.

### Integration

~~~text
Authorized backup cut and staged exact manifest
   ↓
Data backup bytes and isolated restored scope
   ↓
Isolated restore verification and owner activation
~~~

### Scalability

Stream member checks at pinned coverage and track incomplete maps.

### Determinism

Pin artifact and original identities and directed relationships across restart.

### Resource safety

Keep staged contents private and original source intact; never infer active grants from archive.

### Errors

BackupBytesUnavailable, OwnerLinkMismatch, RestoreUnverified.

### Serialization

Artifact and scoped inventory IDs, reopened byte evidence and per-relationship result.

### Testing

**Proposed; NotRun.** Bytes and counts match but one record points to the wrong tenant. Restore cannot qualify or replace live data.
