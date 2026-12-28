# foreign_currency/functional_currency.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A Book may change the money it keeps at any time. No entry is rewritten. The change is written down with its rate, new entries are in the new money, and reports turn the older ones into it while they add up.

`GET /accounting/book-currency` answers the money the Book keeps and every change. `POST` changes it: `currency`, with `exchange_rate` (what one of the old is worth in the new) or `old_units_for_one`. The settings route of `standards.rs` goes through the same code.

| Rule | Where it is tested |
| --- | --- |
| The journal is the same before and after a change, and its chain still holds | `a_book_changes_its_money_and_its_entries_stay_as_they_were` |
| A Book that holds figures needs the rate, unless a law fixed it. Without one the change is refused and nothing is written | same test; the legal rate: `the_rate_a_law_fixed_need_not_be_typed` |
| Every line of an entry is turned at one rate with every digit kept, so a trial balance still balances | same tests, and `a_year_that_saw_a_change_of_money_closes` |
| An entry taken back after a change comes to nothing, because the entry that takes it back is read in the money of the first | `a_book_changes_its_money_and_its_entries_stay_as_they_were` |
| The settings route cannot make old figures be read as new money. Until 2026-12-27 it did | `the_settings_route_does_not_read_old_figures_as_new_money` |
| Cash accounts and entries, sales and bills are turned the same way. An invoice keeps the money it was raised in | `cash_and_invoices_follow_the_books_money`. Sales and bills have no test of their own yet |
| A Book with a protected journal cannot change its money yet: its reports do not read the changes | No test yet |
| An entry that finishes something begun before a change is in the money it was begun in | `a_prepaid_month_is_used_up_in_the_money_that_was_paid` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| A change needs its rate as soon as the Book holds any asset, budget, pay run or petty cash, also when it has no entries | No test of its own yet |

All the tests are in `rust/apps/api-server/tests/money_of_the_book_http.rs`.

**How it knows which money an entry is in.** A change keeps the stamps of the last entries. What they lead back to was there before it. An entry without a stamp is older than stamps are.

**Known limits.** One rate turns every older entry, whatever its date. An entry posted at the very moment of a change may be counted on either side of it. Assets, stock values, budgets, payroll and other records with an amount and no currency are not turned; see the register.

<!-- Accounting functional currency contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed Accounting contract for `src/foreign_currency/functional_currency.rs`, listed in the pinned design. Use approved effective-dated functional currency; changes apply prospectively through an explicit transition cut. No implementation file exists at the verified revision. exchange.rs: The legacy exchange-difference view reads up to 4,000 journal records with children before its posted-status and date checks, and classifies settlement by the ExchangeSettlement source label.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability; no external dispatch, physical control, or financial effect.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Use approved effective-dated functional currency; changes apply prospectively through an explicit transition cut. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

# Integration

~~~text
Document, qualified rates and settlement observations
   ↓
Accounting functional currency contract
   ↓
Accounting FX intent or translated read view
~~~

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `foreign_currency/functional_currency`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Missing quote; wrong direction or purpose; unverified settlement application. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ExposureId, Money, RateId, RatePurpose, EffectiveCut, SettlementApplicationId`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

**Proposed; NotRun.** **Foreign Currency / NotRun.** EUR 100 initially at USD 1.10/EUR carries USD 110. Apply accepted EUR 40 at USD 1.20/EUR with no intervening remeasurement: USD 48 consideration, USD 44 carrying portion, USD 4 gain on an asset, EUR 60 and USD 66 remain. Replay does not consume residual twice. Separate synthetic fixture: Compare an explicit exact zero functional currency from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
