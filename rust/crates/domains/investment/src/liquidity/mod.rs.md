# Ownership

This file owns the liquidity module surface contract in Investment `liquidity`. Planned Rust target: `src/liquidity/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 783. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `expected_cash_inflows`, `expected_cash_outflows`, `investment_lockup`, `liquidation_horizon`, `liquidity_constraints`, `liquidity_gap`, `liquidity_profile`, `redemption_window`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Qualified settlement terms and Cash-flow forecasts
   ↓
liquidity module surface
   ↓
Investment liquidity profile
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible liquidity records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by model and approval editions followed by stable scenario ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate scenarios; do not permit output to route orders, modify holdings or silently relax constraints.

# Errors

Use typed Infeasible / AuthorityDenied / IncompatibleBasis / ProvisionalOnly outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `position_ref`, `cashflow_kind`, `horizon`, `amount_currency`, `confidence`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

Retain [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) for related regression evidence. The primary module fixture is [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) (NotRun). Compare mandate-breach and unavailable states; assert every scenario remains non-executing. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L783) declares this planned path. Nothing here asserts implemented behavior. Extend [D139-B](../../INVESTMENT-ACCEPTANCE-139.md#d139-b) using only scoped synthetic fixtures:

Full USD40 cash evidence does not qualify ten units for disposal if only six are confirmed delivered. Keep four unresolved and place no sale.

**NotRun.** Record frozen inputs, exact observed output and unchanged unrelated owner state.
