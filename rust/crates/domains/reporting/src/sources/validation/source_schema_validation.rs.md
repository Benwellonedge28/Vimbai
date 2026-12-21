<!-- Reporting source schema validation contract; planned design only, no implementation claimed. -->

# Ownership

This file owns source schema validation for Reporting.

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance; no operational execution, authorization or funds movement.

# Invariants

Validate exact dataset, dimension, type and account mapping rather than names or row count.

# Integration

~~~text
authorised report request with verified owner evidence
   ↓
Reporting source schema validation contract
   ↓
authorised reviewer, recipient or publication consumer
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

**Proposed; NotRun.** AR76-14 (NotRun): A migration preserves dimensions and row counts but changes account mapping, snapshot reference or publication audience. Expected: Block activation from exact identity/link comparison despite numerically equal totals. Assert the source schema validation evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
