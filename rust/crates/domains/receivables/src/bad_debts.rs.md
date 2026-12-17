# bad_debts.rs design contract

**Batch 073 implementation handoff reconciliation.** Legacy recovery record/journal-shaped output is not a confirmed source credit or durable Ledger effect; cap new allocations against exact eligible written-off slice. See [operation contracts](../../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-083 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/receivables/src/bad_debts.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Record qualified evidence of eligible outstanding debt and approved write-off proposal; Accounting/Ledger boundary confirms effect independently.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivableWriteOffStale refuses when settlement changes outstanding amount. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-083-A1

Retain original debt history while stale full write-off cannot route posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Track write-off recovery against remaining historic capacity

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c9daa1e55e7da172259f4f98a05b86a9c8ae2c29`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Receivables historical adjustment and ledger owner

**Typed input and preconditions:** WriteOffRef, original amount, eligible receipt, exact remaining capacity, scoped OpId; pinned marks recovery done on accumulated threshold..

**Required result:** Apply only matching authorized recovery with independent durable receipt once; no new live invoice.

**Failure/no-effect boundary:** Never reset history, overrecover or consume duplicate evidence under new operation.

**Acceptance cases (NotRun):**

- B113-13-A: Historic write-off30 and eligible recovery10 leaves recovery capacity20 with live AR unchanged.
- B113-13-B: Duplicate external evidence under different operation cannot decrement again.
