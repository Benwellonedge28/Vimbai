<!-- Taxation federated tax position contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the federated tax position contract for Taxation `distributed/aggregation`. The planned target `src/distributed/aggregation/federated_tax_position.rs` appears in the pinned master at source line 2772.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Keep federated tax position exact under approved basis, edition and source, and return explicit missing or undefined status; never insert a default amount or unknown rate.

# Integration

~~~text
original scoped operation, policy revision and qualified receipt
   ↓
Taxation federated tax position contract
   ↓
recoverable tax observations and cutover
~~~

# Scalability

No semantic limit is imposed on eligible federated tax position work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Restore one recorded result after a lost ACK with original ID; no duplicate assessment. A taxpayer-swapped pair with equal totals blocks cutover, preserving legacy records. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Compare an explicit exact zero federated tax position from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
