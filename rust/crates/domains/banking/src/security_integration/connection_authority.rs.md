<!-- Feed resume authority; planned design only, no implementation claimed. -->

# Ownership

This file owns applying current scope decision before reading staged feed data.

# Does not own

This file does not own granting access or handling credentials.

# Invariants

A staging authorization cannot qualify a later resume after revocation.

# Integration

~~~text
Original resume and current access decision
   ↓
Feed resume authority
   ↓
Staging reader
~~~

# Scalability

Read pages only after authorization.

# Determinism

Bind decision revision to exact checkpoint.

# Resource safety

Suppress bytes and metadata on denial.

# Errors

Keep revoked, unknown and mismatch distinct internally.

# Serialization

Record operation scope and authority reference, not credentials.

# Testing

**Proposed; NotRun.** Revoke after staging and verify no account content or metadata is retrieved.
