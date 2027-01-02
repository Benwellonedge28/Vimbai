## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

`ConditionStatus` and `all_of`: met, not met, or unresolved, only on evidence. One met and one unshown is unresolved (D145-F).

| Rule | Where it is tested |
| --- | --- |
| One condition met and one unshown is unresolved, never met | `one_condition_met_and_one_unshown_is_unresolved_never_met` in `conditions/condition_status.rs` |

<!-- Condition status scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the condition status contract in Common Contracts `conditions`. The pinned owner design declares `src/conditions/condition_status.rs` at line 667.

# Does not own

This file does not own legal interpretation, live provider effects, investment or settlement decisions, or downstream authoritative posting.

# Invariants

Distinguish untested, unmet, met, waived and indeterminate. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved conditional terms and observations
   ↓
Condition status scoped evidence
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

**Proposed; NotRun.** Two declared conditions have outcomes explicit false and unknown due to missing evidence. Preserve their distinct status codes and avoid concluding that unknown is false.
