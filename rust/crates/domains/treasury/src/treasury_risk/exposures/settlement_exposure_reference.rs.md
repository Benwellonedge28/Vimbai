<!-- Settlement exposure reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Independent external observation pointer.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Validation can remain open while authority has no applied receipt.

# Integration

~~~text
Scoped Treasury positions, dated scenario assumptions and qualified observations
   ↓
Settlement exposure reference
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

**Proposed; NotRun.** **NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. Module-specific expected behavior: Validation can remain open while authority has no applied receipt.
