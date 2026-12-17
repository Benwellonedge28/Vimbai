# sqlite.rs design contract

**Contract:** TRUST6-021 · **Owner lane:** Database adapter · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/src/sqlite.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Qualify transactional/durable mode before opening, use typed parameters and commit effect plus receipt coherently.

## Boundary and compatibility

The adapter enforces approved scoped persistence and conditional barriers. It cannot mint authority, decide accounting policy, or author a financial effect independently. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DatabaseBusy returns bounded refusal without weakening durability. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-021-A1

Fault under supported profile yields old coherent or verified new coherent state, never half-effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Prove single-artifact SQLite readiness

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fd83971653468fadd2b54735ceae46cbc43b24cd`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Isolated SQLite publisher

**Typed input and preconditions:** Candidate file identity, sealed cut, expected schema, required rows and verification budget; pinned isolated step checks integrity, WAL checkpoint and DELETE mode..

**Required result:** Require no dependent WAL sidecar, close file, independently open exact bytes at isolated location and replay named owner comparisons before qualifying artifact.

**Failure/no-effect boundary:** Integrity_check alone does not prove exact data or archive completeness. A busy checkpoint never yields qualified output.

**Acceptance cases (NotRun):**

- B110-02-A: Busy checkpoint produces no published candidate.
- B110-02-B: Archived fixture reopens without sidecars and all expected exact account and journal line identities remain.
