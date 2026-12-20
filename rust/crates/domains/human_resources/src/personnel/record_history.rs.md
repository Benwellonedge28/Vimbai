<!-- Protected history readback; planned design only, no implementation claimed. -->

# Ownership

This file owns render authorized records at original cutoff with current permission.

# Does not own

This file does not own exposing archive metadata after revocation.

# Invariants

Once staged or read earlier, subsequent revoked viewer sees no protected names/counts/links.

# Integration

~~~text
Requested historic scope and live authority
   ↓
Protected history readback
   ↓
Personnel history views
~~~

# Scalability

Filter before paging and count construction.

# Determinism

Pin snapshot cut and evaluate grant live.

# Resource safety

No visibility from historic approval alone.

# Errors

HistoryAccessDenied.

# Serialization

Retain private safe audit and original snapshot id.

# Testing

**Proposed; NotRun.** Revoke after snapshot preparation, resumed read hides metadata.
