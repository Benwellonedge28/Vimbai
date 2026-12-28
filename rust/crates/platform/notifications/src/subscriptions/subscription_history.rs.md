<!-- Opt-in history view; planned design only, no implementation claimed. -->

# Ownership

This file owns opt-in history view at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Keep original scoped preference and old owner IDs without granted delivery.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Opt-in history view
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped subscription history records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying opt-in history view.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingSubscriptionHistoryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Keep original scoped preference and old owner IDs without granted delivery. Assert no real send or business effect.
