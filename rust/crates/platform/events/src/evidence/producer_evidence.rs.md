<!-- Producer authority reference; planned design only, no implementation claimed. -->

# Ownership

This file owns producer authority reference at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Candidate producer cannot qualify downstream commit.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Producer authority reference
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped producer evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying producer authority reference.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingProducerEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Candidate producer cannot qualify downstream commit. Assert no real send or business effect.
