<!-- Typed event-kind query; planned design only, no implementation claimed. -->

# Ownership

This file owns typed event-kind query at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Unsupported kind returns refusal rather than unfiltered list.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Typed event-kind query
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped event type query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying typed event-kind query.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingEventTypeQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Unsupported kind returns refusal rather than unfiltered list. Assert no real send or business effect.
