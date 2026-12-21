<!-- Project export least disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify exact nested export projection.

# Does not own

This file does not own uploading output or granting access.

# Invariants

Only current scoped permissions and exact revision cover disclosure; unrelated restricted child fields refused.

# Integration

~~~text
Current authorization and project snapshot
   ↓
Project export least disclosure
   ↓
Export staging gate
~~~

# Scalability

Page authorized rows before totals.

# Determinism

Bind projection and version digest.

# Resource safety

Diagnostics omit restricted contents.

# Errors

DisclosureDenied, ApprovalScopeMismatch.

# Serialization

Serialize authorized fields and private proof reference.

# Testing

**Proposed; NotRun.** Attempt nested unauthorized disclosure, state remains unchanged.
