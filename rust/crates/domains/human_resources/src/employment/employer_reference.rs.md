<!-- Bind employment to exact employer scope; planned design only, no implementation claimed. -->

# Ownership

This file owns validate historical employer reference without alias matching.

# Does not own

This file does not own reassigning obligations or moving financial records.

# Invariants

An employment reassignment keeps prior link historical; same employer label in other entity never merges.

# Integration

~~~text
Approved original employer and assignment receipt
   ↓
Bind employment to exact employer scope
   ↓
Employment read boundary
~~~

# Scalability

Page scoped employer refs under allowed grants.

# Determinism

Freeze applicable employer/Book revision.

# Resource safety

Block copy across entity scopes without authorization.

# Errors

EmployerScopeMismatch.

# Serialization

Preserve old/new scope refs and effective interval.

# Testing

**Proposed; NotRun.** Reassignment keeps prior employer evidence and other Book separate.
