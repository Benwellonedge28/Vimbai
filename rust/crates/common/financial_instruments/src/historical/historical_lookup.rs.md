<!-- Historical lookup scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical lookup contract in Financial Instruments `historical`. The pinned owner design declares `src/historical/historical_lookup.rs` at line 852.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Pin effective and recorded cutoff; no fallback to latest. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Independent source and approved registry snapshots
   ↓
Historical lookup scoped evidence
   ↓
As-of instrument views
~~~

# Scalability

No semantic limit is imposed on valid historical records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by effective and recorded cutoff, then action identity and applicable listing. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded query/transition steps; preserve historical editions and scope at resumption.

# Errors

Use typed InvalidTransition / AmbiguousIdentifier / CursorInvalid / OutsideCoverage outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `effective_cutoff`, `recorded_cutoff`, `snapshot_ref`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Correction observed July 10 takes effect July 1. Query July 5 knowledge snapshot taken July 6 shows the old known evidence; query same effective cut with July 11 knowledge sees correction.
