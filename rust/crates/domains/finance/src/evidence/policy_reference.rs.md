<!-- Pin policy edition to scenario review; planned design only, no implementation claimed. -->

# Ownership

This file owns Effective rule or unsupported evidence.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Cannot backfill omitted costs or silently change criteria.

# Integration

~~~text
Qualified rule edition and effective date
   ↓
Pin policy edition to scenario review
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

**Proposed; NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent.
