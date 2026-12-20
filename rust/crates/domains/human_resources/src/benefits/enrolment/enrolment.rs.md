<!-- Approved enrolment window as exact episode; planned design only, no implementation claimed. -->

# Ownership

This file owns track admitted employment/plan interval independent of deductions.

# Does not own

This file does not own asserting insurer coverage or fund receipt.

# Invariants

January approved once, duplicate overlap blocked, later disjoint independent.

# Integration

~~~text
Qualified worker scope, plan and confirmed interval
   ↓
Approved enrolment window as exact episode
   ↓
Benefits projections
~~~

# Scalability

Page history by stable plan/worker episode.

# Determinism

Use exact effective bounds and coverage source type.

# Resource safety

No benefit outcome from payroll deduction alone.

# Errors

CoverageUnverified, EnrolmentOverlap.

# Serialization

Record exact admitted episode and proof link.

# Testing

**Proposed; NotRun.** Receive duplicate January; same admitted episode one.
