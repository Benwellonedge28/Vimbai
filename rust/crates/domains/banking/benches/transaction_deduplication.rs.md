# Ownership

This file owns the transaction deduplication contract for Banking `benches`. The planned target `benches/transaction_deduplication.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 3275.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Measure actual accepted rows, memory and time; failed or incomplete runs cannot certify correctness or safe rollout. Only inert synthetic data. Measure transaction deduplication in owned bounded fixtures with pinned source and output counts. Distinguish partial executions from qualified results.

Deduplication groups by qualified original identity and distinguishes repeated equal-value transactions.

# Integration

```text
owned reproducible fixture workloads
   ↓
transaction deduplication
   ↓
performance qualification
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible transaction deduplication work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `BudgetExceeded`, `IncompleteRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Snapshot`, `Scope`, `Rows`, `PeakMemory`, `Budget`, `RunStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Three rows include two copies of ID A and one distinct ID B with the same amount; output count equals two.

Apply [W](../BANKING-ACCEPTANCE-157.md#w) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
