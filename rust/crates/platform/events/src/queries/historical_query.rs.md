<!-- Historical event projection; planned design only, no implementation claimed. -->

# Ownership

This file owns historical event projection at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Legacy status remains visible without granting new delivery proof.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Historical event projection
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped historical query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying historical event projection.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingHistoricalQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Legacy status remains visible without granting new delivery proof. Assert no real send or business effect.
