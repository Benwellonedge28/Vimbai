<!-- Approved change admission; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact approved change effect on expected version.

# Does not own

This file does not own executing project work or adjusting finances.

# Invariants

Only approved current basis may transition; false target leaves both historical versions.

# Integration

~~~text
Original change approval and current owner revision
   ↓
Approved change admission
   ↓
Project record owner
~~~

# Scalability

Serialize competing writes by project.

# Determinism

Pin canonical intent and current baseline.

# Resource safety

Stale outcomes produce no business action.

# Errors

ChangeConflict, ApprovalStale.

# Serialization

Persist independent original request and result refs.

# Testing

**Proposed; NotRun.** Race baseline B before change commits and refuse change.
