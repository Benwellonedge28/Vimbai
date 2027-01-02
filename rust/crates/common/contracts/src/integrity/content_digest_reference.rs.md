## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the content digest reference contract in Common Contracts `integrity`. Planned Rust target: `src/integrity/content_digest_reference.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 1283. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Record approved library output bound to actual bytes; no legal result. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Capture a typed digest reference emitted by an established approved library over the exact selected original bytes together with its version identifier and byte-object identity. A digest reference is not evidence of approval, legal effect or authorization.

# Integration

```text
Approved artifact identity and existing verifier
   ↓
content digest reference
   ↓
Verification metadata
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid integrity records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified source edition, effective scope and stable evidence relationship. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use authorized opaque evidence and bounded declarative evaluation, no external execution.

# Errors

Use typed EvidenceMismatch / ConditionIndeterminate / RoleUnavailable / DisclosureDenied outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `artifact_ref`, `digest_ref`, `signature_ref`, `profile`, `decision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): Use an established library and its published functional test vector to check reference interoperability. Confirm the emitted reference round-trips without altered metadata; the same digest string with a different byte-object identity cannot establish equivalence of owner references.

Shared acceptance context: See [D145-F](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-f) (NotRun). Supply a valid but wrong-scope artifact; neither qualification nor disclosure may advance. Include one explicit violation of the file-level invariant and compare scoped outcomes.
