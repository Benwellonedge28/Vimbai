## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the cross default reference contract in Common Contracts `relationships`. Planned Rust target: `src/relationships/cross_default_reference.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 1042. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Require approved linked definition and independently qualified trigger fact. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Describe an expressly approved relationship without propagating default; require separately supplied qualified evidence before labeling a dependent condition as evidenced.

# Integration

```text
Approved Agreement and Economic Events relations
   ↓
cross default reference
   ↓
Scope-aware relation graph
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid relationships records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified source edition, effective scope and stable evidence relationship. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use authorized opaque evidence and bounded declarative evaluation, no external execution.

# Errors

Use typed EvidenceMismatch / ConditionIndeterminate / RoleUnavailable / DisclosureDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `from_ref`, `to_ref`, `kind`, `edition`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): A confirmed event on A qualifies only A's referenced event slot for relationship R. A similarly dated event on C must not trigger any result for B, and B's state remains unchanged.

Shared acceptance context: See [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) (NotRun). Supply a valid but wrong-scope artifact; neither qualification nor disclosure may advance. Include one explicit violation of the file-level invariant and compare scoped outcomes.
