<!-- Cache-scope measure visibility; planned design only, no implementation claimed. -->

# Ownership

This file owns cache-scope measure visibility for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Withdraw metadata and aggregate count after revocation.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Cache-scope measure visibility
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure cache binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating cache-scope measure visibility.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureCacheBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Withdraw metadata and aggregate count after revocation. Verify no external send or source mutation.
