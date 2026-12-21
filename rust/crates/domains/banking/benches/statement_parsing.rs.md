# Ownership

This file owns the statement parsing contract for Banking `benches`. The planned target `benches/statement_parsing.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 3272.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Measure actual accepted rows, memory and time; failed or incomplete runs cannot certify correctness or safe rollout. Only inert synthetic data. Measure statement parsing in owned bounded fixtures with pinned source and output counts. Distinguish partial executions from qualified results.

Benchmark counts valid decoded rows separately from malformed rows and preserves original source identity.

# Integration

```text
owned reproducible fixture workloads
   ↓
statement parsing
   ↓
performance qualification
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible statement parsing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `FixtureInvalid`, `BudgetExceeded`, `IncompleteRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FixtureId`, `Snapshot`, `Scope`, `Rows`, `PeakMemory`, `Budget`, `RunStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic statement with ten valid rows and one malformed row reports ten decoded plus one error and never a complete accepted statement.

Apply [W](../BANKING-ACCEPTANCE-157.md#w) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
