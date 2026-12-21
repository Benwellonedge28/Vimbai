<!-- Unresolved crosswalk ambiguity; planned design only, no implementation claimed. -->

# Ownership

This file owns representing competing targets and the reason selection is unqualified.

# Does not own

This file does not own picking a default or allocating amounts.

# Invariants

Keep eligible candidate identities; never copy each source amount into competing targets.

# Integration

~~~text
Pinned crosswalk observations
   ↓
Unresolved crosswalk ambiguity
   ↓
Resolution reviewer
~~~

# Scalability

Page target references using stable IDs.

# Determinism

Pin scheme and mapping revisions.

# Resource safety

Do not reveal competing targets outside scope.

# Errors

NoMapping, Ambiguous and EvidenceConflict differ.

# Serialization

Record ordered target refs, mapping edition and reason.

# Testing

**Proposed; NotRun.** One source with two targets and no weights stays ambiguous without duplicated amount.
