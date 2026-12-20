<!-- Exact charter qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns bind initiation approval to charter revision.

# Does not own

This file does not own executing or financing project.

# Invariants

Approval rev3 cannot register changed rev4; a genuinely valid new approval registers once.

# Integration

~~~text
Charter revision and qualification receipt
   ↓
Exact charter qualification
   ↓
Project registry
~~~

# Scalability

Page approved proposals by scope.

# Determinism

Pin digest and approval edition.

# Resource safety

No mutation on stale scope.

# Errors

ApprovalMismatch, DuplicateIntent.

# Serialization

Persist charter refs and registration original action.

# Testing

**Proposed; NotRun.** Reject rev4 on rev3 proof; valid retry registers once.
