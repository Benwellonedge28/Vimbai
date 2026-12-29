## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the contract types / construction module surface contract in Common Contracts `contract_types/construction`. Planned Rust target: `src/contract_types/construction/mod.rs`. See pinned [Common Contracts design](../../../CONTRACTS-DESIGN.md) at pinned source line 858. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `completion_terms`, `construction_agreement`, `cost_plus_construction`, `design_build_agreement`, `fixed_price_construction`, `retention_terms`, `subcontract`, `variation_order`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Separate change approval, measured work, acceptance and cost proposals across profile components; no technical implementation or payment action.

# Integration

```text
Approved civilian project terms
   ↓
contract types / construction module surface
   ↓
Administrative construction terms only
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid contract types/construction records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved type profile and exact scoped term edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize private references and restrict to descriptive administrative records; no implementation of underlying operations.

# Errors

Use typed ProfileUnsupported / MappingAmbiguous / QualificationMissing / ScopeDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `project_ref`, `terms_rev`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Approve a change for two additional units but supply acceptance only for one baseline unit. Aggregate status must not mark the change units accepted or issue a bill.

Shared acceptance context: See [D145-E](../../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-e) (NotRun). Switch approved profile or known context without granting rights, receipt qualification or ownership. Include one explicit violation of the file-level invariant and compare scoped outcomes.
