# bank_feed_http.rs design contract

**Contract:** TRUST10-004 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/bank_feed_http.rs). Pinned source sampled (1bf6366cb4174d2eaa3f82719897b7c18583f7c7). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Assert provider selection, exact input digest and authorized ingestion scope.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankFeedHttpEvidenceMissing is not posted event. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-004-A1

Replay exact batch then altered digest: one accepted observation and one conflict. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Separate route coverage and actual provider qualification

[Review scope](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1bf6366cb4174d2eaa3f82719897b7c18583f7c7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Bank-feed API suite

**Typed input and preconditions:** Pinned MemoryGraph fixtures exercise single, batch, MT940 and rules; expected typed receipts and parse version..

**Required result:** Preserve HTTP route compatibility while testing per-row origin/operation and completeness in synthetic scope.

**Failure/no-effect boundary:** Mock response cannot count as live provider or independently verified complete period.

**Acceptance cases (NotRun):**

- B112-20-A: Synthetic batch validates one distinct scoped result per fixture row.
- B112-20-B: Synthetic statement import never becomes provider-certified solely from test route success.
