<!-- Observed and recorded timestamps for custody facts; planned design only, no implementation claimed. -->

# Ownership

This file owns observed and recorded timestamps for custody facts.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Old observation should not render current delivery certified.

# Integration

~~~text
Qualified logistics evidence for timestamp evidence
   ↓
Observed and recorded timestamps for custody facts
   ↓
Scoped custody reader
~~~

# Scalability

Read the scoped timestamp evidence references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing timestamp evidence and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing timestamp evidence evidence.

# Errors

MissingTimestampEvidenceEvidence, ScopeMismatch.

# Serialization

Encode observed and recorded timestamps for custody facts with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Read 501 at frozen cut and flag stale location independently.
