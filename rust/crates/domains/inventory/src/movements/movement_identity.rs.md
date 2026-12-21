<!-- Idempotent movement identity; planned design only, no implementation claimed. -->

# Ownership

This file owns scope and semantic movement key.

# Does not own

This file does not own gateway retry policy.

# Invariants

Same committed key cannot apply twice; changed intent conflicts.

# Integration

~~~text
Stock movement command
   ↓
Idempotent movement identity
   ↓
Outcome resolver
~~~

# Scalability

Index operation by scope and native ID.

# Determinism

Hash canonical exact typed command, not request timestamps.

# Resource safety

Recheck current read authority for replay.

# Errors

MovementConflict, OutcomeUnknown.

# Serialization

Return original receipt ID and effect cut.

# Testing

**Proposed; NotRun.** Drop response after commitment; replay yields one immutable effect.
