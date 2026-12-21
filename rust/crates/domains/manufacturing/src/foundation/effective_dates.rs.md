<!-- Time-cut administration; planned design only, no implementation claimed. -->

# Ownership

This file owns typed effective windows for administrative plans.

# Does not own

This file does not own calendar library or equipment control.

# Invariants

Intervals are half-open under approved calendar policy.

# Integration

~~~text
Scheduling candidate
   ↓
Time-cut administration
   ↓
Planning authorizer
~~~

# Scalability

Use indexed interval range lookup.

# Determinism

Pin timezone, calendar version and interval bounds.

# Resource safety

Uncertain window blocks schedule certification.

# Errors

AmbiguousCut, InvalidInterval.

# Serialization

Store observed and effective instants separately.

# Testing

**Proposed; NotRun.** Adjacent [08,09) and [09,10) do not overlap.
