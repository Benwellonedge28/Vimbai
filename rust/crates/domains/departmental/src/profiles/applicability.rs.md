<!-- Administrative profile applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate profile choice without changing scope.

# Does not own

This file does not own creating grants or changing legal ownership.

# Invariants

Small-org to enterprise preserves IDs, Book history and prior HR rights; similar profiles never identify legal entity.

# Integration

~~~text
Book and department identity plus declared profile edition
   ↓
Administrative profile applicability
   ↓
Departmental configuration
~~~

# Scalability

Evaluate profile per scoped unit.

# Determinism

Freeze applicability rules and old references.

# Resource safety

No finance or permission modifications from profile change.

# Errors

ProfileUnsupported, ScopeMismatch.

# Serialization

Keep previous and current profile refs and exact identity.

# Testing

**Proposed; NotRun.** Switch profile and confirm unauthorized attempt remains denied.
