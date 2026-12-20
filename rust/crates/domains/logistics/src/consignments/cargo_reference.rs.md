<!-- Scoped cargo reference carried across dispatch and arrival; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped cargo reference carried across dispatch and arrival.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Cargo ID does not certify physical acceptance.

# Integration

~~~text
Qualified logistics evidence for cargo reference
   ↓
Scoped cargo reference carried across dispatch and arrival
   ↓
Scoped consignments reader
~~~

# Scalability

Read the scoped cargo reference references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing cargo reference and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing cargo reference evidence.

# Errors

MissingCargoReferenceEvidence, ScopeMismatch.

# Serialization

Encode scoped cargo reference carried across dispatch and arrival with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Ten dispatched under cargo ref, only seven independently accepted.
