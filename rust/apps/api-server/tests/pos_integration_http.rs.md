# pos_integration_http.rs design contract

**Contract:** TRUST11-020 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/pos_integration_http.rs). Pinned source sampled (452ebb6ea1803b3a74c0d8349fdec6a666a342a9). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Check source sale link and downstream owner receipts separately; ACK isn't all-effects proof.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PosDownstreamUnconfirmed stays pending. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-020-A1

Outage after source acceptance retains pending linkage without second sale. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Keep queue ingestion and durable posting separate

[Review scope](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `452ebb6ea1803b3a74c0d8349fdec6a666a342a9`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** POS API qualification

**Typed input and preconditions:** Pinned tests fixed addresses, terminal/taking readback, batch retry refusal and manually marked synced status; synthetic queue input and exact receipt provenance..

**Required result:** Keep compatibility tests while testing protected row progression from observed to independently evidenced posting. Lost acknowledgment uses same scoped operation.

**Failure/no-effect boundary:** Do not count synced marker alone as ledger/stock authority or certify real payment provider from fixtures.

**Acceptance cases (NotRun):**

- B113-04-A: Repeat identical batch retains each original observation without duplicate.
- B113-04-B: Manual compatibility sync can mark the row but creates no independent evidence of inventory or journal.
