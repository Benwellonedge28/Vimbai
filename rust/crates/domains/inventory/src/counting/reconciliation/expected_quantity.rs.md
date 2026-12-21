<!-- Original expected position at frozen cut; planned design only, no implementation claimed. -->

# Ownership

This file owns original expected position at frozen cut.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Post-cut receipt cannot alter frozen expectation.

# Integration

~~~text
Qualified inventory evidence for expected quantity
   ↓
Original expected position at frozen cut
   ↓
Scoped counting reader
~~~

# Scalability

Read the scoped expected quantity references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing expected quantity and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing expected quantity evidence.

# Errors

MissingExpectedQuantityEvidence, ScopeMismatch.

# Serialization

Encode original expected position at frozen cut with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Expected10 remains10 after receipt of three.
