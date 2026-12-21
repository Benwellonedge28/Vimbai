<!-- Dated alias resolver; planned design only, no implementation claimed. -->

# Ownership

This file owns match historical alias only within scoped effective history.

# Does not own

This file does not own merging entities or modifying access.

# Invariants

Old department name remains resolvable at recorded interval under stable ID; equal code another entity separate.

# Integration

~~~text
Qualified registry and versioned alias intervals
   ↓
Dated alias resolver
   ↓
Department history queries
~~~

# Scalability

Index scoped aliases with bounded matches.

# Determinism

Use exact dates and design alias ownership.

# Resource safety

No existence disclosure under denied scope.

# Errors

AmbiguousAlias, ScopeDenied.

# Serialization

Return stable ID with authorized old alias period.

# Testing

**Proposed; NotRun.** Rename, query old date; original canonical identity unchanged.
