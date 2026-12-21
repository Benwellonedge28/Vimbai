<!-- Authorized projection; planned design only, no implementation claimed. -->

# Ownership

This file owns authorized projection at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Unknown filters never broaden audience.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Authorized projection
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped authorised query projection records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying authorized projection.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingAuthorisedQueryProjectionEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Unknown filters never broaden audience. Assert no real send or business effect.
