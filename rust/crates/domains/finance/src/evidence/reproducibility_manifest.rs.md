<!-- Reproduce original plan revision; planned design only, no implementation claimed. -->

# Ownership

This file owns Stable replay witness or missing evidence.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Rebuild does not create a new saved revision.

# Integration

~~~text
Data versions, outcome and exact original op
   ↓
Reproduce original plan revision
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate.
