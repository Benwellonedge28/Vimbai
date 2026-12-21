<!-- Keep original observation independent; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified link or unresolved.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

No external settlement from internal outcome.

# Integration

~~~text
Approved internal record and independently sourced settlement refs
   ↓
Keep original observation independent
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

**Proposed; NotRun.** A recorded internal movement updates a fixture's scoped accounts but its receipt response is lost. Reconcile original operation once; no bank transfer occurred and no second cash record is created.
