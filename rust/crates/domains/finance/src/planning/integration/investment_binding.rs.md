<!-- Investment binding; planned design only, no implementation claimed. -->

# Ownership

This file owns Advisory investment reference.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Market estimates are not holdings or cash.

# Integration

~~~text
Scoped approved plan, model inputs and independent owner evidence
   ↓
Investment binding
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

**Proposed; NotRun.** **NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. Module-specific expected behavior: Market estimates are not holdings or cash.
