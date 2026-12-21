<!-- Evidence-qualified query outcomes; planned design only, no implementation claimed. -->

# Ownership

This file owns typed execution and coverage state for dataset query results.

# Does not own

This file does not own source writes or metric arithmetic.

# Invariants

NotRun, CompleteEmpty, Partial and verified observed zero are distinct.

# Integration

~~~text
Qualified execution and coverage
   ↓
Evidence-qualified query outcomes
   ↓
Query reader
~~~

# Scalability

Page stable results without a fixed record ceiling.

# Determinism

Pin query, scope and snapshot.

# Resource safety

Cancellation must not report complete or expose unauthorized counts.

# Errors

EvidenceMissing differs from TraversalIncomplete.

# Serialization

Record typed outcome, cutoff, coverage and qualified row references.

# Testing

**Proposed; NotRun.** Legacy empty without execution is NotRun; executed empty is CompleteEmpty, not a measured zero.
