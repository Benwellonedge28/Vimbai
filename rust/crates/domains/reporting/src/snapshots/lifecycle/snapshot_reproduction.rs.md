<!-- Reproducing the original snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstructing previously frozen owner inputs at the original cutoff.

# Does not own

This file does not own source repair or issuing a new report.

# Invariants

Later source repairs cannot modify issued evidence. Missing original evidence blocks a verified reproduction.

# Integration

~~~text
Historical snapshot manifest
   ↓
Reproducing the original snapshot
   ↓
Report reviewer
~~~

# Scalability

Stream with consistent checkpoints.

# Determinism

Pin source refs and revisions.

# Resource safety

Return incomplete instead of reading mutable substitutes.

# Errors

OriginalEvidenceUnavailable and SnapshotMismatch differ.

# Serialization

Store input refs, coverage watermark and verification state.

# Testing

**Proposed; NotRun.** When sequence 9 precedes 8, current version remains incomplete; later repair does not edit previous issued snapshot.
