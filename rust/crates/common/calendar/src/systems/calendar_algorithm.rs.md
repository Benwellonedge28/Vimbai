# systems/calendar_algorithm.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a calendar has to say about its years and months, and the two conversions that follow from it.

| Rule | Where it is tested |
| --- | --- |
| Every day comes back as itself | `every_day_comes_back_as_itself` in `systems/calendar_system.rs` |

<!-- Calendar calendar algorithm contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the calendar algorithm contract in Calendar `systems`. Planned Rust target: `src/systems/calendar_algorithm.rs`. See pinned Calendar design at source line 406. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Expose pure forward/inverse contracts and bounded date coverage, not unverified algorithms. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Registered and approved calendar definitions
   ↓
Calendar calendar algorithm contract
   ↓
Variant conversion adapters
~~~

# Scalability

No semantic limit is imposed on eligible systems records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by pinned data edition, qualified instant and validated candidate offset. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded validated lookup tables and limits for decoding and traversal; return availability explicitly.

# Errors

Use typed Ambiguous / Nonexistent / UnsupportedVariant / CoverageMissing outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `system_ref`, `variant_ref`, `data_edition`, `endpoints`, `capability`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Synthetic timezone fold, gap and unavailable history (NotRun).** Use fixture Zone/Test with offset +01 to +02 at 2025-03-30 01:00Z and +02 to +01 at 2025-10-26 01:00Z. Local 2025-03-30 02:30 has no candidate. Local 2025-10-26 02:30 has exactly 00:30Z and 01:30Z; Reject yields ambiguous and named Earlier/Later selects expressly. A Gregorian-reform or leap time outside verified dataset coverage stays unsupported, not silently interpreted by system defaults. Verify the calendar algorithm result tracks its own scoped evidence; an unavailable owner result stays unresolved.
