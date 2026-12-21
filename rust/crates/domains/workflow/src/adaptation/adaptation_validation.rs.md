<!-- Proposed change revalidation; planned design only, no implementation claimed. -->

# Ownership

This file owns validate changed review definition before use.

# Does not own

This file does not own auto-applying adaptive changes.

# Invariants

Changed R2 cannot use R1 approval or stale protected authority.

# Integration

~~~text
Candidate definition and current approval evidence
   ↓
Proposed change revalidation
   ↓
Workflow review gate
~~~

# Scalability

Validate scoped diff partitions.

# Determinism

Bind current candidate digest to proofs.

# Resource safety

No silent authorization changes.

# Errors

ApprovalSuperseded, ScopeDenied.

# Serialization

Record candidate validation and exact version.

# Testing

**Proposed; NotRun.** R1 acceptable historically, R2 still requires review.
