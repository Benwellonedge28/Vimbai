<!-- Semantic migration comparisons; planned design only, no implementation claimed. -->

# Ownership

This file owns pre-cutover comparison of staged IDs and relationships.

# Does not own

This file does not own executing cutover or updating original records.

# Invariants

Counts and digests cannot excuse wrong owner or referenced record.

# Integration

~~~text
Frozen original and staged manifests
   ↓
Semantic migration comparisons
   ↓
Cutover gate
~~~

# Scalability

Stream ordered ID comparisons.

# Determinism

Pin mapping and snapshot editions.

# Resource safety

Never write original during staged verification.

# Errors

TargetScopeMismatch and MissingReferenceMapping differ.

# Serialization

Store original and candidate IDs, respective scopes and outcome.

# Testing

**Proposed; NotRun.** An equal-count checksum-valid migration with one wrong tenant link blocks cutover.
