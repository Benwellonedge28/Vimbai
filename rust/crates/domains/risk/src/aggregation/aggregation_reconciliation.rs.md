<!-- Exposure denomination reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking qualified exposure components and monetary compatibility before rollup.

# Does not own

This file does not own producing FX quotes, settling funds or authorizing adjustments.

# Invariants

Keep currency totals separate unless approved conversion basis covers all legs. Equal amounts cannot override evidence scope.

# Integration

~~~text
Qualified exposure partitions and FX reference
   ↓
Exposure denomination reconciliation
   ↓
Risk aggregation review
~~~

# Scalability

Fold ordered partitions with typed budgets.

# Determinism

Pin source revisions, exact amounts and FX time.

# Resource safety

Incomplete coverage cannot publish authoritative total.

# Errors

MissingRate, MissingCoverage and ScopeMismatch differ.

# Serialization

Record native exposure and optional qualified equivalent view separately.

# Testing

**Proposed; NotRun.** USD100 and EUR100 without rate stay separate; never render 200 as a total.
