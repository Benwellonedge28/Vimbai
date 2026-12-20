<!-- Separate actual limits and forecast resources; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent next-step constraints.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

100 verified minus40 committed is60, not110.

# Integration

~~~text
Verified cash, commitments and modeled inflow
   ↓
Separate actual limits and forecast resources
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
