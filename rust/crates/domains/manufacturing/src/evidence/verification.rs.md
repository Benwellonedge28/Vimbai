<!-- Validation of current scope and version of evidence references; planned design only, no implementation claimed. -->

# Ownership

This file owns validation of current scope and version of evidence references.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Expired evidence cannot grant current administrative release.

# Integration

~~~text
Qualified manufacturing evidence for verification
   ↓
Validation of current scope and version of evidence references
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped verification references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing verification and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing verification evidence.

# Errors

MissingVerificationEvidence, ScopeMismatch.

# Serialization

Encode validation of current scope and version of evidence references with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Valid historical ref with incompatible new scope remains blocked.
