## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the interoperability / public procurement module surface contract in Common Contracts `interoperability/public_procurement`. Planned Rust target: `src/interoperability/public_procurement/mod.rs`. See pinned [Common Contracts design](../../../CONTRACTS-DESIGN.md) at pinned source line 1321. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `ocds_mapping`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Translate only registered procurement reference types and preserve unmapped values with source namespace; no workflow or award is created.

# Integration

```text
Approved procurement publication records
   ↓
interoperability / public procurement module surface
   ↓
Contract reference mappings
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid interoperability/public procurement records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by snapshot edition, source namespace and stable compatible mapping. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate staged data without changing current reader versions; use bounded safe decoding and resumable checks.

# Errors

Use typed SchemaUnsupported / MappingConflict / RegistryInvalid / ActivationBlocked outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `profile_ref`, `notice_ref`, `edition`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Input owner-qualified award ID A translates to its canonical record, but unknown disposition code Q remains unmapped and cannot promote an offer to awarded.

Shared acceptance context: See [D145-G](../../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-g) (NotRun). Hold row totals invariant while changing one source mapping; reject activation and retain original. Include one explicit violation of the file-level invariant and compare scoped outcomes.
