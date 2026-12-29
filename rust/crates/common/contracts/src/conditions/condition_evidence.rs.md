## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `conditions/condition_status.rs`; the rest waits for a user that needs it.

<!-- Condition evidence scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the condition evidence contract in Common Contracts `conditions`. The pinned owner design declares `src/conditions/condition_evidence.rs` at line 666.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Require source, outcome and applicable version for exact predicate. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved conditional terms and observations
   ↓
Condition evidence scoped evidence
   ↓
Pure qualification result
~~~

# Scalability

No semantic limit is imposed on valid conditions records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `condition_ref`, `term_rev`, `fact_ref`, `scope`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** A condition refers to observation R1 for agreement edition E1; a matching display label under E2 does not substitute R1. Preserve evidence identity and condition evaluation separately.
