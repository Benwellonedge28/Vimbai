<!-- Versioned department assignment link; planned design only, no implementation claimed. -->

# Ownership

This file owns represent approved department membership by interval.

# Does not own

This file does not own transferring payroll balances.

# Invariants

Reassignment changes active department only in new interval; earlier department history stays.

# Integration

~~~text
Qualified assignment receipt and department identity
   ↓
Versioned department assignment link
   ↓
HR history
~~~

# Scalability

Index scoped intervals.

# Determinism

Pin effective date and edition.

# Resource safety

No joins by display name.

# Errors

ScopeMismatch, UnknownAssignment.

# Serialization

Keep historical and current refs distinct.

# Testing

**Proposed; NotRun.** Move worker into new department and inspect prior report unchanged.
