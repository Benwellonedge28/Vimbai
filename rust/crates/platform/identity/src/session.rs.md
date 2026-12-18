# session.rs design contract

**Contract:** TRUST6-123 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/session.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve scoped expiration, rotation and audit; in-memory observation distinct from durable revocation.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SessionGenerationStale cannot qualify. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-123-A1

Advance clock and rotate; previous token denied and original outcome retained. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Preserve session timing and end reason

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `70f9c11d6ffa02ad8438b25a28f34e837a110852`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns absolute/idle timing and end state.

**Typed input and preconditions:** SessionId, PrincipalId, absolute deadline, idle last-activity and deadline, terminal reason and policy epoch..

**Required result:** Copy timing and end history exactly for retained references; end state remains terminal. Accelerated expiration is recorded separately, not an edit of the source record.

**Failure/no-effect boundary:** Restart or restore never resets a deadline; active session issuance follows reauth contract.

**Acceptance cases (NotRun):**

- B105-21-A: Previously expired session retains original deadline and reason.
- B105-21-B: Originally unexpired reference remains archival, with no new active session from copying.
