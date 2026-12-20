<!-- Compare original fiscal inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns Source-level variance explanation.

# Does not own

This file does not own Authorizing adjustments.

# Invariants

Match source identity and fiscal-period association, not only numeric totals.

# Integration

~~~text
Forecast and actual snapshots
   ↓
Compare original fiscal inputs
   ↓
Review
~~~

# Scalability

Page scoped facts.

# Determinism

Pin both snapshots.

# Resource safety

No rewrite of forecast.

# Errors

SourceMismatch.

# Serialization

Revision and period evidence.

# Testing

**Proposed; NotRun.** Equal USD100 in different fiscal years fails.
