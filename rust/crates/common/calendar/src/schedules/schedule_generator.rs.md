# schedules/schedule_generator.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Works out the periods. They follow each other without a gap and do not move for a day of rest; only the payment moves. At most 1,200 periods.

| Rule | Where it is tested |
| --- | --- |
| Whole periods fill the contract | `whole_periods_fill_the_contract` |
| Days left over are a short or a long period at the other end | `days_left_over_are_a_short_or_a_long_period_at_the_other_end` |
| Payments move to working days and the periods stay | `payments_move_to_working_days_and_the_periods_stay` |
| A contract that cannot be is refused | `a_contract_that_cannot_be_is_refused` |

<!-- Calendar schedule generator contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the schedule generator contract in Calendar `schedules`. Planned Rust target: `src/schedules/schedule_generator.rs`. See pinned Calendar design at source line 718. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Generate resumable eligible sequence with exact ordering and frozen inputs. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Qualified date terms and conventions
   ↓
Calendar schedule generator contract
   ↓
Immutable schedule occurrences
~~~

# Scalability

No semantic limit is imposed on eligible schedules records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `schedule_ref`, `anchor`, `calendar_rev`, `convention_rev`, `occurrence_id`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the schedule generator result tracks its own scoped evidence; an unavailable owner result stays unresolved.
