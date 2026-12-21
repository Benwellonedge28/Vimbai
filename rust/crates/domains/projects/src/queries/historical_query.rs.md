<!-- Frozen scoped paging; planned design only, no implementation claimed. -->

# Ownership

This file owns read historical project view without cursor drift.

# Does not own

This file does not own changing source snapshot.

# Invariants

Tied rows remain stably ordered and later insertion does not enter continuation; wrong scope denied.

# Integration

~~~text
Authorized frozen cut and scoped continuation
   ↓
Frozen scoped paging
   ↓
Project query API
~~~

# Scalability

Bound page work and retained token age.

# Determinism

Use stable secondary key for ties.

# Resource safety

Revalidate scope before paging.

# Errors

ScopeMismatch, ExpiredCursor.

# Serialization

Token binds cut and original ordering key.

# Testing

**Proposed; NotRun.** Insert a newer row mid-read; old rows exactly once.
