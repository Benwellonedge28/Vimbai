# fiscal/patterns/offset_year.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Twelve months from the same day every year, which may be any day of the month. In a month without that day it is the last day of the month. A period runs from that day of one month to the day before it in the next.

| Rule | Where it is tested |
| --- | --- |
| A year from 1 July, 1 March and 6 April | `a_year_may_start_on_any_day_every_month_has` in `fiscal/fiscal_calendar.rs` |
| A year may start on a day some months do not have, and on every day of the calendar | `a_year_may_start_on_a_day_some_months_do_not_have`, `every_day_of_the_calendar_can_start_a_year` in `fiscal/fiscal_calendar.rs` |

<!-- Calendar offset year contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the offset year contract in Calendar `fiscal/patterns`. Planned Rust target: `src/fiscal/patterns/offset_year.rs`. See pinned Calendar design at source line 683. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Treat starting month/date as explicit, with approved edge handling and naming. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Approved fiscal anchor and pattern
   ↓
Calendar offset year contract
   ↓
Fiscal period sequence
~~~

# Scalability

No semantic limit is imposed on eligible fiscal/patterns records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `pattern_ref`, `edition`, `anchor`, `weeks`, `extra_period_policy`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the offset year result tracks its own scoped evidence; an unavailable owner result stays unresolved.
