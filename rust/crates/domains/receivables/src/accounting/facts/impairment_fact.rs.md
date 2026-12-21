<!-- Separate allowance from collection; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified allowance fact.

# Does not own

This file does not own Writing off or marking paid.

# Invariants

Retain gross and allowance separately and use qualified policy evidence.

# Integration

~~~text
Approved impairment amount
   ↓
Separate allowance from collection
   ↓
Accounting
~~~

# Scalability

Page snapshots.

# Determinism

Pin carrying basis.

# Resource safety

No receipt inference.

# Errors

AllowanceUnqualified.

# Serialization

Gross, allowance and approval IDs.

# Testing

**Proposed; NotRun.** Gross100 allowance20 are not received20.
