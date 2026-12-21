# Ownership

This file owns the currency exposure contract for Treasury `benches`. The planned target `benches/currency_exposure.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at pinned source line 1214.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Retain original records and exact units. Missing currency or ownership cannot be inferred from totals; keep historical behaviors under legacy flags and benchmark scoped synthetic data only. Measure currency exposure in owned bounded fixtures with pinned source and output counts. Distinguish partial executions from qualified results.

Measure unhedged exposure aggregation only over supplied qualified records at identical scope and date, with no orders, recommendations or trades.

# Integration

```text
pinned legacy Treasury references and fixture workloads
   ↓
currency exposure
   ↓
qualified compatibility and performance review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible currency exposure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `LegacyUnknown`, `IncompleteMeasure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `FiscalPeriod`, `Currency`, `Snapshot`, `MappingEdition`, `OriginalValue`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Use two approved same-currency obligations of USD12 and USD8 and affirm synthetic exposure USD20. Add a replayed identical owner reference and ensure its contribution stays once before capturing times.

Original acceptance context: Apply [T](../TREASURY-ACCEPTANCE-157.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
