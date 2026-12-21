<!-- Partial aggregate view; planned design only, no implementation claimed. -->

# Ownership

This file owns partial aggregate view for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Display clear limitations without inferring approved export or receipt.

# Integration

~~~text
Scoped analytics evidence owner
   ↓
Partial aggregate view
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed projection records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating partial aggregate view.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteProjectionEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Display clear limitations without inferring approved export or receipt. Verify no external send or source mutation.
