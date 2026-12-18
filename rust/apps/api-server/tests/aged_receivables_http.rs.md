# aged_receivables_http.rs design contract

**Contract:** TRUST8-017 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/aged_receivables_http.rs). Pinned source sampled (48def58410f1e93f52f81771d1cec80b71e0819e). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Compare authorized historical buckets and exact totals to independent due-date and receipt oracle.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ReceivablesReportHttpRegression if missing due date coerces default. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-017-A1

Boundary invoice counted once; unapplied credit separately observed. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Test read cut and exact coverage, not just response

[Review scope](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `48def58410f1e93f52f81771d1cec80b71e0819e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting receivables read qualification

**Typed input and preconditions:** Pinned test fixture has two invoices and receipt and verifies as-of figures and unreadable day error; synthetic cut and exact outstanding lineage..

**Required result:** Verify due date and document application at same complete cut; expected totals assert stable invoice IDs and periods.

**Failure/no-effect boundary:** Dates that cannot qualify are explicit; no inferred cut or credit omitted as zero.

**Acceptance cases (NotRun):**

- B113-06-A: Receipt recorded after selected cut does not reduce earlier due amount.
- B113-06-B: Malformed as-of input gives typed no-result, not blank customer balances.
