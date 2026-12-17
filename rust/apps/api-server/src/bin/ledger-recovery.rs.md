# ledger-recovery.rs design contract

**Contract:** TRUST8-003 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/bin/ledger-recovery.rs). Pinned source sampled (d7cb4b91b1cb599bf0a89c24dacb8ef9bc668b15). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Design read-only preview distinct from explicitly approved recovery activation; classify typed failures and not verified.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RecoveryPreviewNotAuthority cannot promote production route. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-003-A1

Preview qualified isolated archive and show active data unchanged. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 110 readiness rider: Separate bounded verification from publishing authority

[Review scope](../../../../../review/BATCH-110-BACKUP-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this backup and recovery packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `d7cb4b91b1cb599bf0a89c24dacb8ef9bc668b15`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Recovery CLI and Security

**Typed input and preconditions:** Exact sealed cut, Book/archive and checkpoint identity, bounded config and custody evidence; pinned Verify emits verified evidence and config is strictly parsed..

**Required result:** Emit verification receipt only; distinct approved publication operation binds destination and authority before load. Insufficient or unsupported configuration rejects first.

**Failure/no-effect boundary:** No publish permission from successful verification or matching identity alone.

**Acceptance cases (NotRun):**

- B110-20-A: Verified qualified archive produces only verification result and leaves destination absent.
- B110-20-B: Wrong checkpoint or zero approved resource budget fails before opening destination.
