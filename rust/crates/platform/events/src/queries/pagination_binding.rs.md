<!-- Scoped cursor binding; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped cursor binding at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Reconnect resumes the original retained cursor only with current scope.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Scoped cursor binding
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped pagination binding records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying scoped cursor binding.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingPaginationBindingEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Reconnect resumes the original retained cursor only with current scope. Assert no real send or business effect.
