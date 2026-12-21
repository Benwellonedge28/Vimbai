# Ownership

This file owns the financial effects module surface contract in Investment `financial_effects`. Planned Rust target: `src/financial_effects/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 973. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `acquisition_effect`, `disposal_effect`, `effect_proposal`, `fee_effect`, `foreign_exchange_effect`, `impairment_indicator`, `income_effect`, `posting_reference`, `settlement_effect`, `valuation_effect`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Qualified Investment events and Accounting owners
   ↓
financial effects module surface
   ↓
Accounting proposals and Ledger receipt views
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible financial effects records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by durable cause sequence then scoped original operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues, preserve owner stages and release storage locks before owner lookup.

# Errors

Use typed AuthorityExpired / StaleRevision / OwnerUnavailable / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `operation_id`, `fact_ref`, `effect_kind`, `basis`, `receipt_ref`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) (NotRun). Inject lost reply and revoke authority, preserving historic snapshots and one applied effect. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L973) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-G](../../INVESTMENT-ACCEPTANCE-139.md#d139-g) using only scoped synthetic fixtures:

A receipt for a different effect ID does not qualify the scoped original Accounting proposal. Preserve bank observation as evidence only, not durable Ledger posting.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
