<!-- Live manual-review authority; planned design only, no implementation claimed. -->

# Ownership

This file owns verify recipient and approver scopes independently.

# Does not own

This file does not own granting roles or sharing content.

# Invariants

Revoked recipient before dispatch prevents protected release even when approved revision unchanged.

# Integration

~~~text
Current audience and versioned signoff
   ↓
Live manual-review authority
   ↓
Release validation
~~~

# Scalability

Recheck exact audience per bounded batch.

# Determinism

Pin relevant decision and current policy cut.

# Resource safety

No artifact metadata on denial.

# Errors

RecipientRevoked, ApprovalMismatch.

# Serialization

Store private reason and allowed scoped status.

# Testing

**Proposed; NotRun.** Revoke after signoff, no release.
