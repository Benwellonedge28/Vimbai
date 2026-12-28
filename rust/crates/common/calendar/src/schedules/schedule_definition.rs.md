# schedules/schedule_definition.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a contract says about its dates: from when to when, how many months a period has, from which end they are counted, what happens to days left over, where a payment goes on a day of rest, and how many working days after or before.

<!-- Calendar schedule definition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the schedule definition contract in Calendar `schedules`. Planned Rust target: `src/schedules/schedule_definition.rs`. See pinned Calendar design at source line 716. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Version complete anchors, roll, settlement and calendar rules explicitly. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Qualified date terms and conventions
   ↓
Calendar schedule definition contract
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

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the schedule definition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
