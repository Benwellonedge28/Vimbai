<!-- Suspension; planned design only, no implementation claimed. -->

# Ownership

This file owns Suspension window observation.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Suspension pauses forecast inclusion only for its explicit interval.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Suspension
   ↓
Authorized scoped administrative and advisory evidence consumers
~~~

# Scalability

Stream source rows in pinned-cut order; expose coverage independently of numeric output.

# Determinism

Preserve exact Money, evidence roles, source revision, owner scope and stable ordering.

# Resource safety

Bound input pages and retained evidence by policy; scoped reads never authorize writes.

# Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict or NotEvaluated.

# Serialization

Encode distinct original IDs, exact typed amounts, timestamps and status qualifiers.

# Testing

**Proposed; NotRun.** **NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Module-specific expected behavior: Suspension pauses forecast inclusion only for its explicit interval.
