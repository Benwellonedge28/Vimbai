<!-- Comparable cohort gate; planned design only, no implementation claimed. -->

# Ownership

This file owns checking populations and measurement bases before comparison.

# Does not own

This file does not own source-domain relationship edits or grants.

# Invariants

Changes to eligibility require explicit common basis; do not reinterpret missing observations.

# Integration

~~~text
Cohort manifests
   ↓
Comparable cohort gate
   ↓
Growth reader
~~~

# Scalability

Compare indexed memberships in bounded pages.

# Determinism

Pin population definitions and observation editions.

# Resource safety

Do not return private membership in comparison failures.

# Errors

NonComparableCohorts and IncompleteObservation differ.

# Serialization

Store cohort editions, periods and comparable basis.

# Testing

**Proposed; NotRun.** Reject growth across incomparable eligible populations; preserve missing independently from zero.
