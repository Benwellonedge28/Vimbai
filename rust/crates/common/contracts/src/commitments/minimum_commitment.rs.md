## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Minimum commitment scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the minimum commitment contract in Common Contracts `commitments`. The pinned owner design declares `src/commitments/minimum_commitment.rs` at line 650.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Bind qualifying minimum and period without declaring liability. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved qualifying contract terms
   ↓
Minimum commitment scoped evidence
   ↓
Commitment descriptors
~~~

# Scalability

No semantic limit is imposed on valid commitments records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `commitment_ref`, `obligation_ref`, `period`, `quantity`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Retain stated minimum 10 units and independent accepted aggregate 8. Remaining stated difference 2 is visible only on the same basis; incomplete acceptance coverage cannot imply a definitive count.
