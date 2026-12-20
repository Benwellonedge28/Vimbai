<!-- Evidence linking successor to original work record; planned design only, no implementation claimed. -->

# Ownership

This file owns evidence linking successor to original work record.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Corrections are additive, not replacement after successful replay.

# Integration

~~~text
Qualified manufacturing evidence for correction evidence
   ↓
Evidence linking successor to original work record
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped correction evidence references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing correction evidence and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing correction evidence evidence.

# Errors

MissingCorrectionEvidenceEvidence, ScopeMismatch.

# Serialization

Encode evidence linking successor to original work record with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Change quantity under old ID and get conflict.
