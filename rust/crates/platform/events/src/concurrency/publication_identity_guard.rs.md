<!-- Durable event and pending intent; planned design only, no implementation claimed. -->

# Ownership

This file owns guard one event record linked to at most one publication intent.

# Does not own

This file does not own performing relay or consumer mutation.

# Invariants

Lost reply restores existing record and pending dispatch; outage not failed original commit.

# Integration

~~~text
Original publication key and owner readback
   ↓
Durable event and pending intent
   ↓
Event store
~~~

# Scalability

Index original ID in authorized scope.

# Determinism

Atomic accepted intent and event lineage.

# Resource safety

Leave unknown outcome without creating second ID.

# Errors

OutcomeUnknown, DuplicateConflict.

# Serialization

Store durable record and intent references separately.

# Testing

**Proposed; NotRun.** Drop reply before relay; recover one durable event and pending intent.
