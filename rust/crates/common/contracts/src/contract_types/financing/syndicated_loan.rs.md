## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the syndicated loan contract in Common Contracts `contract_types/financing`. Planned Rust target: `src/contract_types/financing/syndicated_loan.rs`. See pinned [Common Contracts design](../../../CONTRACTS-DESIGN.md) at pinned source line 840. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Use approved tranche shares and party capacity, no duplicate total. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Track lender shares and shared facility separately, with unallocated amount explicit; reported participation is not a funded draw.

# Integration

```text
Approved loan/governance terms
   ↓
syndicated loan
   ↓
Finance contract metadata
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid contract types/financing records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved type profile and exact scoped term edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize private references and restrict to descriptive administrative records; no implementation of underlying operations.

# Errors

Use typed ProfileUnsupported / MappingAmbiguous / QualificationMissing / ScopeDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `facility_ref`, `amount_currency`, `terms_rev`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): A USD100 facility has A USD45 and B USD50; report USD5 unallocated and no draw from shares alone. Two distinct records for A's same share that conflict are not summed.

Shared acceptance context: See [D145-E](../../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-e) (NotRun). Switch approved profile or known context without granting rights, receipt qualification or ownership. Include one explicit violation of the file-level invariant and compare scoped outcomes.
