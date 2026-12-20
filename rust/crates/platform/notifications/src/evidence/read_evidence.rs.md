<!-- Recipient-specific read receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns recipient-specific read receipt at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

One reader updating state leaves other unread.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Recipient-specific read receipt
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped read evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying recipient-specific read receipt.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingReadEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: One reader updating state leaves other unread. Assert no real send or business effect.
