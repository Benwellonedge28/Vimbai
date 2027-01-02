## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the guarantees module surface contract in Common Contracts `guarantees`. Planned Rust target: `src/guarantees/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 708. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `bank_guarantee_reference`, `corporate_guarantee`, `guarantee_duration`, `guarantee_limit`, `guarantee_release`, `guarantee_terms`, `guarantee_trigger`, `guarantee_validation`, `payment_guarantee`, `performance_guarantee`, `personal_guarantee`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Keep guarantee scope, cap and external claim evidence separate, without turning term consent into actual recovery.

# Integration

```text
Approved guarantee terms and owner evidence
   ↓
guarantees module surface
   ↓
Contract guarantee metadata
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid guarantees records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `guarantee_ref`, `provider_ref`, `limit`, `scope`, `trigger`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): A USD50 approved guarantee and USD25 proposed claim remain distinct; independently qualified recovery for another claim cannot set the first claim's received status.

Shared acceptance context: See [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) (NotRun). Compare required, delivered and accepted exact portions with independent cash and receipt status. Include one explicit violation of the file-level invariant and compare scoped outcomes.
