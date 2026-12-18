# device_requirements.rs design contract

**Contract:** TRUST7-107 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/recovery/device_requirements.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind independently admitted replacement device and distinguish exact prior incarnation; lineage alone grants nothing.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryDeviceUnqualified blocks preflight. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-107-A1

Legacy device record cannot be used where distinct new enrolment is required. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Require distinct enrolled replacement identity

[Review scope](../../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1febef2b6475d44f9db490972fdc60668c08605f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Device lifecycle and recovery policy owners

**Typed input and preconditions:** OriginalDeviceId, ReplacementDeviceId, scoped registration proof and current generation; pinned requires distinct registration..

**Required result:** Retain original identity/history and require approved new device registration with fresh scope before any eligible sync.

**Failure/no-effect boundary:** A replacement cannot inherit sender authority, old receipt clock or eligibility from restored bytes.

**Acceptance cases (NotRun):**

- B110-11-A: Same device ID is not replacement proof.
- B110-11-B: Distinct newly enrolled device may open eligible recovered historical custody without claiming it originated old operations.
