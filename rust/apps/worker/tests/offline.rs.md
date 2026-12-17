# offline.rs design contract

**Contract:** TRUST10-028 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/worker/tests/offline.rs). Pinned source sampled (14197410d5ef0bfcb1bf8492858cf4eea50b7e88). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Verify disconnected pending intent and stable original identity after reconnection.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

WorkerOfflineOutcomeUnknown no auto-replay. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-028-A1

Lost response after possible delivery resolves original operation only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 111 readiness rider: Qualify repeat passes on actual persistent fixture

[Review scope](../../../../review/BATCH-111-WORKER-EVENT-SYNC-PACKET.md). Existing design and scoped repository observations reconciled in this worker, event and sync packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `14197410d5ef0bfcb1bf8492858cf4eea50b7e88`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Offline worker qualification owner

**Typed input and preconditions:** Pinned scratch file-backed worker process fixture and recorded runs; exact Book and due identity..

**Required result:** Read persistence independently across separate invocations and preserve isolation between fixtures.

**Failure/no-effect boundary:** No claim about active production or Postgres from file scenario.

**Acceptance cases (NotRun):**

- B111-22-A: First pass runs, second finds same receipt with no second effect.
- B111-22-B: Two Books with equal rule labels retain separate occurrences.
