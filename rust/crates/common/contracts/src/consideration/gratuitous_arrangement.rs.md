## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `consideration/consideration.rs`; the rest waits for a user that needs it.

<!-- Gratuitous arrangement scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the gratuitous arrangement contract in Common Contracts `consideration`. The pinned owner design declares `src/consideration/gratuitous_arrangement.rs` at line 559.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Assert qualified no consideration distinctly from missing fact. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified owner amount/quantity facts
   ↓
Gratuitous arrangement scoped evidence
   ↓
Contract consideration descriptors
~~~

# Scalability

No semantic limit is imposed on valid consideration records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `leg_ref`, `scope`, `amount_or_units`, `basis`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** One source explicitly states no consideration and another omits its consideration field. Keep explicit absence of a declared obligation separate from incomplete record coverage.
