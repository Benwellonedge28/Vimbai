<!-- Expose stale or unavailable source; planned design only, no implementation claimed. -->

# Ownership

This file owns Advisory freshness signal.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Stale record cannot qualify current position or trigger notification unapproved.

# Integration

~~~text
Freshness thresholds and current observation cut
   ↓
Expose stale or unavailable source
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

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity.
