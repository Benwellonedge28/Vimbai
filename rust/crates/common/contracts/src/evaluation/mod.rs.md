## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the evaluation module surface contract in Common Contracts `evaluation`. Planned Rust target: `src/evaluation/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 1203. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `condition_evaluation`, `covenant_evaluation`, `deadline_evaluation`, `evaluation_budget`, `evaluation_context`, `evaluation_explanation`, `evaluation_result`, `fact_reference`, `obligation_evaluation`, `performance_evaluation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Pinned terms and authoritative observed facts
   ↓
evaluation module surface
   ↓
Pure structural qualification
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid evaluation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified source edition, effective scope and stable evidence relationship. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use authorized opaque evidence and bounded declarative evaluation, no external execution.

# Errors

Use typed EvidenceMismatch / ConditionIndeterminate / RoleUnavailable / DisclosureDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `evaluation_ref`, `contract_rev`, `fact_ref`, `policy`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) (NotRun). Supply a valid but wrong-scope artifact; neither qualification nor disclosure may advance. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L1203) declares this planned path. Nothing here asserts implemented behavior. Extend [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) using only scoped synthetic fixtures:

Combine an independently qualified true predicate and one unsupported fact. Output Indeterminate with owner scope and no domain writes.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
