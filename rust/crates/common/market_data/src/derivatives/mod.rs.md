# Ownership

This file owns the derivatives module surface contract for Market Data `derivatives`. The planned target `src/derivatives/mod.rs` appears in the [pinned master](../../MARKET-DATA-DESIGN.md) at source line 536.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Distinguish adjusted versus unadjusted, expected versus observed, explicitly inverted pairs and one-off actions. Rates cannot be invented for unsupported symbols. Expose only the mapped local interfaces: `contract_month.rs`, `forward_quote.rs`, `futures_quote.rs`, `futures_settlement.rs`, `open_interest.rs`, `option_premium.rs`, `option_quote.rs`, `quoted_volatility.rs`, `swap_quote.rs`. Importing the module makes no provider call and records no financial effect.

Compose all derivative observation kinds with their independent instrument scope, provenance and record classification; no quote creates execution evidence.

# Integration

```text
versioned specialist source snapshots
   ↓
derivatives module surface
   ↓
authorized market references
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible derivatives module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedPair`, `UnknownActionBasis`, `StaleObservation`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `series_id`, `event_kind`, `value_unit`, `basis_ref`, `observation_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic futures quote and settlement-price publication share an amount but have different IDs and types; both remain distinct with no financial effect.

Apply [M03](../../MARKET-DATA-ACCEPTANCE-166.md#m03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
