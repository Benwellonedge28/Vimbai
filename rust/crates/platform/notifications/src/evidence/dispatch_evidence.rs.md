<!-- Attempt outcome lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns attempt outcome lookup at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Unknown reply cannot create a second operation.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Attempt outcome lookup
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped dispatch evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying attempt outcome lookup.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingDispatchEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Unknown reply cannot create a second operation. Assert no real send or business effect.
