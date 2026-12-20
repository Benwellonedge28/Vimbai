<!-- As-of position assignment evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns bind confirmed role interval to exact worker identity.

# Does not own

This file does not own rewriting past history or assigning payroll.

# Invariants

Reassignment introduces new interval, original position remains for historic query.

# Integration

~~~text
Approved reassignment and initial scoped worker
   ↓
As-of position assignment evidence
   ↓
Position timeline
~~~

# Scalability

Index authorized positions by effective interval.

# Determinism

Pin old and successor revision separately.

# Resource safety

Don't merge two same-name scopes.

# Errors

PositionScopeMismatch.

# Serialization

Store distinct role periods and proof refs.

# Testing

**Proposed; NotRun.** Report former position from original period after moving.
