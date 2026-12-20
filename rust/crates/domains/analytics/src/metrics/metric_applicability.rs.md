<!-- Analytics metric applicability contract; planned design only, no implementation claimed. -->

# Ownership

This file owns metric applicability for Analytics.

# Does not own

This file does not own source-domain mutation, general computation primitives, independent assurance or financial posting; no operational execution, authorization or funds movement.

# Invariants

Return applicable, not applicable and insufficient evidence without actual/result assumptions.

# Integration

~~~text
authorised source dataset and versioned metric request
   ↓
Analytics metric applicability contract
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

**Proposed; NotRun.** AR76-07 (NotRun): The chart and report include a forecast while one authoritative actual is missing. Expected: Mark forecast, actual, missing and stale separately; don't turn a forecast into actual or a missing row into zero. Assert the metric applicability evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
