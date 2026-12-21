<!-- Recipient copy evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns recipient copy evidence at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Separate copies for two recipients remain independently observable.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Recipient copy evidence
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped recipient evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying recipient copy evidence.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingRecipientEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Separate copies for two recipients remain independently observable. Assert no real send or business effect.
