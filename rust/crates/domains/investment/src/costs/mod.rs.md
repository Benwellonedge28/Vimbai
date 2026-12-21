# Ownership

This file owns the costs module surface contract in Investment `costs`. Planned Rust target: `src/costs/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 544. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `acquisition_cost`, `brokerage_fee`, `cost_reconciliation`, `custody_fee`, `disposal_cost`, `financing_cost_reference`, `management_fee`, `performance_fee`, `tax_cost_reference`, `transaction_cost`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Approved fees and authoritative recognition
   ↓
costs module surface
   ↓
Investment cost inputs
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible costs records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective operation, owner leg kind and scoped original identity. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Keep original intent and each owner outcome; bound pending work and resume without submitting trades.

# Errors

Use typed PartiallyConfirmed / ScopeMismatch / EvidenceMissing / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `cost_ref`, `kind`, `source_ref`, `basis`, `amount_currency`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Verify partial custody and cash legs separately; replay original operation without duplication. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L544). This file documents a planned module, not current runtime behavior. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) with an isolated synthetic fixture:

Store a separately evidenced USD2 fee beside USD40 gross observed execution. Partial custody acknowledgement alone cannot create a qualified Accounting cost basis.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
