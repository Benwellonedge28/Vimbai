## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Donor agreement scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the donor agreement contract in Common Contracts `contract_types/nonprofit`. The pinned owner design declares `src/contract_types/nonprofit/donor_agreement.rs` at line 1012.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Pin qualified contribution purpose and independent confirmation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Authorized donor and program records
   ↓
Donor agreement scoped evidence
   ↓
Nonprofit term references
~~~

# Scalability

No semantic limit is imposed on valid contract types/nonprofit records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved type profile and exact scoped term edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize private references and restrict to descriptive administrative records; no implementation of underlying operations.

# Errors

Use typed ProfileUnsupported / MappingAmbiguous / QualificationMissing / ScopeDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `program_ref`, `terms_rev`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Read donor-declared limit USD100 under programme A, separately observed disbursement USD40. The draft balance is not a proof of payment, recognition or allowable use.
