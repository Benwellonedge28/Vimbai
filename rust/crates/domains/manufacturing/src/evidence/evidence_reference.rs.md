<!-- Opaque evidence locator limited to authorized metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns opaque evidence locator limited to authorized metadata.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Handle only scoped administrative references, not embedded settings or procedures.

# Integration

~~~text
Qualified manufacturing evidence for evidence reference
   ↓
Opaque evidence locator limited to authorized metadata
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped evidence reference references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing evidence reference and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing evidence reference evidence.

# Errors

MissingEvidenceReferenceEvidence, ScopeMismatch.

# Serialization

Encode opaque evidence locator limited to authorized metadata with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Opaque version ref accepted while disallowed content typed out of scope.
