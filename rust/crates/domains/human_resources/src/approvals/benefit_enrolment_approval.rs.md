<!-- Single effective benefit approval window; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify temporary exact enrolment block with owner proof.

# Does not own

This file does not own initiating deduction or coverage.

# Invariants

January approval not an overlapping second enrolment; nonoverlap may qualify and no fund receipt inferred.

# Integration

~~~text
Plan scope, current authority and exact effective dates
   ↓
Single effective benefit approval window
   ↓
Benefits gate
~~~

# Scalability

Serialize claims by worker/plan window.

# Determinism

Pin approved intervals and policy edition.

# Resource safety

No duplicate reserved entitlement or deduction.

# Errors

EnrolmentOverlap.

# Serialization

Keep approval and existing applicant periods separate.

# Testing

**Proposed; NotRun.** Approve January once; duplicate overlapping request rejected.
