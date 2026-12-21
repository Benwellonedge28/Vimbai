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


## Reconciled implementation contract: Receivable age-band zero is exact within the cut, not missing evidence

### Ownership

This file owns Own the source-backed aged receivables http read-evidence fixture boundary.

### Does not own

This file does not own live calls, financial outcomes, authorizations, crypto, or any production effect.

### Invariants

Pinned cut 2026-11-25 has INV-1 owed300.000000 and 56 days late under 31_60, explicit zero for 61_90. Another invoice removed by local named allocation; do not promote omission or reminder text into external cash evidence.

### Integration

~~~text
Synthetic scoped invoice and receipt history at named as_of cutoff
   ↓
Receivable age-band zero is exact within the cut, not missing evidence
   ↓
Aged receivables read models
~~~

### Scalability

Use bounded as-of queries and signal incomplete coverage independently from zero

### Determinism

Assert named invoice, exact six-place age-band values and observed date cut under fixed fixture

### Resource safety

Keep dummy customer and no outreach or payment; use only local test contract

### Errors

Known empty band, unknown coverage and invalid date are distinct

### Serialization

Preserve explicit zero string for 61_90 in known fixture and exact 31_60 string; independent evidence status must not alter legacy DTO by implication

### Testing

**Proposed; NotRun.** Verify existing numerical and text output at fixed cut, then compare incomplete synthetic ownership evidence represented as unknown rather than reporting a complete zero. NotRun
