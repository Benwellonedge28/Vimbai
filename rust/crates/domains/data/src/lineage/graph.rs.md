<!-- Scoped lineage graph view; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped lineage graph view for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Same dataset label does not merge graphs from separate tenants.

# Integration

~~~text
Scoped data evidence owner
   ↓
Scoped lineage graph view
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed graph records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating scoped lineage graph view.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteGraphEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Same dataset label does not merge graphs from separate tenants. Verify no external send or source mutation.
