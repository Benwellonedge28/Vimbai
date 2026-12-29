## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

# Ownership

This file owns the pricing module surface contract in Common Contracts `pricing`. Planned Rust target: `src/pricing/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 564. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `cost_plus_price`, `discount_terms`, `escalation_terms`, `fixed_price`, `formula_reference`, `indexed_price`, `price_adjustment`, `price_cap`, `price_floor`, `price_terms`, `pricing_validation`, `rebate_terms`, `tax_treatment_reference`, `tiered_price`, `unit_price`, `variable_price`, `volume_price`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Owner-approved price terms and calculation references
   ↓
pricing module surface
   ↓
Qualified contract price inputs
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid pricing records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `price_ref`, `edition`, `amount_currency`, `eligible_unit`, `basis`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) (NotRun). Compare required, delivered and accepted exact portions with independent cash and receipt status. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L564) declares this planned module, not an active implementation. Extend [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) using isolated synthetic fixtures only.

Show qualified exact amount 6×USD2.50 with original scoped rate basis. Reject mismatched edition and do not modify price or charge.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
