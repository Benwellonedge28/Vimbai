<!-- Duplicate observation versus changed intent; planned design only, no implementation claimed. -->

# Ownership

This file owns classify scoped exact event replay.

# Does not own

This file does not own replaying approved correction.

# Invariants

Identical original ID/digest collapses repeats; changed time under same ID conflicts.

# Integration

~~~text
Original scoped observation and new payload
   ↓
Duplicate observation versus changed intent
   ↓
Attendance intake
~~~

# Scalability

Dedup stable original event keys.

# Determinism

Canonical digest over evidence fields.

# Resource safety

Revoked offline identities can't submit effect.

# Errors

IntentConflict, RevokedAuthority.

# Serialization

Retain original refs and matching digest evidence.

# Testing

**Proposed; NotRun.** Repeat confirmed event; scalar time count unchanged.
