<!-- Project time proof exact assignment; planned design only, no implementation claimed. -->

# Ownership

This file owns bind cross-domain approved-time references.

# Does not own

This file does not own authorizing project work or modifying Payroll.

# Invariants

An HR approval for W1/A1 cannot qualify identical hours attached to A2.

# Integration

~~~text
Qualified time receipt and Project assignment reference
   ↓
Project time proof exact assignment
   ↓
Project accounting evidence viewer
~~~

# Scalability

Page by authorized project scope.

# Determinism

Pin worker, assignment, date and approval revision.

# Resource safety

Do not expose unrelated HR records.

# Errors

AssignmentMismatch and ScopeUnavailable.

# Serialization

Carry exact hours with scoped reference only.

# Testing

**Proposed; NotRun.** Replace A1 with A2; same aggregate still unresolved.
