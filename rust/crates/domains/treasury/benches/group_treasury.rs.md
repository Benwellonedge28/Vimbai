# Ownership

This file owns the group treasury contract for Treasury `benches`. The planned target `benches/group_treasury.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at pinned source line 1215.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Retain original records and exact units. Missing currency or ownership cannot be inferred from totals; keep historical behaviors under legacy flags and benchmark scoped synthetic data only. Measure group treasury in owned bounded fixtures with pinned source and output counts. Distinguish partial executions from qualified results.

A pooled reporting benchmark preserves legal entity or Book evidence boundaries without netting unavailable entities. Sampling does not move funds.

# Integration

```text
pinned legacy Treasury references and fixture workloads
   ↓
group treasury
   ↓
qualified compatibility and performance review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible group treasury work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MigrationBlocked`, `LegacyUnknown`, `IncompleteMeasure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `LegacyId`, `Scope`, `FiscalPeriod`, `Currency`, `Snapshot`, `MappingEdition`, `OriginalValue`, `VerificationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For three complete scoped Treasury snapshots, require exact coverage of each independent entity and correctly filtered aggregate set. Drop one entity and classify the benchmark incomplete, even if the other balances happen to sum to the expected total.

Original acceptance context: Apply [T](../TREASURY-ACCEPTANCE-157.md#t) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
