# fiscal/fiscal_calendar.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The years of one organisation, with every change of the rule. Years before a change stay as they were.

| Rule | Where it is tested |
| --- | --- |
| A year may start on any day every month has, and every day is in exactly one year | `a_year_may_start_on_any_day_every_month_has` |
| Every day of the calendar can start a year | `every_day_of_the_calendar_can_start_a_year` |
| Two years that end in one month are named with their last day | `two_years_that_end_in_one_month_are_called_after_their_day` |
| A change leaves a short year, or makes the year before longer | `a_change_leaves_a_short_year_of_its_own`, `a_change_can_make_the_year_before_longer` |
| Two years that end in one calendar year are named with their month | `two_years_that_end_in_one_calendar_year_are_called_after_their_month_too` |
| A change that makes no sense is refused | `a_change_that_makes_no_sense_is_refused` |
| The first and last years there are | `the_first_and_last_years_there_are` |

<!-- Calendar fiscal calendar contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the fiscal calendar contract in Calendar `fiscal`. Planned Rust target: `src/fiscal/fiscal_calendar.rs`. See pinned Calendar design at source line 669. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Resolve qualified definitions and dated revisions with no default civil-year substitution. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Approved Book or institution fiscal definitions
   ↓
Calendar fiscal calendar contract
   ↓
Fiscal period resolution
~~~

# Scalability

No semantic limit is imposed on eligible fiscal records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `fiscal_ref`, `edition`, `period_key`, `start`, `end`, `coverage`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the fiscal calendar result tracks its own scoped evidence; an unavailable owner result stays unresolved.
