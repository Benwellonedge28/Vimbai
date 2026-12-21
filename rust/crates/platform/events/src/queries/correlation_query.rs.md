<!-- Correlation identity query; planned design only, no implementation claimed. -->

# Ownership

This file owns correlation identity query at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Correlated requests remain separate unless exact scoped event identity matches.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Correlation identity query
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped correlation query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying correlation identity query.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingCorrelationQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Correlated requests remain separate unless exact scoped event identity matches. Assert no real send or business effect.
