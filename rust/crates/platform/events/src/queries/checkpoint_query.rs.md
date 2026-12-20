<!-- Consumer checkpoint read; planned design only, no implementation claimed. -->

# Ownership

This file owns consumer checkpoint read at a named administrative cut.

# Does not own

This file does not own actual dispatch, external contact, policy changes or protected business effects.

# Invariants

An ACK loss preserves original effect receipt and frontier.

# Integration

~~~text
Scoped administrative events evidence
   ↓
Consumer checkpoint read
   ↓
Authorized history or diagnostics projection
~~~

# Scalability

Index exact scoped checkpoint query records and page by stable cursor.

# Determinism

Keep original owner IDs, operation identity and effective cut fixed when replaying consumer checkpoint read.

# Resource safety

Require current read scope and do not log protected message content or metadata.

# Errors

MissingCheckpointQueryEvidence, WrongScope.

# Serialization

Version owner references, typed status and cut independently of projected display text.

# Testing

**Proposed; NotRun.** Synthetic: An ACK loss preserves original effect receipt and frontier. Assert no real send or business effect.
