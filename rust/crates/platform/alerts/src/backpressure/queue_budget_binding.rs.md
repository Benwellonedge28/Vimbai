<!-- Alert queue budget preserves resumable occurrence coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped queue resource admission and durable pause.

# Does not own

This file does not own setting semantic limit or confirming downstream delivery.

# Invariants

Configured budget stops at durable boundary and retains undispatched occurrence identities. Deferral is neither failure nor resolution. Scoped competing claims do not lose or double-process work.

# Integration

~~~text
Pending authorized occurrences and budget policy
   ↓
Alert queue budget preserves resumable occurrence coverage
   ↓
Alert runner
~~~

# Scalability

Page work without business count ceiling.

# Determinism

Freeze policy revision, order and checkpoint.

# Resource safety

Release local claims once; resume with current scope.

# Errors

BudgetDeferred, ClaimConflict, ScopeMismatch.

# Serialization

Cursor, scope/budget edition and claim disposition.

# Testing

**Proposed; NotRun.** 501 queued: pause at budget, resume original eligible items with no loss or duplicates.
