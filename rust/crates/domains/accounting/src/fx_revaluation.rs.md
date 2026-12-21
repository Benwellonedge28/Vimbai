# fx_revaluation.rs design contract

**Batch 070 implementation handoff reconciliation.** Period-end restatement and actual own-account currency transfer are independent; no inferred realized FX from unsupported residual or gross fee-inclusive debit. See [operation contracts](../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-031 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fx_revaluation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Propose adjustment against eligible balances, rate edition and policy; new rates or revisions require reviewed successor intent.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

RevaluationInputsStale prevents reuse of old approval. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-031-A1

Advance one balance after review; old plan makes no new posting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Tie revaluation to original rate and cut

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `52a5324e518c0c23271a96daf960485a351a7658`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting qualifies revaluation; Ledger Services owns posting.

**Typed input and preconditions:** BookScope, PeriodGeneration, DirectedPair, QuoteEvidence, LedgerCutRef, exact balances, RuleRevision and OpId.

**Required result:** Return typed NoChange with evidence or a distinct posted journal receipt containing validated lines and reference to the fixed quote and cut.

**Failure/no-effect boundary:** Missing rate, wrong direction, stale period fence or unqualified source blocks effect. Preserve pinned null-journal no-change semantics in legacy.

**Acceptance cases (NotRun):**

- B104-13-A: No-difference revaluation returns NoChange with no journal row.
- B104-13-B: Rate valid during valuation but period closes first: no posting despite computed amount.


## Batch 114 readiness rider: Do not turn period-end vendor revaluation into cash settlement

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `52a5324e518c0c23271a96daf960485a351a7658`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting measurement; ledger validates/posting owner

**Typed input and preconditions:** Qualified native exposure, prior carrying basis, cut, dated exact rate, revaluation method and bound receipt; pinned revalues with period fence and labels unrealized difference..

**Required result:** Produce separate unrealized measurement/journal result referencing retained original obligation; measured cash effect remains absent.

**Failure/no-effect boundary:** Foreign currency revaluation cannot imply payment or overwrite original invoice basis.

**Acceptance cases (NotRun):**

- B114-04-A: EUR100 originally carried USD120 revalues to USD130 on approved rate with no cash movement.
- B114-04-B: Attempt with unsupported missing quote or closed period yields no qualified effect.


## Keep prior carrying-value evidence and policy

### Ownership

This file owns Qualified unrealized revaluation intent.

### Does not own

This file does not own Settling cash or selecting a market rate.

### Invariants

Closed-month refusal and dated account evidence stay independent of conversion; same numeric amount with wrong rate source fails.

### Integration

~~~text
Scoped account snapshot and qualified rate
   ↓
Keep prior carrying-value evidence and policy
   ↓
Ledger and Accounting report
~~~

### Scalability

Page covered currency/account rows.

### Determinism

Pin closing rate and effective cut.

### Resource safety

No implicit conversion.

### Errors

RateMissing, ClosedPeriod.

### Serialization

Native and book Money, source rate and receipt.

### Testing

**Proposed; NotRun.** Configured backend compares correct totals and source IDs, not value only.
