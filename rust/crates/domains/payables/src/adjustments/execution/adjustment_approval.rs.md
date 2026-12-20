<!-- Bind approved supplier bill edition; planned design only, no implementation claimed. -->

# Ownership

This file owns Exactly scoped approval.

# Does not own

This file does not own Executing adjustment or payout.

# Invariants

Compare current source version under actor authority before handoff.

# Integration

~~~text
Proposed correction
   ↓
Bind approved supplier bill edition
   ↓
Adjustment execution
~~~

# Scalability

Index approvals.

# Determinism

Pin amount and source digest.

# Resource safety

No cross-revision reuse.

# Errors

ApprovalStale.

# Serialization

Source edition and decision.

# Testing

**Proposed; NotRun.** R1 approval cannot qualify revised R2.
