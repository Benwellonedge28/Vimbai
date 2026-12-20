<!-- Accountability role not implied grant; planned design only, no implementation claimed. -->

# Ownership

This file owns record assignment of responsibility scope.

# Does not own

This file does not own granting Security or payroll permissions.

# Invariants

Functional role and temporary approval have distinct authority. Appointment doesn't grant unscoped permission.

# Integration

~~~text
Department membership and responsibility scope
   ↓
Accountability role not implied grant
   ↓
Governance view
~~~

# Scalability

Page active Scope/actor pairs.

# Determinism

Pin role and effective appointment edition.

# Resource safety

No grant creation from assignment.

# Errors

RoleAuthorityUnverified.

# Serialization

Keep role and separate approval purpose refs.

# Testing

**Proposed; NotRun.** New manager may still be denied payroll permission.
