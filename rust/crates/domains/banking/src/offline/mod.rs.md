# Ownership

This file owns the offline module surface contract for Banking `offline`. The planned target `src/offline/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2593.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Persist effect and outcome atomically where supported. Offline receipts are provisional until validated against current source and grants. A timeout preserves unknown status and resolves through original identity before retry; use stable scopes and bounded native concurrency. Expose declared child interfaces: `local_account_registry.rs`, `local_balance_snapshot.rs`, `local_match_review.rs`, `local_reconciliation.rs`, `local_statement_import.rs`, `local_transaction_observation.rs`, `offline_authority_reference.rs`, `offline_banking_context.rs`, `offline_recovery.rs`, `pending_provider_sync.rs`, `pending_remote_confirmation.rs`. Import is inert and cannot approve or move money.

Expose provisional observation intake and recovery of the original operation separately from accepted reconciliation.

# Integration

```text
qualified event/effect evidence and original operation
   ↓
offline module surface
   ↓
durable banking replay and consistent reads
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ReceiptConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceCheckpoint`, `Fence`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A queued local import Q with two rows on reconnect returns one durable import receipt for Q when independently verified, not a second import record.

Apply [H](../../BANKING-ACCEPTANCE-157.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
