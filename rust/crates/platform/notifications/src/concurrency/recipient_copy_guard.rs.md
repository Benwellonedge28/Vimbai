<!-- Notification copy mutation stays recipient-local; planned design only, no implementation claimed. -->

# Ownership

This file owns read/disposition transition for one scoped copy revision.

# Does not own

This file does not own altering siblings, notice content or retention policy.

# Invariants

A stale or other-scope copy cannot mutate inbox. Current recipient, notice scope, expected copy revision and hold status qualify update. Preserve distinct global notice and recipient state.

# Integration

~~~text
Authorized inbox action and expected copy revision
   ↓
Notification copy mutation stays recipient-local
   ↓
Recipient copy projection
~~~

# Scalability

Partition by scope and copy, no fan-out update on one read.

# Determinism

Stable copy and operation identities return same accepted disposition.

# Resource safety

Suppress other recipient metadata and honor holds.

# Errors

StaleCopy, ScopeMismatch, DispositionHeld.

# Serialization

Copy ID, expected revision and operation with state.

# Testing

**Proposed; NotRun.** First copy marked read stays independent of unread sibling; hold blocks deletion.
