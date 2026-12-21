<!-- Analytics aggregation reconciliation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns aggregation reconciliation for Analytics.

# Does not own

This file does not own source-domain mutation, general computation primitives, independent assurance or financial posting; no operational execution, authorization or funds movement.

# Invariants

Validate qualified additive components, denominators and exact currency boundaries.

# Integration

~~~text
authorised source dataset and versioned metric request
   ↓
Analytics aggregation reconciliation contract
   ↓
authorised analytics or Reporting consumer
~~~

# Scalability

No semantic limit is imposed on qualified datasets, editions, query coverage or retained source revisions. Page by stable key and enforce explicit configurable budgets.

# Determinism

Freeze exact scope, versions, evidence cuts, ordering and numeric policy. Replays cannot change authorized identities or amounts.

# Resource safety

Use Safe Rust only. Page or stream bounded data, use checked accounting, release scratch on cancellation and retain verified checkpoints.

# Errors

Distinguish invalid, unauthorized, unsupported, stale, partial and unknown. Do not report an unexecuted effect or expose protected methods or data.

# Serialization

Version persisted or transferred records and bind canonical scope, cut, exact units/currencies and owner receipts. Minimize disclosure and never serialize credentials.

# Testing

**Proposed; NotRun.** AR76-04 (NotRun): Two branches have ratios 1/2 and 9/10, and a third has zero denominator. Expected: Aggregate qualified numerators/denominators to 10/12, not unweighted mean; zero denominator yields Undefined where applicable. Assert the aggregation reconciliation evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
