## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the composition module surface contract in Common Contracts `composition`. Planned Rust target: `src/composition/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 1049. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `component_agreement`, `component_dependency`, `composite_agreement`, `composition_validation`, `consideration_allocation`, `contract_bundle`, `obligation_group`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Accept only named component versions and retain provenance for each composed term, exposing conflicts without selecting an overriding clause by order.

# Integration

```text
Qualified component agreements
   ↓
composition module surface
   ↓
Scoped contract composition
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid composition records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified source edition, effective scope and stable evidence relationship. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use authorized opaque evidence and bounded declarative evaluation, no external execution.

# Errors

Use typed EvidenceMismatch / ConditionIndeterminate / RoleUnavailable / DisclosureDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `component_ref`, `bundle_ref`, `edge_kind`, `terms_rev`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Combine two scopes with unique component IDs and return both. Reintroduce the same ID with incompatible terms and assert unresolved conflict for that component, with no rewrite of unaffected terms.

Shared acceptance context: See [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) (NotRun). Supply a valid but wrong-scope artifact; neither qualification nor disclosure may advance. Include one explicit violation of the file-level invariant and compare scoped outcomes.
