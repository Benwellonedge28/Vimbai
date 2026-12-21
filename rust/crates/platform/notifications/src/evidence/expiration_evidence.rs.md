<!-- Expired notice evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns expired notice evidence at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Expiry remains explicit and cannot initiate another channel.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Expired notice evidence
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped expiration evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying expired notice evidence.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingExpirationEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Expiry remains explicit and cannot initiate another channel. Assert no real send or business effect.
