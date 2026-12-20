<!-- Restriction category; planned design only, no implementation claimed. -->

# Ownership

This file owns Restriction evidence kind.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Unknown restriction is not unrestricted.

# Integration

~~~text
Scoped Treasury positions, dated scenario assumptions and qualified observations
   ↓
Restriction category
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

**Proposed; NotRun.** **NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Module-specific expected behavior: Unknown restriction is not unrestricted.
