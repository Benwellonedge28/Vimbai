## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the implied agreement contract in Common Contracts `formation`. Planned Rust target: `src/formation/implied_agreement.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 488. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Record independent approved determination reference, no inference by behavior. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Capture independent scoped evidence for an externally qualified implied-agreement record; do not infer formation from silence or an invoice by itself.

# Integration

```text
Contract owner and qualified party evidence
   ↓
implied agreement
   ↓
Independent formation facts
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid formation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified edition, effect date and scoped participant or obligation ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use declared admissible guards and atomically qualified evidence references. No signing, dispatch or financial action.

# Errors

Use typed CapacityMissing / StaleTerms / PrerequisiteUnknown / QualificationDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `offer_ref`, `edition`, `party_ref`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): An owner-qualified determination for counterparties A/B and transaction T can be recorded as such; an identical invoice with no qualifying determination stays evidence-only with no formed agreement recorded.

Shared acceptance context: See [D145-B](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-b) (NotRun). Separate signing, eligible condition and approved effective state, including mismatched offer edition. Include one explicit violation of the file-level invariant and compare scoped outcomes.
