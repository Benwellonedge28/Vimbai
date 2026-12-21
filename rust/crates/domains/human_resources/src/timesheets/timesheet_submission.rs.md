<!-- Submitted timesheet not approved input; planned design only, no implementation claimed. -->

# Ownership

This file owns record exact request for manual review.

# Does not own

This file does not own implying pay from submit status.

# Invariants

Seven approved qualifies even if schedule shows 8; submitted +1 after cutoff not approved adjustment.

# Integration

~~~text
Scoped original timesheet and proposal
   ↓
Submitted timesheet not approved input
   ↓
Approval inbox
~~~

# Scalability

Page scoped pending and accepted states.

# Determinism

Pin proposal digest and cutoff.

# Resource safety

No task completion or amount promotion from submission.

# Errors

ApprovalPending.

# Serialization

Keep submission and independently approved refs separate.

# Testing

**Proposed; NotRun.** Late submit leaves approved7 and no gross effect.
