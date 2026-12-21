<!-- Subject grouping metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns subject grouping metadata at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Do not group by private body fields or hidden arguments.

# Integration

~~~text
Scoped administrative notifications evidence
   ↓
Subject grouping metadata
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped subject grouping records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying subject grouping metadata.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingSubjectGroupingEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Do not group by private body fields or hidden arguments. Assert no real send or business effect.
