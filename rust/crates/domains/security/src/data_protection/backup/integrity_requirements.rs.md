# integrity_requirements.rs design contract

**Contract:** TRUST6-068 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/data_protection/backup/integrity_requirements.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Protect staged archive integrity through qualified provider and exact archive binding; separate verified bytes from completeness and current authority.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BackupIntegrityUnverified leaves existing backup state unchanged. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-068-A1

Valid encoded chunks from two archives cannot be combined as verified complete. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Authenticate archive identity before consuming contents

[Review scope](../../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d5161fdb293ae7770fae09863694ab24b4006e66`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Security owns archive cryptographic verification

**Typed input and preconditions:** Book scope, ArchiveId, key epoch, bounded encoded bytes and format revision; pinned seal/open binds key and archive..

**Required result:** Verify selected bytes and scope with entitled custodian before passing authenticated content to restore processor. A signed identity must still match actual bytes.

**Failure/no-effect boundary:** Wrong scope/key or malformed artifact yields no decoded business data, new custody receipt or recovery state.

**Acceptance cases (NotRun):**

- B110-08-A: Known valid authorized archive opens only under same scoped verification policy.
- B110-08-B: Archive bytes that differ from manifest fail qualification before staging durable rows.
