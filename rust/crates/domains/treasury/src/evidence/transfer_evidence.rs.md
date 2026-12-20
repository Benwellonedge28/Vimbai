<!-- Represent internal proof at original identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Conserved admitted record or partial.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Missing acknowledgment does not trigger second cash record.

# Integration

~~~text
Independent leg receipts scoped to operation
   ↓
Represent internal proof at original identity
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
