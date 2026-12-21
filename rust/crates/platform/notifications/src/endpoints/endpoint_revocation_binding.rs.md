<!-- Current endpoint invalidation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns binding current access and endpoint revocation evidence to protected dispatch.

# Does not own

This file does not own identity proofing, altering report or changing endpoint.

# Invariants

Previously eligible plans cannot override current revocation or unavailable evidence.

# Integration

~~~text
Endpoint and access authority
   ↓
Current endpoint invalidation binding
   ↓
Dispatch validation
~~~

# Scalability

Resolve intended endpoint only.

# Determinism

Record exact endpoint and current authority revisions.

# Resource safety

Suppress content and metadata on denial.

# Errors

Revoked, ScopeMismatch and CurrentEvidenceUnavailable block release.

# Serialization

Use scoped refs, not raw address or content.

# Testing

**Proposed; NotRun.** Stage protected report, revoke before disclosure and verify title and attachments are not released.
