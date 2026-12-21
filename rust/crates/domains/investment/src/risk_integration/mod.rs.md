# Ownership

This file owns the risk integration module surface contract in Investment `risk_integration`. Planned Rust target: `src/risk_integration/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 752. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `concentration_risk_result`, `credit_risk_result`, `expected_shortfall_result`, `investment_risk_profile`, `liquidity_risk_result`, `risk_breach`, `risk_budget`, `risk_capacity_reference`, `risk_limit_monitoring`, `risk_tolerance_reference`, `stress_test_result`, `value_at_risk_result`, `volatility_result`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Risk owner and approved investment scope
   ↓
risk integration module surface
   ↓
Investment risk review
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible risk integration records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by model and approval editions followed by stable scenario ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Isolate scenarios; do not permit output to route orders, modify holdings or silently relax constraints.

# Errors

Use typed Infeasible / AuthorityDenied / IncompatibleBasis / ProvisionalOnly outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `risk_ref`, `measure`, `model_rev`, `period`, `status`, `coverage`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

See [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) (NotRun). Compare mandate-breach and unavailable states; assert every scenario remains non-executing. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L752) declares this planned module, not an active implementation. Extend [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) using isolated synthetic fixtures only.

Qualified USD35 exposure against USD100 and 30% limit breaches. Missing denominator yields unresolved, and no rebalance or order follows.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
