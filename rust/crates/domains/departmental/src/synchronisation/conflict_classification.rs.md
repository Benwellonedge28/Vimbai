<!-- Causal sequence distinction; planned design only, no implementation claimed. -->

# Ownership

This file owns differentiate gaps from conflicting same-sequence payloads.

# Does not own

This file does not own skipping predecessors or replacing evidence.

# Invariants

Event19 before required18 holds watermark17; different same-sequence payload alerts but doesn't overwrite.

# Integration

~~~text
Scoped event sequence and predecessor evidence
   ↓
Causal sequence distinction
   ↓
Apply coordination
~~~

# Scalability

Bound buffer per scoped stream.

# Determinism

Pin sequence, digest and causal requirements.

# Resource safety

No advancement or duplicate apply on gap.

# Errors

PredecessorMissing, PayloadConflict.

# Serialization

Store pending event and unchanged visible watermark.

# Testing

**Proposed; NotRun.** Inject 19 then18; exactly one apply when qualified.
