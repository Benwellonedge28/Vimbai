## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Capital contribution terms scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the capital contribution terms contract in Common Contracts `contract_types/organisational`. The pinned owner design declares `src/contract_types/organisational/capital_contribution_terms.rs` at line 900.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Keep obligation and verified receipt independent. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved organizational arrangements
   ↓
Capital contribution terms scoped evidence
   ↓
Organizational contract terms
~~~

# Scalability

No semantic limit is imposed on valid contract types/organisational records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved type profile and exact scoped term edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize private references and restrict to descriptive administrative records; no implementation of underlying operations.

# Errors

Use typed ProfileUnsupported / MappingAmbiguous / QualificationMissing / ScopeDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `party_refs`, `terms_rev`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Members A and B declare 7 and 3 units under one agreement. With independently observed owner transfer only for A, aggregate declaration 10 and observed 7 remain separate.
