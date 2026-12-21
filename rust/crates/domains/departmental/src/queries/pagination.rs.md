<!-- Stable authorized recovery cursor; planned design only, no implementation claimed. -->

# Ownership

This file owns resume read under original cut and live grant.

# Does not own

This file does not own creating effects or altering snapshots.

# Invariants

Revoked reader loses resumed pageable access but saved snapshot unchanged.

# Integration

~~~text
Original scoped cursor, checkpoint and current authorization
   ↓
Stable authorized recovery cursor
   ↓
Historical pagination
~~~

# Scalability

Bound page and authorize before counters.

# Determinism

Pin watermark and stable tie-break.

# Resource safety

No leakage of protected names/counts.

# Errors

CursorRevoked, SnapshotUnavailable.

# Serialization

Bind opaque token to original scope and view version.

# Testing

**Proposed; NotRun.** Revoke mid-page series and deny further output.
