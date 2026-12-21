<!-- Occurrence identity; planned design only, no implementation claimed. -->

# Ownership

This file owns Original series and ordinal.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Effective date correction must not make the same occurrence count twice.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Occurrence identity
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

**Proposed; NotRun.** **NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Module-specific expected behavior: Effective date correction must not make the same occurrence count twice.
