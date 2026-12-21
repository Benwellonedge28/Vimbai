<!-- Overlapping benefit enrolment claim; planned design only, no implementation claimed. -->

# Ownership

This file owns guard effective enrolment uniqueness.

# Does not own

This file does not own proving insurer coverage or moving funds.

# Invariants

January overlapping duplicate is refused; later non-overlapping enrolment may qualify.

# Integration

~~~text
Qualified worker, benefit plan and period
   ↓
Overlapping benefit enrolment claim
   ↓
Benefits enrolment owner
~~~

# Scalability

Serialize plan/worker attendance-free interval keys.

# Determinism

Use qualified half-open date boundaries.

# Resource safety

Do not create duplicate deduction or coverage claim.

# Errors

OverlapConflict and EligibilityUnknown.

# Serialization

Retain original claim and scope-specific decision.

# Testing

**Proposed; NotRun.** Duplicate January denied; later interval eligible; no coverage inference.
