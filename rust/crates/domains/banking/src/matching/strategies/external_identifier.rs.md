<!-- Preserve qualified provider row identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinct import link.

# Does not own

This file does not own Global dedup across Books.

# Invariants

Content resemblance is not nor substitutes unique scoped ID.

# Integration

~~~text
Provider rows
   ↓
Preserve qualified provider row identity
   ↓
Match comparison
~~~

# Scalability

Namespace indexes.

# Determinism

Pin provider account/revision.

# Resource safety

Prevent cross-book collision.

# Errors

IdentityMismatch.

# Serialization

Provider and Book row IDs.

# Testing

**Proposed; NotRun.** Two same-looking USD20 distinct accepted IDs.
