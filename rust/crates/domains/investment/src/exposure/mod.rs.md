# Ownership

This file owns the exposure module surface contract in Investment `exposure`. Planned Rust target: `src/exposure/mod.rs`. See pinned [Investment design](../../INVESTMENT-DESIGN.md) at source line 736. This target is not implemented at the pin.

# Does not own

This file does not own authentication, Book permissions, Legal or Accounting determination, custody or movement of money, Ledger posting, or edits to authoritative external records. This is a non-custodial record boundary, not a broker, advisor, calculation engine or another Accounting system.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `commodity_exposure`, `counterparty_exposure`, `currency_exposure`, `exposure_snapshot`, `factor_exposure_reference`, `geographic_exposure`, `gross_exposure`, `interest_rate_exposure`, `issuer_exposure`, `leverage_exposure`, `lookthrough_exposure`, `net_exposure`, `sector_exposure`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Planned, externally executed, settled, recognized, posted and scenario amounts are distinct. Use Common exact Money and explicit approved conversion where applicable.

# Integration

```text
Qualified positions and approved classification
   ↓
exposure module surface
   ↓
Exposure projections
```

Require original intent plus matched versioned evidence. Acknowledge intake separately from applied state and confirmed independent outcomes.

# Scalability

No semantic limit is imposed on eligible exposure records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by snapshot edition, measure revision then compatible instrument or segment ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Use bounded authorized observation pages, and keep inaccessible or stale data out of qualified outputs.

# Errors

Use typed Incomparable / DenominatorUndefined / EvidenceMissing / CoverageIncomplete outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `instrument_ref`, `measure`, `unit`, `exposure_scope`, `source_rev`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

Retain [D139-C](../../INVESTMENT-ACCEPTANCE-139.md#d139-c) as related regression evidence. Primary module case: [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) (NotRun). Remove one value or change basis while matching display totals; qualify only comparable covered results. Assert the precise invariant above and check both prior and resulting committed state.

## Module-specific acceptance gate

[Exact owning implementation layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L736). This file documents a planned module, not current runtime behavior. Extend [D139-D](../../INVESTMENT-ACCEPTANCE-139.md#d139-d) with an isolated synthetic fixture:

Measure USD35 issuer concentration against fully covered USD100 and compare 35% with the 30% threshold. Missing denominator leaves breach unresolved; comparison sends no rebalance order.

**NotRun.** Record the frozen input and result and verify that unrelated owners remain unchanged.
