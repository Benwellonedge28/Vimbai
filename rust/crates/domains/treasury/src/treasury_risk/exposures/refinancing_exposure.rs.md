<!-- Refinancing exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns Maturity profile and renewal assumptions.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Unused line cannot count as verified financing received.

# Integration

~~~text
Scoped Treasury positions, dated scenario assumptions and qualified observations
   ↓
Refinancing exposure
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

**Proposed; NotRun.** **NotRun.** An approved USD 1,000 credit limit has verified draws of USD 200. Display limit and draws separately; unused notional capacity is not verified cash or a new borrowing authorization. Module-specific expected behavior: Unused line cannot count as verified financing received.
