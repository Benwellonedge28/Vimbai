<!-- Budget cursor resource profile; planned design only, no implementation claimed. -->

# Ownership

This file owns bounded pages and incomplete coverage status.

# Does not own

This file does not own changing approved scope or writing budget entries.

# Invariants

A size limit controls page size, not total allowed output. Cancellation returns explicit incomplete coverage anchored to snapshot.

# Integration

~~~text
Approved execution profile and query snapshot
   ↓
Budget cursor resource profile
   ↓
Budget listing and exports
~~~

# Scalability

Stream with stable cursor across requested scope.

# Determinism

Cursor pins scope, order and snapshot revision.

# Resource safety

Bound bytes before processing; stop cleanly on cancellation.

# Errors

CancelledIncomplete, SnapshotMismatch.

# Serialization

Serialize coverage enum and next cursor separately from count.

# Testing

**Proposed; NotRun.** 501 matching rows across two pages retain total501; cancelled read is incomplete.
