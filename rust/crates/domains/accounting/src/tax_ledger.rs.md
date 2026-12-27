# tax_ledger.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What moved in the tax accounts.

| Rule | Where it is tested |
| --- | --- |
| Every entry of the Book is read, not only the newest 4,000 | Not tested in this file; the same reading is, by `the_reports_and_the_guard_on_an_account_see_every_entry`, on the store the app uses |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| Tax recorded before a change of the Book's money are read in the present one | No test of its own yet; the reading is tested through `ledger_book.rs` |

**Contract:** TRUST8-032 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/tax_ledger.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Reconcile exact source-pinned tax assessment and Ledger Core receipts, distinguish disputed, unposted and posted.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxLedgerCutIncomplete leaves no finalized aggregate. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-032-A1

Missing committed receipt cannot be counted as 0 or presumed posted. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Retain exact tax ledger movement and show unqualified metadata

### Ownership

This file owns Posted tax-account cut projection.

### Does not own

This file does not own Determining applicable law or paying authority.

### Invariants

Pinned ledger uses actual posted movement and rate only as descriptive evidence; do not calculate obligation from display rate or infer external settlement.

### Integration

~~~text
Exact posted tax-account entries
   ↓
Retain exact tax ledger movement and show unqualified metadata
   ↓
Authorized reporting
~~~

### Scalability

Page immutable journal ranges with coverage.

### Determinism

Freeze calendar and policy revision.

### Resource safety

Do not expose unapproved source.

### Errors

CoverageIncomplete, UnverifiedSettlement.

### Serialization

Opening and signed movements with journal receipt IDs.

### Testing

**Proposed; NotRun.** Same reported figure with inconsistent journal IDs fails; no runtime pass without configured backend.
