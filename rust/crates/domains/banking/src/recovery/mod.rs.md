# Ownership

This file owns the recovery module surface contract for Banking `recovery`. The planned target `src/recovery/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 2572.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Persist effect and outcome atomically where supported. Offline receipts are provisional until validated against current source and grants. A timeout preserves unknown status and resolves through original identity before retry; use stable scopes and bounded native concurrency. Expose declared child interfaces: `authoritative_receipt_lookup.rs`, `incomplete_match_recovery.rs`, `interrupted_import.rs`, `interrupted_reconciliation.rs`, `interrupted_sync.rs`, `missing_statement_recovery.rs`, `provider_cursor_recovery.rs`, `recovery_checkpoint.rs`, `recovery_evidence.rs`, `uncertain_adjustment_outcome.rs`. Import is inert and cannot approve or move money.

# Integration

```text
qualified event/effect evidence and original operation
   ↓
recovery module surface
   ↓
durable banking replay and consistent reads
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `ReceiptConflict`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceCheckpoint`, `Fence`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [H](../../BANKING-ACCEPTANCE-157.md#h) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L2572) declares this planned module, not an active implementation. Extend [H](../../BANKING-ACCEPTANCE-157.md#h) using isolated synthetic fixtures only.

Look up lost reply by original ID. Without matching owner evidence result stays unknown, not a new mutation or inferred failure.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
