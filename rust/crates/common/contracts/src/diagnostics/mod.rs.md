## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the diagnostics module surface contract in Common Contracts `diagnostics`. Planned Rust target: `src/diagnostics/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 1354. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `ambiguous_clause`, `conflicting_clause`, `diagnostic`, `incompatible_amendment`, `inconsistent_obligation`, `missing_evidence`, `missing_party`, `missing_term`, `uncertain_effectivity`, `unresolved_condition`, `unsupported_contract_type`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Expose typed validation findings with owning module and exact input location while keeping advisory findings separate from blockers.

# Integration

```text
Qualified structural/evidence findings
   ↓
diagnostics module surface
   ↓
Contract acceptance diagnostics
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid diagnostics records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned fixture/contract edition and stable diagnostic identity. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use isolated expected results and bounded synthetic workloads; no live owner actions.

# Errors

Use typed FixtureInvalid / SemanticMismatch / CutoffUnknown / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `diagnostic_ref`, `scope`, `kind`, `severity`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Run a draft with one unsupported profile and one advisory code and expect both named findings. Invert processing order and compare the same set and stable display order; a run lacking one cannot pass.

Shared acceptance context: See [D145-H](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-h) (NotRun). Compare full qualified results before timing and preserve typed failure states. Include one explicit violation of the file-level invariant and compare scoped outcomes.
