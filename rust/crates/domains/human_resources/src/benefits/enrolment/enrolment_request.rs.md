<!-- Request not enrolment proof; planned design only, no implementation claimed. -->

# Ownership

This file owns record candidate request for exact plan eligibility review.

# Does not own

This file does not own deducting funds or creating coverage.

# Invariants

A request may be pending; qualified January plan admission already active blocks duplicate overlapping candidate.

# Integration

~~~text
Original exact scope and qualified current plan membership
   ↓
Request not enrolment proof
   ↓
Benefits review
~~~

# Scalability

Index original plan/worker/interval keys.

# Determinism

Freeze requested dates and initial intent digest.

# Resource safety

No provider/financial status from staged request.

# Errors

RequestOverlap, EligibilityUnverified.

# Serialization

Keep provisional and confirmed results separate.

# Testing

**Proposed; NotRun.** Duplicate conflicting January request produces no enrolment effect.
