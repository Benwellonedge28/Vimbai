<!-- Filter scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the filter contract in Financial Instruments `discovery`. The pinned owner design declares `src/discovery/filter.rs` at line 858.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Define deterministic supported filters and explicit unsupported queries. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Pinned instrument registry snapshot
   ↓
Filter scoped evidence
   ↓
Authorized descriptive lookups
~~~

# Scalability

No semantic limit is imposed on valid discovery records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by effective and recorded cutoff, then action identity and applicable listing. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded query/transition steps; preserve historical editions and scope at resumption.

# Errors

Use typed InvalidTransition / AmbiguousIdentifier / CursorInvalid / OutsideCoverage outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `namespace`, `query`, `filters`, `snapshot_ref`, `cursor`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Filter by edition E1, venue X and known unit denomination. Three synthetic candidates each match only two filters; none are returned as fully matching.
