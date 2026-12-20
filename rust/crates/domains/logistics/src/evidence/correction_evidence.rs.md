<!-- Administrative succession of incident and return evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative succession of incident and return evidence.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Return adjusts its own accepted receipt, not original shipment or refund.

# Integration

~~~text
Qualified logistics evidence for correction evidence
   ↓
Administrative succession of incident and return evidence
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

Encode administrative succession of incident and return evidence with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Open missing-carton case independently; accepted return does not issue refund.
