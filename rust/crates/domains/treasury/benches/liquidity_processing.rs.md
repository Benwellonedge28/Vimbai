# Ownership

This file owns the liquidity processing contract for Treasury `benches`. The planned target `benches/liquidity_processing.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at pinned source line 1213.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Retain original records and exact units. Missing currency or ownership cannot be inferred from totals; keep historical behaviors under legacy flags and benchmark scoped synthetic data only. Measure liquidity processing in owned bounded fixtures with pinned source and output counts. Distinguish partial executions from qualified results.

Benchmark projected and observed cashflow processing as distinguishable workload states; identical figures with different qualification must remain distinguishable before timing.

# Integration

```text
pinned legacy Treasury references and fixture workloads
   ↓
liquidity processing
   ↓
qualified compatibility and performance review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible liquidity processing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `LegacyUnknown`, `IncompleteMeasure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `FiscalPeriod`, `Currency`, `Snapshot`, `MappingEdition`, `OriginalValue`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare a modeled USD20 forecast flow and verified observed USD20 cash event. Preserve both classifications and original references before capturing throughput; do not treat duplicate forecast as additional available funds.

Original acceptance context: Apply [T](../TREASURY-ACCEPTANCE-157.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
