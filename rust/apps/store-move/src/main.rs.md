# main.rs design contract

**Contract:** TRUST9-028 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/store-move/src/main.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind explicit source/target and stated mode before invoking migration authorities. Preview has no production write right.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

StoreMoveTargetUnqualified blocks activation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-028-A1

Preview valid fixture and invalid target produce no live writer or route change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 105 readiness rider: Never treat an unsuccessful exit as proof of no writes

[Review scope](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `002205e1f418aba420c87d6516084c3cb336fb60`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** CLI reports observed state; durable move owner resolves a phase.

**Typed input and preconditions:** OperatorDecision, MoveId, plan/execute/rehearse command, EvidenceDestination and verified endpoint identity.

**Required result:** Keep legacy exit and receipt semantics. New protected operator output distinguishes Rehearsal, Staged, Unknown and ReadyForActivation. Emit safe endpoint aliases only and a same-ID lookup for ambiguous outcomes.

**Failure/no-effect boundary:** Pinned optional receipt write happens after data move; if logging fails, do not announce rollback or start a fresh move. Rehearsal must use isolated targets in protected mode.

**Acceptance cases (NotRun):**

- B105-02-A: Move committed but optional text file write fails: verify target remains staged and same-ID recovery supplies receipt.
- B105-02-B: Rehearsal against an active destination is refused before writing, even if legacy switch is present.
