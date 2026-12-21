<!-- Frozen tracking cut identity; planned design only, no implementation claimed. -->

# Ownership

This file owns bind projection to exact owner snapshot.

# Does not own

This file does not own activating restored writes.

# Invariants

Coverage for 501 records needs a fixed authorized snapshot; missing pages mean incomplete coverage.

# Integration

~~~text
Versioned source cuts and cursor receipt
   ↓
Frozen tracking cut identity
   ↓
Scoped history
~~~

# Scalability

Page by stable keys under fixed witness.

# Determinism

Pin owner epoch and cutoff.

# Resource safety

No promotion of stale data to current.

# Errors

SnapshotUnavailable, CursorMismatch.

# Serialization

Preserve read watermark and immutable source IDs.

# Testing

**Proposed; NotRun.** Show stale position with missing pages as partial.
