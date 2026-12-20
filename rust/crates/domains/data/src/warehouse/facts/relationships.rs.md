<!-- Relationships For Data; planned design only, no implementation claimed. -->

# Ownership

This file owns relationships for Data. The pinned owner design declares `src/warehouse/facts/relationships.rs` at line 401.

# Does not own

This file does not own financial recognition, report certification, transport delivery or accounting mutation.

# Invariants

Keep exact scoped dimension keys and source identities, stopping swapped mapping before publication.

# Integration

~~~text
authorised scoped dataset owner and declared schema
   ↓
Relationships For Data
   ↓
authorised analytical query or storage consumer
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

**Proposed; NotRun.** A migration preserves dimensions and row counts but changes account mapping, snapshot reference or publication audience. Expected: Block activation from exact identity/link comparison despite numerically equal totals.
