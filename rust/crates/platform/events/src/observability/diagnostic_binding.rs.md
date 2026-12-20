<!-- Delivery diagnostics isolation; planned design only, no implementation claimed. -->

# Ownership

This file owns delivery diagnostics isolation at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Report provider accepted while consumer effect remains unavailable.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Delivery diagnostics isolation
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped diagnostic binding records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying delivery diagnostics isolation.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingDiagnosticBindingEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Report provider accepted while consumer effect remains unavailable. Assert no real send or business effect.
