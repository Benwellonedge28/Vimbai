<!-- Line-level scope and source origin for work evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns line-level scope and source origin for work evidence.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Never equate independent line IDs by numeric totals.

# Integration

~~~text
Qualified manufacturing evidence for provenance
   ↓
Line-level scope and source origin for work evidence
   ↓
Scoped evidence reader
~~~

# Scalability

Read the scoped provenance references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing provenance and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing provenance evidence.

# Errors

MissingProvenanceEvidence, ScopeMismatch.

# Serialization

Encode line-level scope and source origin for work evidence with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Two job lines count seven but only the owner-linked line qualifies.
