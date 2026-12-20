<!-- Comparable finance case coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns checking expected and supplied inputs before comparison.

# Does not own

This file does not own financial advice or computing numerical valuation.

# Invariants

Missing required cost classes keep a case provisional regardless of matching totals. Versioned optional exclusions require explicit evidence.

# Integration

~~~text
Projection assumptions and included input set
   ↓
Comparable finance case coverage
   ↓
Case review
~~~

# Scalability

Stream typed admission checks and missing references.

# Determinism

Pin case and coverage policy revisions.

# Resource safety

Do not materialize entire underlying private ledger in diagnostics.

# Errors

Incomplete and IncompatibleBasis differ.

# Serialization

Store expected and observed sets by reference, with typed exclusions.

# Testing

**Proposed; NotRun.** Two equal projected values with only one complete cost set cannot tie as qualified.
