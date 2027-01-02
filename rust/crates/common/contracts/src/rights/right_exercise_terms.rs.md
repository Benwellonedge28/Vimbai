## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the right exercise terms contract in Common Contracts `rights`. Planned Rust target: `src/rights/right_exercise_terms.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 608. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Require compatible conditions and separate exercise receipt. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Keep an exercise attempt distinct from an effective exercise and compare its supplied evidence to the exact right, party and open period.

# Integration

```text
Qualified rights terms and authority evidence
   ↓
right exercise terms
   ↓
Contract right descriptors
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid rights records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `right_ref`, `role`, `scope`, `term_rev`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Right R is exercisable within July after a required independent notice. A matching timely notice can satisfy that prerequisite; notice for R2 or outside July leaves R unqualified.

Shared acceptance context: See [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) (NotRun). Separate signing, eligible condition and approved effective state, including mismatched offer edition. Include one explicit violation of the file-level invariant and compare scoped outcomes.
