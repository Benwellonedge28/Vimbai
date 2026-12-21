<!-- Count lifecycle read status; planned design only, no implementation claimed. -->

# Ownership

This file owns count lifecycle read status.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Pending variance is not a committed correction.

# Integration

~~~text
Qualified inventory evidence for count status
   ↓
Count lifecycle read status
   ↓
Scoped queries reader
~~~

# Scalability

Read the scoped count status references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing count status and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing count status evidence.

# Errors

MissingCountStatusEvidence, ScopeMismatch.

# Serialization

Encode count lifecycle read status with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Show reviewed eight and unapplied minus two separately.
