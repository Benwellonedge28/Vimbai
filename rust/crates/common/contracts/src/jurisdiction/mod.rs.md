## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the jurisdiction module surface contract in Common Contracts `jurisdiction`. Planned Rust target: `src/jurisdiction/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 1166. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `conflict_of_laws_reference`, `forum_reference`, `governing_law_reference`, `jurisdiction_reference`, `jurisdiction_validation`, `legal_capacity_reference`, `mandatory_rule_reference`, `place_of_performance`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Compose supplied forum, governing law, jurisdiction and performance references without choosing between them by matching names or geography.

# Integration

```text
Qualified jurisdiction and owner references
   ↓
jurisdiction module surface
   ↓
Contract descriptive jurisdiction metadata
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid jurisdiction records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified source edition, effective scope and stable evidence relationship. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use authorized opaque evidence and bounded declarative evaluation, no external execution.

# Errors

Use typed EvidenceMismatch / ConditionIndeterminate / RoleUnavailable / DisclosureDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `jurisdiction_ref`, `source`, `scope`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Contract names forum F1, law L2 and city X as place of performance. Return the distinct owner references; missing L2 stays unresolved even though F1 and X are present.

Shared acceptance context: See [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) (NotRun). Supply a valid but wrong-scope artifact; neither qualification nor disclosure may advance. Include one explicit violation of the file-level invariant and compare scoped outcomes.
