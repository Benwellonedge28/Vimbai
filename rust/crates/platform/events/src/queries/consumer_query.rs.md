<!-- Consumer state read; planned design only, no implementation claimed. -->

# Ownership

This file owns consumer state read at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Transport acceptance alone is not consumer application.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Consumer state read
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped consumer query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying consumer state read.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingConsumerQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Transport acceptance alone is not consumer application. Assert no real send or business effect.
