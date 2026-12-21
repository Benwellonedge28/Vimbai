<!-- Shared resource window constraints; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify proposed shared access under exact window capacity.

# Does not own

This file does not own assigning exclusive custody or moving stock.

# Invariants

Conflicting exclusive operations cannot both apply; disjoint availability independently assessed.

# Integration

~~~text
Window capacity, current shared obligations and authority
   ↓
Shared resource window constraints
   ↓
Resource coordination
~~~

# Scalability

Partition into overlap windows with typed unresolved gaps.

# Determinism

Freeze exact intervals and compare approved roles.

# Resource safety

Unknown historical custody doesn't free capacity.

# Errors

ExclusiveConflict.

# Serialization

Keep current accepted and proposed shared proof independently.

# Testing

**Proposed; NotRun.** Conflict within same window blocks additional assignment.
