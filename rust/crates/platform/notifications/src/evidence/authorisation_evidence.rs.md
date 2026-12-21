<!-- Approval banner scope proof; planned design only, no implementation claimed. -->

# Ownership

This file owns approval banner scope proof at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Revoked reviewer cannot open linked approval detail.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Approval banner scope proof
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped authorisation evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying approval banner scope proof.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingAuthorisationEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Revoked reviewer cannot open linked approval detail. Assert no real send or business effect.
