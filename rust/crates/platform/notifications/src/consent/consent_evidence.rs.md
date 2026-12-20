<!-- Consent evidence referral; planned design only, no implementation claimed. -->

# Ownership

This file owns consent evidence referral at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Lapsed scoped access reveals no staged report title.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Consent evidence referral
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped consent evidence records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying consent evidence referral.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingConsentEvidenceEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Lapsed scoped access reveals no staged report title. Assert no real send or business effect.
