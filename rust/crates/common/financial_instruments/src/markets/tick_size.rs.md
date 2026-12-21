<!-- Tick size scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the tick size contract in Financial Instruments `markets`. The pinned owner design declares `src/markets/tick_size.rs` at line 787.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Store exact configured price increment and validity at venue, not round silently. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Qualified venue and market data owners
   ↓
Tick size scoped evidence
   ↓
Instrument listing metadata
~~~

# Scalability

No semantic limit is imposed on valid markets records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `market_ref`, `instrument_id`, `listing_id`, `edition`, `validity`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** One fixture edition explicitly represents 0.0100 tick size. Preserve exact value and scale and distinguish an unsupported optional tick rule from a zero tick.
