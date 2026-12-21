<!-- Check original issue-to-layer linkage before reconciling; planned design only, no implementation claimed. -->

# Ownership

This file owns check original issue-to-layer linkage before reconciling.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Equal prices do not match unrelated lot lineage.

# Integration

~~~text
Qualified inventory evidence for layer verification
   ↓
Check original issue-to-layer linkage before reconciling
   ↓
Scoped cost layers reader
~~~

# Scalability

Read the scoped layer verification references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing layer verification and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing layer verification evidence.

# Errors

MissingLayerVerificationEvidence, ScopeMismatch.

# Serialization

Encode check original issue-to-layer linkage before reconciling with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Different issue key blocks even if USD6 arithmetic matches.
