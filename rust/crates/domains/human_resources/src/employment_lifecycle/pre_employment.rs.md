<!-- Pre-employment scope state; planned design only, no implementation claimed. -->

# Ownership

This file owns keep candidate progression inactive for employment effects.

# Does not own

This file does not own acquiring Book roles or payline.

# Invariants

Accepted future offer remains nonactive before independent commencement.

# Integration

~~~text
Offer acceptance and verified expected start date
   ↓
Pre-employment scope state
   ↓
Applicant status projection
~~~

# Scalability

Page private candidate states after authorization.

# Determinism

Freeze original terms/revision and status time.

# Resource safety

No unauthorized candidate details.

# Errors

CommencementPending, AccessDenied.

# Serialization

Retain provisional stage and exact owner ref.

# Testing

**Proposed; NotRun.** Before qualified start no employment/pay/access state.
