<!-- Pin dates of forecast coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns Ordered future time buckets.

# Does not own

This file does not own Current cash movement.

# Invariants

Do not place expected inflow before its effective scenario date.

# Integration

~~~text
Scenario calendar
   ↓
Pin dates of forecast coverage
   ↓
Forecast engine
~~~

# Scalability

Stream ordered buckets.

# Determinism

Pin horizon and time zone.

# Resource safety

Reject reversed interval.

# Errors

InvalidHorizon.

# Serialization

Start end and boundary rule.

# Testing

**Proposed; NotRun.** USD20 future remains outside current.
