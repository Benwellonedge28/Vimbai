## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Component agreement scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the component agreement contract in Common Contracts `composition`. The pinned owner design declares `src/composition/component_agreement.rs` at line 1051.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Keep stable component and effective revision individually addressable. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified component agreements
   ↓
Component agreement scoped evidence
   ↓
Scoped contract composition
~~~

# Scalability

No semantic limit is imposed on valid composition records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified source edition, effective scope and stable evidence relationship. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use authorized opaque evidence and bounded declarative evaluation, no external execution.

# Errors

Use typed EvidenceMismatch / ConditionIndeterminate / RoleUnavailable / DisclosureDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `component_ref`, `bundle_ref`, `edge_kind`, `terms_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Two component documents use term label T under separate IDs and versions. Retain both scoped references; a bundle's existence does not merge their prerequisites or imply acceptance.
