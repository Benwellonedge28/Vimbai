<!-- Exact scoped attendance approval; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify approval for exact observed time.

# Does not own

This file does not own calculating or settling pay.

# Invariants

W1/A1 approval does not qualify equal hours on A2.

# Integration

~~~text
Current workflow approval and original attendance evidence
   ↓
Exact scoped attendance approval
   ↓
Time input verification
~~~

# Scalability

Group approved time by exact scope.

# Determinism

Freeze approval edition and actual input digest.

# Resource safety

Reject alternate assignment before any state effect.

# Errors

ApprovalScopeMismatch, OutcomeUnknown.

# Serialization

Store amount/unit and original source binding.

# Testing

**Proposed; NotRun.** Swap assignment while keeping totals; no approval qualification.
