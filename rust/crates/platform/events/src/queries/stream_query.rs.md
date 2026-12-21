<!-- Retained stream history read; planned design only, no implementation claimed. -->

# Ownership

This file owns retained stream history read at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

Queue gap returns explicit missing frontier and no invented messages.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Retained stream history read
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped stream query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying retained stream history read.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingStreamQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: Queue gap returns explicit missing frontier and no invented messages. Assert no real send or business effect.
