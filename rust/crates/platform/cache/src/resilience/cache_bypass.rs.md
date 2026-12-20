<!-- Authorized source fallback; planned design only, no implementation claimed. -->

# Ownership

This file owns routing a qualified cache-unavailable read to a supported source path.

# Does not own

This file does not own guaranteeing source availability or mutating records.

# Invariants

Fallback carries identical scope and authorization. Absence of both paths is unavailable, never zero.

# Integration

~~~text
Qualified lookup and cache availability
   ↓
Authorized source fallback
   ↓
Source loader
~~~

# Scalability

Bound fallback concurrency.

# Determinism

Pin identical source and query editions.

# Resource safety

Respect cancellation and owner permissions.

# Errors

Unavailable and FallbackDenied are not complete empty.

# Serialization

Record scoped lookup and source evidence refs.

# Testing

**Proposed; NotRun.** Disabled cache produces equivalent qualified source result or explicit unavailable.
