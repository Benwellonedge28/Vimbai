<!-- Revision-bound approval invalidation; planned design only, no implementation claimed. -->

# Ownership

This file owns ending applicability of a prior approval while keeping its evidence.

# Does not own

This file does not own grant issuance or qualifying the updated definition.

# Invariants

R1 approval does not transfer to R2; retain authorized historical references.

# Integration

~~~text
Revised definition and original approval
   ↓
Revision-bound approval invalidation
   ↓
Protected admission
~~~

# Scalability

Resolve exact revision/approval tuple.

# Determinism

Freeze expected version and invalidation identity.

# Resource safety

Hide old and new protected fields if scope revoked.

# Errors

ScopeMismatch and AlreadyInvalid differ.

# Serialization

Store approval reference and old/new revisions.

# Testing

**Proposed; NotRun.** Approve R1, revise to R2; R2 stays pending and R1 history preserved.
