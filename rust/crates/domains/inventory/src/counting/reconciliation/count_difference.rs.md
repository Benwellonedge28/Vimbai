<!-- Signed difference at the count cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns signed difference at the count cutoff.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Compute observed minus expected at the same cut.

# Integration

~~~text
Qualified inventory evidence for count difference
   ↓
Signed difference at the count cutoff
   ↓
Scoped counting reader
~~~

# Scalability

Read the scoped count difference references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing count difference and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing count difference evidence.

# Errors

MissingCountDifferenceEvidence, ScopeMismatch.

# Serialization

Encode signed difference at the count cutoff with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Eight minus ten is minus two despite later movement.
