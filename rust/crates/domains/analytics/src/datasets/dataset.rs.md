<!-- Analytics dataset contract; planned design only, no implementation claimed. -->

# Ownership

This file owns dataset for Analytics.

# Does not own

This file does not own source-domain mutation, general computation primitives, independent assurance or financial posting; no operational execution, authorization or funds movement.

# Invariants

Bind authorised population, scope, version, source cut and limitations to immutable analytical projection.

# Integration

~~~text
authorised source dataset and versioned metric request
   ↓
Analytics dataset contract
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

**Proposed; NotRun.** AR76-02 (NotRun): Two snapshots combine assets at 10:00 and liabilities at 10:05. Expected: Block qualified point-in-time statement or label mixed-cut partial view; record both cuts and missing compatible source. Assert the dataset evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
