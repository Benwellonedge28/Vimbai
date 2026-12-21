<!-- Reproduce historical scoped report; planned design only, no implementation claimed. -->

# Ownership

This file owns Historical readback or explicit gap.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

F2 cannot rewrite original F1 view.

# Integration

~~~text
Frozen manifest, input cut and covered values
   ↓
Reproduce historical scoped report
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

**Proposed; NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile.
