<!-- As-reported bitemporal records; planned design only, no implementation claimed. -->

# Ownership

This file owns lookup by applicability and separate knowledge cutoff.

# Does not own

This file does not own rewriting history or making compliance decisions.

# Invariants

Only records known by requested cutoff qualify as reported, even when a later correction applies retroactively. Preserve later corrected view with separately named vintage.

# Integration

~~~text
Versioned records and caller cutoffs
   ↓
As-reported bitemporal records
   ↓
Historical readers
~~~

# Scalability

Page scoped revisions with stable cursor.

# Determinism

Use supplied effective day and known-at cutoff, not wall clock.

# Resource safety

Retain independently qualified historical and current result refs.

# Errors

MissingAtCutoff, OverlappingQualifiedRevisions.

# Serialization

Applicability/knowledge cut and chosen edition.

# Testing

**Proposed; NotRun.** March 1 effective update known April 5 cannot alter March 31 as-reported view.
