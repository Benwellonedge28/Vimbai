<!-- Versioned calculation evidence handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned calculation evidence handoff for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Do not recompute an exact canonical amount from locale presentation.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Versioned calculation evidence handoff
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed calculation binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating versioned calculation evidence handoff.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteCalculationBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Do not recompute an exact canonical amount from locale presentation. Verify no external send or source mutation.
