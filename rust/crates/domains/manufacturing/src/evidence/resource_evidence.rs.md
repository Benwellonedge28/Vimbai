<!-- Reference to qualified capacity availability, not schedule intent; planned design only, no implementation claimed. -->

# Ownership

This file owns reference to qualified capacity availability, not schedule intent.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Candidate periods cannot reserve capacity by publication.

# Integration

~~~text
Qualified manufacturing evidence for resource evidence
   ↓
Reference to qualified capacity availability, not schedule intent
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped resource evidence references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing resource evidence and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing resource evidence evidence.

# Errors

MissingResourceEvidenceEvidence, ScopeMismatch.

# Serialization

Encode reference to qualified capacity availability, not schedule intent with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Offer one slot to two competing administrative requests; at most one receipt.
