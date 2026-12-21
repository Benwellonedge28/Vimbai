# pos_http.rs design contract

**Contract:** TRUST11-019 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/pos_http.rs). Pinned source sampled (09c5b903c67311d5bc38a8457117fb99482303c0). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Separate local sale capture, authorized receipt and actual settlement; retain exact values.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PosOutcomeUnknown cannot reissue original sale. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-019-A1

Drop reply and resolve one sale, inventory and accounting linkage unaffected. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Verify reported takings separately from receipts

[Review scope](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `09c5b903c67311d5bc38a8457117fb99482303c0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** POS compatibility test lane

**Typed input and preconditions:** Pinned test verifies till registration/report and sales summary; typed synthetic receipt scope and candidate..

**Required result:** Preserve published shape and validate that observation summary mathematically reflects covered takings only, with no owner effect inferred.

**Failure/no-effect boundary:** Successful response does not imply booked revenue, stock decrement or processed money.

**Acceptance cases (NotRun):**

- B113-03-A: Observed sale enters takings count under its original terminal once.
- B113-03-B: Same observation without independent ledger receipt fails protected posted-sale row.


## Reconciled implementation contract: Till totals summarize reported observations only

### Ownership

This file owns Own the source-backed pos http read-evidence fixture boundary.

### Does not own

This file does not own live calls, financial outcomes, authorizations, crypto, or any production effect.

### Invariants

Pinned mixed summary has3 observations: 141.32 sales,20.25 refund,121.07 net,61.57 card, and an earlier conflict/rejected row. Measurements reflect accepted recordings and method grouping, not settled funds or ledger receipt.

### Integration

~~~text
Fixed synthetic sale100, refund20.25 and inbound cents observation4132; local Book graph
   ↓
Till totals summarize reported observations only
   ↓
POS summary consumers
~~~

### Scalability

Keep fixture finite to separate newly accepted from duplicate rejected and tie every reported count to the source row

### Determinism

Freeze original IDs, date bounds and exact source amounts; legacy numeric DTO compatibility distinct from exact evidence

### Resource safety

No external terminal, webhook delivery, payment or stock calls; inert in-memory response fixture only

### Errors

Distinguish a rejected duplicate from observed-but-unsettled takings; no totals certify posting

### Serialization

Compare existing numeric display shape and return independently typed owner outcome only if independently available

### Testing

**Proposed; NotRun.** Proposed readback test: inspect the existing 3-row legacy summary and card amount while keeping absent owner receipts and no second transaction for rejected duplicate. NotRun
