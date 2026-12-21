<!-- Explain priority ordering without consuming cash; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned advisory priority groups.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

No moving restricted amounts to satisfy forecast needs.

# Integration

~~~text
Scoped policy, eligible cover and restrictions
   ↓
Explain priority ordering without consuming cash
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available.
