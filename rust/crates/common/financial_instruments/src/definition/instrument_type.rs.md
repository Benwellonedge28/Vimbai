<!-- Instrument type scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the instrument type contract in Financial Instruments `definition`. The pinned owner design declares `src/definition/instrument_type.rs` at line 346.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Use approved exact vocabulary and applicability; unknown remains unknown. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved issuer and instrument evidence
   ↓
Instrument type scoped evidence
   ↓
Instrument definition schema
~~~

# Scalability

No semantic limit is imposed on valid definition records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `type_ref`, `term_rev`, `valid_interval`, `source`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Two template editions classify the same instrument under different type codes, effective on different dates. Historical selection follows explicitly requested cut rather than most recent classification.
