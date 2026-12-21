<!-- Incremental exposure; planned design only, no implementation claimed. -->

# Ownership

This file owns Incremental exposure replacement.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Correction replaces prior observation by identity, not by amount.

# Integration

~~~text
Scoped Treasury positions, dated scenario assumptions and qualified observations
   ↓
Incremental exposure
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

**Proposed; NotRun.** **NotRun.** Equal totals with different currency and fiscal-year associations fail qualification. Existing readers remain active until reviewed scoped mappings reconcile. Module-specific expected behavior: Correction replaces prior observation by identity, not by amount.
