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


## Reconciled implementation contract: POS HTTP receipt proof: a synced marker does not attest the supplied journal

### Ownership

This file owns Own the offline isolated HTTP fixture that checks compatibility of POS taking state through the published route and its readback.

### Does not own

This file does not own actual journal posting, payment settlement, stock allocation, or any live POS connection.

### Invariants

The existing test name mentions Ledger but its assertions verify only synced state and journal_posted false. The request supplies a fabricated journal_entry_id and current handler writes null. In the proposed extension assert response AND persisted readback retain null journal identity, unchanged exact taking amount, and no independent Ledger receipt; a local sync status may not serve as proof of a journal.

### Integration

~~~text
Synthetic MemoryGraph taking with device, transaction ID and supplied journal display string
   ↓
POS HTTP receipt proof: a synced marker does not attest the supplied journal
   ↓
Protected compatibility test consumers and future owner-proof verification
~~~

### Scalability

Use one fixed Book and two exact taking IDs instead of generating or connecting to a real terminal

### Determinism

Use fixed dates and decimal text; compare direct and subsequently read JSON fields under identical graph state

### Resource safety

Use isolated MemoryGraph and inert dummy identifiers; no network, payment driver, or external POS call

### Errors

A null journal is no evidence, not merely an unknown format; HTTP 200 does not qualify owner proof

### Serialization

Do not change legacy fixture JSON encoding; compare exact JSON null to absence/error and check persisted taking amount from original row

### Testing

**Proposed; NotRun.** Under archived CSX11 and CSX12, call existing fixture handler with je-99, assert both synced acknowledgement and persisted null journal id, and prove no qualified owner outcome was minted.
