## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Provenance validation scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the provenance validation contract in Common Contracts `provenance`. The pinned owner design declares `src/provenance/provenance_validation.rs` at line 1278.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Reject missing or scope-mismatched lineage despite totals agreeing. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Authorized source and transformation records
   ↓
Provenance validation scoped evidence
   ↓
Contract historical provenance
~~~

# Scalability

No semantic limit is imposed on valid provenance records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified source edition, effective scope and stable evidence relationship. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use authorized opaque evidence and bounded declarative evaluation, no external execution.

# Errors

Use typed EvidenceMismatch / ConditionIndeterminate / RoleUnavailable / DisclosureDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `source_ref`, `owner_ref`, `edition`, `lineage_kind`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Input references precise source and edition but a mirrored source disagrees on stable ID. Return ambiguous provenance and preserve both references without selecting by display label.
