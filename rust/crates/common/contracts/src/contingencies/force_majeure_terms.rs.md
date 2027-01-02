## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the force majeure terms contract in Common Contracts `contingencies`. Planned Rust target: `src/contingencies/force_majeure_terms.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 777. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Use independently qualified terms and effect, no legal advice. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Record the approved clause, notice window and qualified triggering evidence independently; no automatic suspension or excusal follows from an event label.

# Integration

```text
Approved contract scope and qualified trigger facts
   ↓
force majeure terms
   ↓
Contingent term evaluation inputs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid contingencies records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `trigger_ref`, `term_rev`, `kind`, `status`, `evidence`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Valid scoped event notice within its declared window qualifies the notice prerequisite only; otherwise matching notice one day late remains unqualified, preserving the submitted evidence.

Shared acceptance context: See [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) (NotRun). Separate signing, eligible condition and approved effective state, including mismatched offer edition. Include one explicit violation of the file-level invariant and compare scoped outcomes.
