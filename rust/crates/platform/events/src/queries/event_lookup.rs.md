<!-- Exact event outcome lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns exact event outcome lookup at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Lost publish reply recovers one original EventId.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Exact event outcome lookup
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped event lookup records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying exact event outcome lookup.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingEventLookupEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Lost publish reply recovers one original EventId. Assert no real send or business effect.
