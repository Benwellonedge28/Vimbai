<!-- Scoped source grouping; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped source grouping at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Transport labels cannot affect observed grouping authority.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Scoped source grouping
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped source grouping records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying scoped source grouping.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingSourceGroupingEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Transport labels cannot affect observed grouping authority. Assert no real send or business effect.
