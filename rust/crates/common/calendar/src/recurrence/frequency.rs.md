# recurrence/frequency.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Every so many days; every so many weeks on chosen weekdays; every so many months on the day it began, where a quarter is 3 and a year 12; or a weekday of the month, such as the last Friday. Each one is counted from the first and never from the one before.

| Rule | Where it is tested |
| --- | --- |
| The 31st comes back after a short month | `the_31st_comes_back_after_a_short_month` in `recurrence/recurrence_rule.rs` |
| Weeks come back on the chosen days | `weeks_come_back_on_the_days_that_were_chosen` in `recurrence/recurrence_rule.rs` |
| A weekday of the month, and every so many days | `a_weekday_of_the_month_and_every_so_many_days` in `recurrence/recurrence_rule.rs` |

<!-- Calendar frequency contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the frequency contract in Calendar `recurrence`. Planned Rust target: `src/recurrence/frequency.rs`. See pinned Calendar design at source line 702. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require explicit unit, grouping and calendar semantics. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Declared recurrence and anchor rules
   ↓
Calendar frequency contract
   ↓
Calendar occurrence iterator
~~~

# Scalability

No semantic limit is imposed on eligible recurrence records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `rule_ref`, `anchor`, `sequence`, `exception_scope`, `cutoff`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the frequency result tracks its own scoped evidence; an unavailable owner result stays unresolved.
