<!-- Json scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the json contract in Financial Instruments `interoperability`. The pinned owner design declares `src/interoperability/json.rs` at line 908.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Serialize exact values unless legacy wire boundary demands separate compatibility shape. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent.

# Integration

~~~text
Qualified external records and schema owners
   ↓
Json scoped evidence
   ↓
Instrument import/export
~~~

# Scalability

No semantic limit is imposed on valid interoperability records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by approved source, exact field, wire profile and edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established safe parsers/verifiers with bounded resource policy. Minimize private metadata and avoid external execution.

# Errors

Use typed UnsupportedSchema / InvalidIdentifier / UnqualifiedSource / AuthorityMismatch outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `schema_rev`, `profile`, `source_ref`, `mapping_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Serialize exact quote-basis string and nominal zero in one schema, with another row having omitted denomination. Decode zero faithfully, preserve unavailable denomination and refuse unsupported new schema.
