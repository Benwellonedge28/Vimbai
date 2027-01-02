## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `consideration/consideration.rs`; the rest waits for a user that needs it.

<!-- Variable consideration scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the variable consideration contract in Common Contracts `consideration`. The pinned owner design declares `src/consideration/variable_consideration.rs` at line 557.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Use owner estimate/actual distinctions; preserve supported revision history. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Qualified owner amount/quantity facts
   ↓
Variable consideration scoped evidence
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

**Proposed; NotRun.** Fixture source defines 2 USD per observed accepted unit, with 4 qualified units and 6 proposed. Keep expected estimate 8 and its basis separate from proposal and the absent settlement.
