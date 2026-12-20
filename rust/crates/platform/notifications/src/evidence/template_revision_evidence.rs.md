<!-- Frozen template provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns frozen template provenance at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Store exact source amount with template edition and no private preview.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Frozen template provenance
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped template revision evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying frozen template provenance.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingTemplateRevisionEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Store exact source amount with template edition and no private preview. Assert no real send or business effect.
