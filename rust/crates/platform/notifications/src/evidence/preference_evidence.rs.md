<!-- Quiet hours and preferences reference; planned design only, no implementation claimed. -->

# Ownership

This file owns quiet hours and preferences reference at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Disabled email remains disabled when clock changes.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Quiet hours and preferences reference
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped preference evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying quiet hours and preferences reference.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingPreferenceEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Disabled email remains disabled when clock changes. Assert no real send or business effect.
