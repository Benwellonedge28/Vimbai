<!-- Original saved plan revision recovery; planned design only, no implementation claimed. -->

# Ownership

This file owns resolving a lost response against durable revision evidence.

# Does not own

This file does not own saving a new revision or executing advisory actions.

# Invariants

Lookup original operation. Recover one matching committed version; unclear outcome does not imply rollback or authorize duplicate.

# Integration

~~~text
Original plan change and owner receipt
   ↓
Original saved plan revision recovery
   ↓
Restart or version reader
~~~

# Scalability

Lookup by scoped operation with bounded retry.

# Determinism

Pin expected plan and exact input revision.

# Resource safety

Never retry an effect from a status lookup.

# Errors

UnknownOutcome and ConflictingRevision differ from replay.

# Serialization

Store original operation and owner-confirmed revision separately.

# Testing

**Proposed; NotRun.** Lose reply after saved plan revision; resume returns the same ID without duplicate.
