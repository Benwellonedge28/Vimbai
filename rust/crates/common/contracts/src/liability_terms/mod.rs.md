## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the liability terms module surface contract in Common Contracts `liability_terms`. Planned Rust target: `src/liability_terms/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at pinned source line 761. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contractual_liability`, `liability_cap`, `liability_exclusion`, `liability_floor`, `liability_validation`, `limitation_of_liability`, `liquidated_damages_terms`, `penalty_terms`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

Surface separately qualified scopes, limits and exclusions without deriving award or enforceability; contradictory basis cannot silently net.

# Integration

```text
Qualified terms and external determinations
   ↓
liability terms module surface
   ↓
Descriptive liability restrictions
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid liability terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `scope`, `amount_currency`, `disposition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

File-specific proposed acceptance (NotRun): A cap of USD20 and floor of EUR10 are stored as separate declared terms; attempting a combined comparison without approved conversion returns incompatible and emits no award.

Shared acceptance context: See [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) (NotRun). Compare required, delivered and accepted exact portions with independent cash and receipt status. Include one explicit violation of the file-level invariant and compare scoped outcomes.
