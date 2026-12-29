## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Custom clause definition scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the custom clause definition contract in Common Contracts `contract_types/custom`. The pinned owner design declares `src/contract_types/custom/custom_clause_definition.rs` at line 1027.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Version bounded explicit clauses and verification scope. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified approved template registry
   ↓
Custom clause definition scoped evidence
   ↓
Custom type descriptors
~~~

# Scalability

No semantic limit is imposed on valid contract types/custom records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved type profile and exact scoped term edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize private references and restrict to descriptive administrative records; no implementation of underlying operations.

# Errors

Use typed ProfileUnsupported / MappingAmbiguous / QualificationMissing / ScopeDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `definition_ref`, `schema_rev`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Two local clause definitions share the label Terms but use different namespaces and fields. Keep both scoped declarations; a label-only lookup returns ambiguous and must not activate either.
