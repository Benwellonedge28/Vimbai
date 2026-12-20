<!-- Qualified working time basis; planned design only, no implementation claimed. -->

# Ownership

This file owns apply explicit calendar time to expected duration comparison.

# Does not own

This file does not own enforcing attendance or assigning staff.

# Invariants

Uninterrupted working calendar admits A2 then B3 to time5; missing time basis cannot assume uninterrupted.

# Integration

~~~text
Calendar owner evidence and effective windows
   ↓
Qualified working time basis
   ↓
Earliest/latest schedule evaluation
~~~

# Scalability

Read only covered windows.

# Determinism

Pin timezone and working-period revision.

# Resource safety

No fabricated days/clock offsets.

# Errors

CoverageGap.

# Serialization

Persist original calendar and time-basis refs.

# Testing

**Proposed; NotRun.** Remove calendar and result stays unqualified.
