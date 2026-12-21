<!-- Qualified active-employment read; planned design only, no implementation claimed. -->

# Ownership

This file owns project active state only after operative employment evidence.

# Does not own

This file does not own creating benefits/pay or granting access.

# Invariants

Early offer acceptance may move application but cannot establish active employment.

# Integration

~~~text
Scoped appointment proof and effective commencement receipt
   ↓
Qualified active-employment read
   ↓
HR lifecycle status
~~~

# Scalability

Page active-by-cut refs.

# Determinism

Maintain exact charter and operative time separate from acceptance date.

# Resource safety

Unauthorized observer gets no private refs.

# Errors

EmploymentNotEffective.

# Serialization

Keep provisional vs qualified status with proof kinds.

# Testing

**Proposed; NotRun.** Pre-start accepted offer is not active.
