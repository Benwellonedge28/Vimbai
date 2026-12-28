# fiscal/resolution/comparative_period.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The same period a year earlier, or nothing when either year is short or long.

| Rule | Where it is tested |
| --- | --- |
| A short year is compared with nothing | `a_short_year_is_compared_with_nothing` |

<!-- Calendar comparative period contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the comparative period contract in Calendar `fiscal/resolution`. Planned Rust target: `src/fiscal/resolution/comparative_period.rs`. See pinned Calendar design at source line 696. This target is not implemented at the pin.

# Does not own

This file does not own Accounting-period closure, financial policy, access grants, or legal determinations. Calendar provides temporal primitives and qualified data to reusable ports; consumers own their business interpretation; no policy approval, external dispatch, physical control, or financial effect.

# Invariants

Match approved equivalent mapping, flag incomparable length or missing context. Inputs must identify applicable scope, temporal basis and dataset edition. Keep civil time, elapsed duration, an instant, effective time, publication time and recorded time distinct.

# Integration

~~~text
Pinned fiscal schedule and date cutoff
   ↓
Calendar comparative period contract
   ↓
Covered period and comparisons
~~~

# Scalability

No semantic limit is imposed on eligible fiscal/resolution records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by unadjusted date, declared ordinal and stable role ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Stream from stable checkpoint with bounded lookahead; reject invalid progression and retain role links.

# Errors

Use typed InvalidRule / CoverageMissing / UnsupportedStub / CursorInvalid outcomes. Report a precise unresolved state; unknown is not UTC, the epoch or a working day.

# Serialization

Version boundary fields `fiscal_ref`, `edition`, `date`, `period_ref`, `comparability`. Store exact signed temporal coordinates, declared basis and data/precision metadata. Preserve absent, ambiguous, nonexistent and unsupported distinctly.

# Testing

**Proposed; NotRun.** **Causal recurrence and fiscal/schedule distinctions (NotRun).** Fiscal year fixture defines approved 4-4-5 repeated blocks and attaches 53rd week to last fiscal period via versioned policy. Separate early/late stubs from displayed adjusted dates. Two consecutive nominal dates can share one adjusted date under declared rule and must retain separate IDs. With explicit recurrence exclusion and finite endpoint, full and paged expansion must yield exactly the same ordered IDs. Verify the comparative period result tracks its own scoped evidence; an unavailable owner result stays unresolved.
