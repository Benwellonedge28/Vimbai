<!-- Event causation lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns event causation lineage at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

A candidate and committed result remain distinct with shared operation.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Event causation lineage
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped causation query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying event causation lineage.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingCausationQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: A candidate and committed result remain distinct with shared operation. Assert no real send or business effect.
