<!-- Calculation exchange scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the calculation exchange contract in Financial Math `interoperability`. The pinned owner design declares `src/interoperability/calculation_exchange.rs` at line 934.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Transfer exact request/result envelope and evidence, not owner approval. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence.

# Integration

~~~text
Approved numeric schema and qualified value
   ↓
Calculation exchange scoped evidence
   ↓
Typed numerical interchange
~~~

# Scalability

No semantic limit is imposed on valid interoperability records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned original schema, method/version and stable case sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Isolate fixture and migration execution and preserve old wire format in compatibility only.

# Errors

Use typed UnsupportedSchema / PrecisionLoss / QualificationMissing / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `schema_rev`, `method_rev`, `unit`, `value`, `precision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Exchange two synthetic calculation results equal numerically but with different unit and method editions. Decode and retain independent provenance and reject an automatic combined result across incompatible units.
