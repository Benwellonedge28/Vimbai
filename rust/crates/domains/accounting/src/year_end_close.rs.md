# year_end_close.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Closing a year.

| Rule | Where it is tested |
| --- | --- |
| A year already closed is found however many closings there are | Not tested in this file; the reading itself is tested in the database part |
| The year is the financial year of the Book, all of its months have to be closed, and the closing entry is dated the day after it | `a_year_from_july_to_june_is_traded_closed_and_reported` in `rust/apps/api-server/tests/financial_year_http.rs` |
| Closing a year changes nothing in the next year's profit | `closing_a_year_takes_nothing_off_the_next_years_sales` |
| Neither does taking the closing back | `taking_back_the_closing_of_a_year_is_not_trading_either` |
| A year that saw a change of money closes in the present money, to six places, and the profit takes the remainder | `a_year_that_saw_a_change_of_money_closes` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST6-039 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/year_end_close.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin Book, policy, reporting cut, period generation and effect receipts before transitioning close status.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CloseOutcomeUnresolved requires original posting lookup. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-039-A1

Crash after closing journals commit and before response: no duplicate and no premature close. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 104 readiness rider: Close one verified fiscal cut

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `647de253e1163580812aed6d39754cbb8cb97703`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting qualifies year-end decision; Ledger Services commits validated effects.

**Typed input and preconditions:** FiscalYearId, fiscal calendar, MonthFenceVector, LedgerCut, ChartRevision, retained-earnings account, target posting date and OpId.

**Required result:** Commit one closure at the declared aligned month vector; verify freshness in commit. Historical original remains traceable if authorities later mark it NeedsReview.

**Failure/no-effect boundary:** Unknown classification, stale month vector or closed target posting period leaves no partial new result. Pinned monthly validation does not prove one consistent cut.

**Acceptance cases (NotRun):**

- B104-10-A: Reopen one month after planning invalidates prior candidate at commit.
- B104-10-B: Reopening after year close yields a historical receipt and review requirement, not automatic repost or erasure.


## Batch 105 readiness rider: Retain actual journal date and transfer basis

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `647de253e1163580812aed6d39754cbb8cb97703`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting owns annual close; Ledger Services owns posting evidence.

**Typed input and preconditions:** FiscalYear, original closed-month vector, prior cut, closed journal/digest, accounting date and retained earnings mapping..

**Required result:** Verify source transfer and cutoff inclusivity, preserving the journal at its real effective date. Keep provisionals out of posted close evidence.

**Failure/no-effect boundary:** Do not rewrite January effective posting into December or replay end-of-year transfer as migration.

**Acceptance cases (NotRun):**

- B105-13-A: December31 snapshot remains distinct from a January1 effective close journal.
- B105-13-B: A pre-migration close certificate and same net profit cannot hide lost retained-earnings legs.


## Year-end close ties to verified next-opening evidence

### Ownership

This file owns close preparation and qualified recognition of transfer and opening lineage.

### Does not own

This file does not own creating a receipt independently, closing unapproved periods or overwriting prior years.

### Invariants

Keep existing year-end checks and resolver. Qualified close binds complete posting cut and approved closed-period set, then records one scoped effect and preserves a separately reconciled next-opening mapping. Close posting and opening reconciliation are distinguishable; an unknown response is not an unposted year.

### Integration

~~~text
Qualified full-year ledger cut and approved close intent
   ↓
Year-end close ties to verified next-opening evidence
   ↓
Financial statements and carry-forward verification
~~~

### Scalability

Traverse eligible posted accounts at frozen cut and validate coverage before close.

### Determinism

Pin exact fiscal year, approved periods, original close identity and opening references; reject changed cut.

### Resource safety

Resolve matching receipt before retry; preserve old cut and fail closed on stale approved evidence.

### Errors

CloseInputIncomplete, CloseEffectUnknown, OpeningReconciliationPending.

### Serialization

Year, close operation, policy/ledger cut, scoped carrying amounts and posting/opening receipts.

### Testing

**Proposed; NotRun.** USD 1000 income less USD 300 costs transfers USD 700 only once despite lost reply; opening status stays pending until linked evidence passes.
