# Ownership

This file owns event frequency per declared elapsed time. It is not a derivative, percentage change, FX rate or accounting ratio. Proposed, not implemented. Target is listed at line 655 of the [pinned Alerts design](../../../ALERTS-DESIGN.md).

# Does not own

This file does not own the [shared eligibility rules](aggregate_evaluation.rs.md), alert admission or delivery.

# Invariants

Use the qualified distinct event count over the exact end-minus-start duration on the window time basis. Positive denominator and complete coverage are mandatory. Use exact conversion to the requested rate unit. No observed subwindow can replace incomplete full-window coverage.

# Integration

~~~text
Qualified aggregate snapshot
   ↓
rate condition
   ↓
Like-unit comparator and occurrence owner
~~~

# Scalability

Reuse the bounded cardinality result; resolving the rate does not require holding all observations in memory.

# Determinism

Freeze event-time bounds, clock basis and duration conversion; use exact like-unit comparison before rendering.

# Resource safety

Use Common time and checked exact arithmetic; no ambient-clock fallback or zero denominator.

# Errors

NonPositiveDuration, ClockBasisMismatch, CoverageUnknown, IncompatibleRateUnit.

# Serialization

Exact event_count, elapsed_duration, duration_unit and rate_unit; missing duration is not a default.

# Testing

**NotRun.** Three distinct events in 90 verified seconds yield two events per minute. With only 45 seconds verified, the 90-second result is unknown. Zero-duration input is invalid.
