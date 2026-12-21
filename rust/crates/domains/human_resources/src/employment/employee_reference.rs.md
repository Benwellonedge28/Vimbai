<!-- Exact employee reference within Book; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve approved employee identity for original employment record.

# Does not own

This file does not own merging names across Books or granting roles.

# Invariants

Identical names in different Books map to separate stable identities.

# Integration

~~~text
Qualified worker and original entity scope
   ↓
Exact employee reference within Book
   ↓
Employment record view
~~~

# Scalability

Lookup by exact scope and stable ID.

# Determinism

Pin identity version at requested historic interval.

# Resource safety

No existence disclosure outside scope.

# Errors

EmployeeScopeMismatch.

# Serialization

Serialize opaque scoped worker identity and allowed reference only.

# Testing

**Proposed; NotRun.** Same-name employees don't resolve to same record.
