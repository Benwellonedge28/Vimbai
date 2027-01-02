## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the mediation terms contract in Common Contracts `disputes`. Planned Rust target: `src/disputes/mediation_terms.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 1158. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Record agreed scope and confidentiality independent of outcome. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Carry scope and confidentiality markers with the approved terms and keep attendance distinct from settlement evidence.

# Integration

```text
Approved dispute terms and owner decisions
   ↓
mediation terms
   ↓
Contract dispute descriptors
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid disputes records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by effective time, recorded edition and stable supersession or dispute ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Stage scoped dated changes without mutating historical reference or automatically carrying out remedies.

# Errors

Use typed StaleRevision / PrecedenceConflict / Disputed / ScopeMismatch outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `dispute_ref`, `scope`, `party_ref`, `stage`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Signed attendance for M1 under approved confidential case C1 qualifies attendance only. A settlement report naming C2 is not attached or disclosed to C1, regardless of date.

Shared acceptance context: See [D145-D](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-d) (NotRun). Reproduce old reports after an approved proposal and preserve unaffected obligations. Include one explicit violation of the file-level invariant and compare scoped outcomes.
