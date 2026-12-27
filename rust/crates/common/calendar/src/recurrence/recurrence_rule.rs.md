# recurrence/recurrence_rule.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A first day, how often, and an end: never, on a day, or after so many. Days can be left out or added. It is asked for the next one or for those in some days, at most 10,000 at once. Moving a day of rest is done afterwards, so two that move to one day stay two.

| Rule | Where it is tested |
| --- | --- |
| A day can be left out or added. One that is left out still counts as one of so many | `a_day_can_be_left_out_or_added` |
| It stops at the last year there is | `it_stops_at_the_last_year_there_is` |

<!-- Calendar recurrence rule contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recurrence rule contract in Calendar `recurrence`. Planned Rust target: `src/recurrence/recurrence_rule.rs`. See pinned Calendar design at source line 701. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Version rule grammar and reject unsupported or contradictory combinations. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Declared recurrence and anchor rules
   ↓
Calendar recurrence rule contract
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

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the recurrence rule result tracks its own scoped evidence; an unavailable owner result stays unresolved.
