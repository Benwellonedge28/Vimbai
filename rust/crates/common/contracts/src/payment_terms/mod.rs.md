## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

When each part of the price is due.

# Ownership

This file owns the payment terms module surface contract in Common Contracts `payment_terms`. Planned Rust target: `src/payment_terms/mod.rs`. See pinned [Common Contracts design](../../CONTRACTS-DESIGN.md) at source line 584. This is not an implemented target at the pin.

# Does not own

This file does not own legal interpretation, contract execution or negotiations, identity authentication, access rights, Economic Event occurrence, Accounting recognition, Ledger posting or money movement. The dedicated Contracts domain remains the owner of its operational workflow.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `advance_payment`, `deferred_payment`, `deposit_terms`, `grace_period`, `instalment_terms`, `interest_terms_reference`, `late_payment_terms`, `milestone_payment`, `payment_adjustment`, `payment_currency`, `payment_obligation`, `payment_schedule`, `payment_terms`, `payment_validation`, `retention_payment`, `settlement_currency`, `settlement_method_reference`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

```text
Approved financial terms and qualified receipts
   ↓
payment terms module surface
   ↓
Payment obligation descriptions
```

Require explicitly supplied input versions and conventions. Do not read ambient time, market rates or jurisdiction while computing.

# Scalability

No semantic limit is imposed on valid payment terms records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by qualified obligation edition, unit and original counterpart acceptance ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use Common exact values, bound resources and treat owners as independent.

# Errors

Use typed IncompatibleUnit / EvidenceMissing / PartiallyAccepted / OutcomeUnknown outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `component`, `amount_currency`, `date_basis`, `receipt`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

See [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) (NotRun). Compare required, delivered and accepted exact portions with independent cash and receipt status. Include one explicit violation of the file-level invariant and compare scoped outcomes.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/contracts/CONTRACTS-DESIGN.md#L584) declares this planned module, not an active implementation. Extend [D145-C](../../COMMON-CONTRACTS-ACCEPTANCE-145.md#d145-c) using isolated synthetic fixtures only.

Six independently accepted at USD2.50 supports USD15 proposed despite seven performed. A payment notice cannot evidence settlement or posting.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
