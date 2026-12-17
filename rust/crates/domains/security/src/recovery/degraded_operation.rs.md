# degraded_operation.rs design contract

**Contract:** TRUST7-106 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/recovery/degraded_operation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Differentiate read-only verification from publication or repaired state; disclose permitted diagnostics only.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryDegradedReadOnly prohibits writes. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-106-A1

Signed candidate verifies in degraded mode but publication does not reach owner. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Keep bounded verification non-publishing

[Review scope](../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8d0ebebc0df5cdda90f443d1edf359082de3ad24`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Recovery policy owner

**Typed input and preconditions:** RecoveryKind, explicit destination kind, auth and operation evidence; pinned parser distinguishes verify and SQLite/Postgres restore selectors..

**Required result:** Treat Verify as a read-only evidence stage, with no publish/ref changes. Each restore target requires separately authorized destination and bounded verification.

**Failure/no-effect boundary:** Operator intent or optional output path does not grant permission to write or activate.

**Acceptance cases (NotRun):**

- B110-10-A: Valid verify operation produces check evidence and leaves candidate destination absent.
- B110-10-B: Mismatch operation/destination rejected before loading.
