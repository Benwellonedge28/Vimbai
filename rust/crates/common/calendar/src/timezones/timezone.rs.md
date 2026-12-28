# timezones/timezone.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One zone by any of its names, in small or capital letters. It answers how many seconds its clocks are ahead at a moment, the day and the time there, and the first moment of a day.

| Rule | Where it is tested |
| --- | --- |
| One moment is another day in another place | `one_moment_is_another_day_in_another_place` |
| Summer time begins and ends when the rules say, and before there was standard time a town had its own | `summer_time_begins_and_ends_when_the_rules_say` |
| A day starts at midnight, unless the clocks jump over it. A day that a place left out starts when the next one does | `a_day_starts_at_midnight_unless_the_clocks_jump_over_it` |
| An old name still works, and the end of the year 9999 is the end | `a_zone_is_found_by_any_of_its_names` |

<!-- Calendar timezone contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the timezone contract in Calendar `timezones`. Planned Rust target: `src/timezones/timezone.rs`. See pinned Calendar design at source line 535. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Use scoped stable zone identifier and exact data edition. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Authorized zone registry and civil timestamp
   ↓
Calendar timezone contract
   ↓
Zoned instant candidates
~~~

# Scalability

No semantic limit is imposed on eligible timezones records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `zone_ref`, `zone_edition`, `local_time`, `offset`, `disambiguation`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Synthetic timezone fold, gap and unavailable history (NotRun).** Use fixture Zone/Test with offset +01 to +02 at 2025-03-30 01:00Z and +02 to +01 at 2025-10-26 01:00Z. Local 2025-03-30 02:30 has no candidate. Local 2025-10-26 02:30 has exactly 00:30Z and 01:30Z; Reject yields ambiguous and named Earlier/Later selects expressly. A Gregorian-reform or leap time outside verified dataset coverage stays unsupported, not silently interpreted by system defaults. Verify the timezone result tracks its own scoped evidence; an unavailable owner result stays unresolved.
