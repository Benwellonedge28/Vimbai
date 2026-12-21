<!-- Analytics delta application contract; planned design only, no implementation claimed. -->

# Ownership

This file owns delta application for Analytics.

# Does not own

This file does not own source-domain mutation, general computation primitives, independent assurance or financial posting; no operational execution, authorization or funds movement.

# Invariants

Commit scoped effect and watermark once or leave pending, never invoke source posting again.

# Integration

~~~text
authorised source dataset and versioned metric request
   ↓
Analytics delta application contract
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

**Proposed; NotRun.** AR76-06 (NotRun): Duplicate committed event arrives, then an authorized correction changes one partition. Expected: Apply one logical delta and one linked correction; move only qualified checkpoint and never replay financial posting. Assert the delta application evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
