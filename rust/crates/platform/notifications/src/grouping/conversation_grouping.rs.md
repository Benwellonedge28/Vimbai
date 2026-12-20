<!-- Recipient-scoped conversation grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns recipient-scoped conversation grouping at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Copies share topic but do not share read effect.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Recipient-scoped conversation grouping
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped conversation grouping records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying recipient-scoped conversation grouping.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingConversationGroupingEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Copies share topic but do not share read effect. Assert no real send or business effect.
