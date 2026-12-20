<!-- Keep late events out of frozen view; planned design only, no implementation claimed. -->

# Ownership

This file owns As-of ageing snapshot.

# Does not own

This file does not own Mutating upstream AR.

# Invariants

Late known facts only in separately qualified successor; partial page remains explicit.

# Integration

~~~text
Frozen debtor book
   ↓
Keep late events out of frozen view
   ↓
Ageing consumers
~~~

# Scalability

Cursor pinned 501 items.

# Determinism

Freeze effective and read time.

# Resource safety

No latest fallback.

# Errors

SnapshotIncomplete.

# Serialization

Coverage, amounts and original cut.

# Testing

**Proposed; NotRun.** Late events produce new snapshot, not mutation.
