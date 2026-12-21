<!-- Current approval authority; planned design only, no implementation claimed. -->

# Ownership

This file owns check approver’s current scope and applicability.

# Does not own

This file does not own issuing roles or setting access policy.

# Invariants

Historical approval cannot authorize protected admission once current authority is revoked.

# Integration

~~~text
Stored decision and current scope lookup
   ↓
Current approval authority
   ↓
Protected review gate
~~~

# Scalability

Verify batches per explicit owner scope.

# Determinism

Pin decision revision with admission-time grant.

# Resource safety

Deny private metadata on refusal.

# Errors

AuthorityRevoked, ScopeMismatch.

# Serialization

Keep internal typed authority result and safe external code.

# Testing

**Proposed; NotRun.** Revoke after R1 approval; no protected release.
