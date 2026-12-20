<!-- Delivery status query; planned design only, no implementation claimed. -->

# Ownership

This file owns delivery status query at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Do not conflate accepted transport with applied owner effect.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Delivery status query
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped delivery query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying delivery status query.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingDeliveryQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Do not conflate accepted transport with applied owner effect. Assert no real send or business effect.
