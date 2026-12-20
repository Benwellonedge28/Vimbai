<!-- Scope stable ownership subjects; planned design only, no implementation claimed. -->

# Ownership

This file owns typed references to owner entity.

# Does not own

This file does not own identity enrollment or Book membership.

# Invariants

Subject identifiers are stable across profile display changes and separate by issuer

# Integration

~~~text
Identity and external registry refs
   ↓
Scope stable ownership subjects
   ↓
Ownership register
~~~

# Scalability

Use scoped subject indexes and alias pages

# Determinism

Resolve typed original ID first

# Resource safety

Do not disclose foreign owner metadata in errors

# Errors

SubjectScopeMismatch

# Serialization

SubjectRef, issuer scope and profile revision

# Testing

**Proposed; NotRun.** Two owners with same names retain distinct registered subjects.
