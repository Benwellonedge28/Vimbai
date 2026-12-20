<!-- Recipient unread view; planned design only, no implementation claimed. -->

# Ownership

This file owns recipient unread view at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Read scope returns distinct current count without foreign existence hints.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Recipient unread view
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped unread query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying recipient unread view.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingUnreadQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Read scope returns distinct current count without foreign existence hints. Assert no real send or business effect.
