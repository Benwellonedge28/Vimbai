## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the remedies module surface contract in Common Contracts `remedies`. Planned Rust target: `src/remedies/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 1141. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `damages_terms`, `refund_requirement`, `remedy_limitation`, `remedy_terms`, `remedy_validation`, `repair_requirement`, `replacement_performance`, `restitution_terms`, `specific_performance_reference`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Distinguish eligible remedy selection, accepted remedy performance and refund settlement; do not run actions.

# Integration

```text
Qualified contractual remedy terms
   ↓
remedies module surface
   ↓
Descriptive remedies references
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid remedies records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `remedy_ref`, `scope`, `trigger`, `valid_interval`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): An owner-approved refund obligation of USD20 and replacement acceptance on a different defect do not settle the refund. Record each status independently and leave refund settlement unconfirmed.

Shared acceptance context: See [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) (NotRun). Reproduce old reports after an approved proposal and preserve unaffected obligations. Include one explicit violation of the file-level invariant and compare scoped outcomes.
