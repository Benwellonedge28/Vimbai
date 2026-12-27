# exchange.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Gains and losses on foreign money over a period.

| Rule | Where it is tested |
| --- | --- |
| Every entry of the Book is read, not only the newest 4,000 | Not tested in this file; the same reading is, by `the_reports_and_the_guard_on_an_account_see_every_entry`, on the store the app uses |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| Differences recorded before a change of the Book's money are read in the present one | No test of its own yet; the reading is tested through `ledger_book.rs` |

**Contract:** TRUST7-043 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/exchange.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve exact quote direction, dates, unit, provenance and approved rounding. Market data ownership external.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ExchangeQuoteNotApplicable cannot pick closest value date silently. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-043-A1

Qualified quote for wrong date yields no conversion. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Posted exchange gains are not assumed rate effects

### Ownership

This file owns Exact posted gain/loss projection.

### Does not own

This file does not own Rate selection, unrealized policy, fund transfer.

### Invariants

Read qualified posted exchange accounts and retain sign/side; no recalculation from quotes or pending settlement.

### Integration

~~~text
Ledger and chart
   ↓
Posted exchange gains are not assumed rate effects
   ↓
Accounting report
~~~

### Scalability

Page covered account rows.

### Determinism

Pin booked account role and owner cut.

### Resource safety

No invented rate fallback.

### Errors

CoverageIncomplete, UnknownAccountRole.

### Serialization

Account and original receipt IDs with exact Money.

### Testing

**Proposed; NotRun.** Equal exchange total with mismatched posting source fails.
