<!-- Approval context binding; planned design only, no implementation claimed. -->

# Ownership

This file owns bind manual review to exact proposal revision and purpose.

# Does not own

This file does not own granting durable service permissions.

# Invariants

R1 approval cannot approve changed R2 or disclose protected fields after revocation.

# Integration

~~~text
Request digest and current scope
   ↓
Approval context binding
   ↓
Review admission
~~~

# Scalability

Page context refs by Book.

# Determinism

Freeze request digest and authority cut.

# Resource safety

Strip protected fields if view revoked.

# Errors

ApprovalMismatch, ScopeDenied.

# Serialization

Keep scoped descriptor, revision and digest.

# Testing

**Proposed; NotRun.** Changed digest yields fresh review.
