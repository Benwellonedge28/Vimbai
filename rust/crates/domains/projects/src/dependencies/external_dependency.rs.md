<!-- Unavailable external predecessor; planned design only, no implementation claimed. -->

# Ownership

This file owns track external condition with explicit unresolved status.

# Does not own

This file does not own granting cross-project access.

# Invariants

Hidden predecessor cannot be exposed or erased into no dependencies.

# Integration

~~~text
Scoped local dependency and optional authorized remote proof
   ↓
Unavailable external predecessor
   ↓
Schedule guard
~~~

# Scalability

Lookup exact authorized dependency refs.

# Determinism

Pin edge revision and owner kind.

# Resource safety

No existence leaks beyond delegated context.

# Errors

PredecessorUnresolved.

# Serialization

Keep opaque optional reference and qualification.

# Testing

**Proposed; NotRun.** Remove visibility; dependent stays unresolved without leaking ID.
