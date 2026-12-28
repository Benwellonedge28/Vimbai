# fiscal/patterns/fifty_three_week.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Years of 52 or 53 whole weeks. The rule names the weekday, the month, whether the last such day or the nearest to the end of the month counts, and which period has the 53rd week.

| Rule | Where it is tested |
| --- | --- |
| A year ends where the rule says | `a_year_of_weeks_ends_where_the_rule_says` |
| Years follow each other and their periods fill them, over a hundred years | `years_of_weeks_follow_each_other_and_their_periods_fill_them` |
| A rule that makes no years is refused | `a_rule_that_makes_no_years_is_refused` |

<!-- Calendar fifty three week contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the fifty three week contract in Calendar `fiscal/patterns`. Planned Rust target: `src/fiscal/patterns/fifty_three_week.rs`. See pinned Calendar design at source line 688. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Require explicitly approved extra week placement and comparison treatment. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Approved fiscal anchor and pattern
   ↓
Calendar fifty three week contract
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

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the fifty three week result tracks its own scoped evidence; an unavailable owner result stays unresolved.
