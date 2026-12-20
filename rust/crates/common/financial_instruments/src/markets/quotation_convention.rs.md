<!-- Quotation convention scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the quotation convention contract in Financial Instruments `markets`. The pinned owner design declares `src/markets/quotation_convention.rs` at line 785.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Declare price unit, denominator, quoted currency and basis. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Qualified venue and market data owners
   ↓
Quotation convention scoped evidence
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

**Proposed; NotRun.** Synthetic observations use currency per share and currency per 100 nominal units. Even when both numbers are 12, preserve the different bases and require supplied conversion evidence before comparing.
