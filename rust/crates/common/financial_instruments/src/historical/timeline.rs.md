<!-- Timeline scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the timeline contract in Financial Instruments `historical`. The pinned owner design declares `src/historical/timeline.rs` at line 853.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Keep source edition and causal sequence across lifecycle changes. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Independent source and approved registry snapshots
   ↓
Timeline scoped evidence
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

**Proposed; NotRun.** An effective retirement follows an earlier listing with an intervening correction. Preserve both effective ordering and observation chronology, and expose competing revisions rather than flattening by date alone.
