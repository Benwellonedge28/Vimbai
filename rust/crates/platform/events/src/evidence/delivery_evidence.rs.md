<!-- Delivery evidence separation; planned design only, no implementation claimed. -->

# Ownership

This file owns delivery evidence separation at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Accept transport evidence without importing owner completion.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Delivery evidence separation
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped delivery evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying delivery evidence separation.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingDeliveryEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Accept transport evidence without importing owner completion. Assert no real send or business effect.
