<!-- Read admitted budget independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Budget envelope separate from observed funds.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Budget approval not cash availability.

# Integration

~~~text
Scoped budget revision and availability evidence
   ↓
Read admitted budget independently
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

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110.
