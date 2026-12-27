# tax.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The tax collected and paid over a period.

| Rule | Where it is tested |
| --- | --- |
| Every entry of the Book is read, not only the newest 4,000 | Not tested in this file; the same reading is, by `the_reports_and_the_guard_on_an_account_see_every_entry`, on the store the app uses |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| Tax recorded before a change of the Book's money are read in the present one | No test of its own yet; the reading is tested through `ledger_book.rs` |

**Contract:** TRUST8-031 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/tax.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Interpret qualified exact assessment under pinned accounting classification; Taxation owns applicable assessments.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxAssessmentNotQualified cannot generate finalized posting proposal. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-031-A1

Estimate with missing governing rule edition leaves unresolved classification. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Tax summary reports posted inputs only

### Ownership

This file owns Scoped tax-account projection.

### Does not own

This file does not own Current legal rate determination or submissions.

### Invariants

Read actual authorized postings through a reproducible cut. Never use a displayed tax rule to infer charges or assert settlement.

### Integration

~~~text
Chart and posted tax accounts
   ↓
Tax summary reports posted inputs only
   ↓
Authorized financial reporting
~~~

### Scalability

Page source postings with coverage.

### Determinism

Pin period/account classification.

### Resource safety

No arithmetic substitute for source provenance.

### Errors

CoverageIncomplete, AccountRoleMismatch.

### Serialization

Exact ledger layers and source receipt IDs.

### Testing

**Proposed; NotRun.** Matching tax totals from wrong accounts fail backend verification.
