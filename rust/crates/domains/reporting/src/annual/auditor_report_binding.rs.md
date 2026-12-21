<!-- Auditor binding to edition; planned design only, no implementation claimed. -->

# Ownership

This file owns auditor binding to edition for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Exact approval follows R1 and does not move to edited R2.

# Integration

~~~text
Scoped reporting evidence owner
   ↓
Auditor binding to edition
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed auditor report binding records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating auditor binding to edition.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteAuditorReportBindingEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Exact approval follows R1 and does not move to edited R2. Verify no external send or source mutation.
