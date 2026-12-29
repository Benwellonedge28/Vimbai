## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a party is bound to do.

# Ownership

This file owns the obligations module surface contract in Common Contracts `obligations`. Planned Rust target: `src/obligations/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 621. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `alternative_obligation`, `conditional_obligation`, `contingent_obligation`, `continuing_obligation`, `contractual_obligation`, `divisible_obligation`, `indivisible_obligation`, `joint_and_several_obligation`, `joint_obligation`, `monetary_obligation`, `nonmonetary_obligation`, `obligation_dependency`, `obligation_duration`, `obligation_priority`, `obligation_scope`, `obligation_subject`, `obligation_validation`, `obligee`, `obligor`, `several_obligation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Compose distinct planned, accepted and outstanding records on obligation identity rather than equal quantity; do not execute postings.

# Integration

```text
Qualified contract clauses and owner statements
   ↓
obligations module surface
   ↓
Contract obligation semantics
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid obligations records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `obligation_ref`, `term_rev`, `obligor_ref`, `obligee_ref`, `measure`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Separate obligations O1 and O2 each require ten units; qualifying four acceptance units for O1 leaves six and O2 remains ten despite identical original amounts.

Shared acceptance context: See [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) (NotRun). Separate signing, eligible condition and approved effective state, including mismatched offer edition. Include one explicit violation of the file-level invariant and compare scoped outcomes.
