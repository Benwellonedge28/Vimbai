<!-- Measure and source currency selection; planned design only, no implementation claimed. -->

# Ownership

This file owns measure and source currency selection for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

USD100 and EUR100 remain a basket unless explicit qualified conversion selected.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Measure and source currency selection
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed measure selection records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating measure and source currency selection.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteMeasureSelectionEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: USD100 and EUR100 remain a basket unless explicit qualified conversion selected. Verify no external send or source mutation.
