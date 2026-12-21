# Ownership

This file owns the digital assets module surface contract for Market Data `digital_assets`. The planned target `src/digital_assets/mod.rs` appears in the [pinned master](../../MARKET-DATA-DESIGN.md) at source line 572.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. Expose only the mapped local interfaces: `decentralised_market_quote.rs`, `digital_asset_quote.rs`, `network_reference.rs`, `stablecoin_quote.rs`, `token_price.rs`, `trading_pair.rs`. Importing the module makes no provider call and records no financial effect.

Compose source-qualified digital asset descriptors, pair identities and quote kinds without making any custody or execution assertions.

# Integration

```text
versioned specialist source snapshots
   ↓
digital assets module surface
   ↓
authorized market references
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible digital assets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic asset has venue A quote and unresolved network reference; report quoted amount and missing network coverage independently.

Apply [M03](../../MARKET-DATA-ACCEPTANCE-166.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
