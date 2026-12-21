<!-- Qualified issue and consumption evidence references; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified issue and consumption evidence references.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Do not treat approved quantity as issued or consumed.

# Integration

~~~text
Qualified manufacturing evidence for material evidence
   ↓
Qualified issue and consumption evidence references
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped material evidence references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing material evidence and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing material evidence evidence.

# Errors

MissingMaterialEvidenceEvidence, ScopeMismatch.

# Serialization

Encode qualified issue and consumption evidence references with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** 12 approved shows ten issued and eight consumed.
