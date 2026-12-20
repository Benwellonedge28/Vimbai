<!-- Catalogue contract: amendment; planned design only, no implementation claimed. -->

# Ownership

This file owns Publish catalogue successor version.

# Does not own

This file does not own Grants and stock.

# Invariants

Qualified edition mutation applies once only

# Integration

~~~text
Owner amendment intent and revision
   ↓
Catalogue contract: amendment
   ↓
Catalogue views and outbox
~~~

# Scalability

Atomic scoped revision write

# Determinism

Original-op lookup and effective revision

# Resource safety

Recheck current access before commit

# Errors

Stale and conflicting replay distinct

# Serialization

Operation ID, digest and new revision

# Testing

**Proposed; NotRun.** Duplicate event never creates a second publication
