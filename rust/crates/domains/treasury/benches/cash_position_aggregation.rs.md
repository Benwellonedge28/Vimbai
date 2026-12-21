# Ownership

This file owns the cash position aggregation contract for Treasury `benches`. The planned target `benches/cash_position_aggregation.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at pinned source line 1210.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Retain original records and exact units. Missing currency or ownership cannot be inferred from totals; keep historical behaviors under legacy flags and benchmark scoped synthetic data only. Measure cash position aggregation in owned bounded fixtures with pinned source and output counts. Distinguish partial executions from qualified results.

Benchmark confirmed same-cut scoped cash position projection separately from unavailable, partial, or unverified balances. Native currencies must not be summed before approved conversion.

# Integration

```text
pinned legacy Treasury references and fixture workloads
   ↓
cash position aggregation
   ↓
qualified compatibility and performance review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible cash position aggregation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `LegacyUnknown`, `IncompleteMeasure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `FiscalPeriod`, `Currency`, `Snapshot`, `MappingEdition`, `OriginalValue`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Use USD10 and EUR10 and present two balances before measuring; with approved EUR→USD 1.25 a reporting view may show USD22.50 while preserving originals. Remove the quote and require native basket before timing.

Original acceptance context: Apply [T](../TREASURY-ACCEPTANCE-157.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
