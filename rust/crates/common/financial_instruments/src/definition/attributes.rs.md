<!-- Attributes scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the attributes contract in Financial Instruments `definition`. The pinned owner design declares `src/definition/attributes.rs` at line 349.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Record declared attributes with unit/date/value type; missing is not default. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Approved issuer and instrument evidence
   ↓
Attributes scoped evidence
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

**Proposed; NotRun.** An instrument I1 has an explicitly absent optional maturity and known face amount 40 USD. Retain both qualified amount and missing maturity rather than produce a default date or treat 40 as a missing field.
