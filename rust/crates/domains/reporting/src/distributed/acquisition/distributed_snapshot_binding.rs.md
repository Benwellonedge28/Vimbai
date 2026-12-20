<!-- Multi-source coverage read; planned design only, no implementation claimed. -->

# Ownership

This file owns multi-source coverage read for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Missing one expected page among 501 blocks completeness.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Multi-source coverage read
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed distributed snapshot binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating multi-source coverage read.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteDistributedSnapshotBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Missing one expected page among 501 blocks completeness. Verify no external send or source mutation.
