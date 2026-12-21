<!-- Reporting account balance binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns account balance binding for Reporting.

# Does not own

This file does not own source recognition, universal rendering, provider transport or regulatory acceptance; no operational execution, authorization or funds movement.

# Invariants

Use closing stock balance with scoped time, independent of period flows.

# Integration

~~~text
authorised report request with verified owner evidence
   ↓
Reporting account balance binding contract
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

**Proposed; NotRun.** AR76-03 (NotRun): A cash balance appears on successive days alongside daily revenue flows. Expected: Use ending balance once and add compatible revenue flows; don't sum daily cash stock as though it were revenue. Assert the account balance binding evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
