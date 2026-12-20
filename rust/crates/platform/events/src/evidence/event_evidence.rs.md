<!-- Durable event evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns durable event evidence at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Pending dispatch remains pending after lookup.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Durable event evidence
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped event evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying durable event evidence.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingEventEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Pending dispatch remains pending after lookup. Assert no real send or business effect.
