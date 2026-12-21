# Ownership

This file owns the lib contract for Market Data `src`. The planned target `src/lib.rs` appears in the [pinned master](../MARKET-DATA-DESIGN.md) at source line 354.

Exact planned placement: [pinned master](../MARKET-DATA-DESIGN.md) at source line 354; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. For lib, bind the src record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Reconciliation rule: Market-data facade retains source quote kind, edition and provenance coverage independently of any trade observation. Named direct root contracts: `benchmarks/mod.rs`, `candles/mod.rs`, `commodities/mod.rs`, `compatibility/mod.rs`, `corporate_actions/mod.rs`, `curves/mod.rs`, `custom/mod.rs`, `derivatives/mod.rs`, `diagnostics/mod.rs`, `digital_assets/mod.rs`, `discovery/mod.rs`, `economic_indicators/mod.rs`, `environmental/mod.rs`, `equities/mod.rs`, `error.rs`, `fixed_income/mod.rs`, `foreign_exchange/mod.rs`, `freshness/mod.rs`, `funds/mod.rs`, `historical/mod.rs`, `identity/mod.rs`, `indices/mod.rs`, `ingestion/mod.rs`, `instruments/mod.rs`, `integrity/mod.rs`, `interest_rates/mod.rs`, `interoperability/mod.rs`, `licensing/mod.rs`, `local_markets/mod.rs`, `markets/mod.rs`, `normalisation/mod.rs`, `observation/mod.rs`, `offline/mod.rs`, `order_books/mod.rs`, `prices/mod.rs`, `property/mod.rs`, `provenance/mod.rs`, `providers/mod.rs`, `quality/mod.rs`, `quotes/mod.rs`, `registry/mod.rs`, `repository/mod.rs`, `resolution/mod.rs`, `sources/mod.rs`, `streaming/mod.rs`, `temporal/mod.rs`, `time_series/mod.rs`, `trades/mod.rs`, `updates/mod.rs`, `validation/mod.rs`, `venues/mod.rs`, `volatility/mod.rs`.

# Integration

```text
authorized source inventory and canonical instrument references
   ↓
lib
   ↓
observation intake and scoped consumers
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two fictional quote references share display price but source and cutoff differ; preserve both descriptors and no trade claim.

Apply [M01](../MARKET-DATA-ACCEPTANCE-166.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
