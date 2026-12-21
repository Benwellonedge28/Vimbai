<!-- Subscription query visibility; planned design only, no implementation claimed. -->

# Ownership

This file owns subscription query visibility at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Revoked audience cannot retrieve protected existence.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Subscription query visibility
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped subscription query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying subscription query visibility.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingSubscriptionQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Revoked audience cannot retrieve protected existence. Assert no real send or business effect.
