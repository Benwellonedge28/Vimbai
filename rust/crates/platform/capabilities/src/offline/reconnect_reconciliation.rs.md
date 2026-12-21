<!-- Reconnect after profile change; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciling cached capability evidence with its newly observed Book/profile revision.

# Does not own

This file does not own mutating entitlements or Book scope.

# Invariants

Cached availability does not authorize a different profile or Book; a changed profile invalidates or marks evidence stale.

# Integration

~~~text
Offline snapshot and current scoped evidence
   ↓
Reconnect after profile change
   ↓
Reconnect resolver
~~~

# Scalability

Process each changed scope independently.

# Determinism

Pin profile, policy and capability versions on each assessment.

# Resource safety

Revalidate before forwarding any protected work.

# Errors

StaleEvidence differs from ScopeMismatch.

# Serialization

Store observed pair of revisions and stale/qualified state.

# Testing

**Proposed; NotRun.** Switch profile while offline and verify cached availability is not used for the new profile.
