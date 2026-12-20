<!-- Owner-qualified evidence lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns owner-qualified evidence lookup for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Two equal journal amounts in different entity scopes do not reconcile.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Owner-qualified evidence lookup
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed audit binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating owner-qualified evidence lookup.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteAuditBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Two equal journal amounts in different entity scopes do not reconcile. Verify no external send or source mutation.
