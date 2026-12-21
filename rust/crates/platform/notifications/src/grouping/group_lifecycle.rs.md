<!-- Pending digest group lifecycle view; planned design only, no implementation claimed. -->

# Ownership

This file owns pending digest group lifecycle view at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Restart preserves original occurrence and excludes revoked entries.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Pending digest group lifecycle view
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped group lifecycle records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying pending digest group lifecycle view.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingGroupLifecycleEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Restart preserves original occurrence and excludes revoked entries. Assert no real send or business effect.
