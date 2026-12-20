<!-- Custom classification; planned design only, no implementation claimed. -->

# Ownership

This file owns Versioned local classification.

# Does not own

This file does not own Executing payments, changing authoritative source records, publishing evidence, or acting on financial recommendations.

# Invariants

Do not resolve retired labels against newer taxonomy.

# Integration

~~~text
Scoped Treasury positions, dated scenario assumptions and qualified observations
   ↓
Custom classification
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

**Proposed; NotRun.** **NotRun.** Fiscal-year F2 input must not overwrite the F1 original for the same sovereign entity. Two USD 100 balances linked to the wrong periods cannot reconcile. Module-specific expected behavior: Do not resolve retired labels against newer taxonomy.
