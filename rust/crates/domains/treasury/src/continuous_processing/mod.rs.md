# Ownership

This file owns the continuous processing module surface contract for Treasury `continuous_processing`. The planned target `src/continuous_processing/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 1026.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Reported internal effect, posted Accounting result and independently verified external settlement are separate. Resume using original operation and same scope. Offline/relay ACK remains provisional; never repeat a qualified business effect. Expose declared child interfaces: `incremental_cash_position.rs`, `incremental_exposure.rs`, `incremental_forecast.rs`, `incremental_funding_position.rs`, `incremental_liquidity.rs`, `incremental_policy_evaluation.rs`, `processing_watermark.rs`, `projection_recovery.rs`. Import is inert and cannot approve or move money.

Facade binds processing_watermark and projection_recovery to immutable source record identity and exact observation coverage.

# Integration

```text
qualified source facts and original operation evidence
   ↓
continuous processing module surface
   ↓
reconciled Treasury views and owner receipts
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible continuous processing module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `ReceiptMissing`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `PolicyEdition`, `CommitSequence`, `Status`, `Currency`, `Fence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture processes O1 then loses response, repeats O1 at same watermark and adds no duplicate amount; missing O2 keeps coverage incomplete.

Apply [R](../../TREASURY-ACCEPTANCE-157.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
