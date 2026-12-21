<!-- Src Budget Execution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `budget_availability.rs`, `budget_consumption.rs`, `budget_execution.rs`, `execution_context.rs`, `execution_evidence.rs`, `execution_position.rs`, `execution_reconciliation.rs`, `execution_snapshot.rs`, `execution_watermark.rs`, `historical_execution.rs`, `incremental_execution.rs`. The pinned owner design declares `src/budget_execution/mod.rs` at line 1697.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Expose declared child interfaces: `budget_availability.rs`, `budget_consumption.rs`, `budget_execution.rs`, `execution_context.rs`, `execution_evidence.rs`, `execution_position.rs`, `execution_reconciliation.rs`, `execution_snapshot.rs`, `execution_watermark.rs`, `historical_execution.rs`, `incremental_execution.rs`. Importing them does not authorize a mutation. Verify the declared composition of these previously qualified child contracts: `budget_availability.rs`, `budget_consumption.rs`, `budget_execution.rs`, `execution_context.rs`, `execution_evidence.rs`, `execution_position.rs`, `execution_reconciliation.rs`, `execution_snapshot.rs`, `execution_watermark.rs`, `historical_execution.rs`, `incremental_execution.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved plan or qualified authority and original operation
   ↓
Src Budget Execution interface composition
   ↓
Budgeting durable quantitative controls
~~~

# Scalability

No semantic limit is imposed on eligible budget execution module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve USD 100, reserve USD 70 and move USD 30 of that reservation to spent. Committed becomes USD 40, spent USD 30 and available USD 30. A new USD 40 reserve fails, and retries cannot consume twice. For this module, compare closure over `budget_availability.rs`, `budget_consumption.rs`, `budget_execution.rs`, `execution_context.rs`, `execution_evidence.rs`, `execution_position.rs`, `execution_reconciliation.rs`, `execution_snapshot.rs`, `execution_watermark.rs`, `historical_execution.rs`, `incremental_execution.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
