# Ownership

This file owns the temporal module surface contract for Treasury `temporal`. The planned target `src/temporal/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at pinned source line 1015.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Reported internal effect, posted Accounting result and independently verified external settlement are separate. Resume using original operation and same scope. Offline/relay ACK remains provisional; never repeat a qualified business effect. Expose declared child interfaces: `as_of_cash_position.rs`, `as_of_liquidity.rs`, `backdated_operation.rs`, `effective_time.rs`, `historical_reconstruction.rs`, `recorded_time.rs`, `settlement_time.rs`, `value_date.rs`. Import is inert and cannot approve or move money.

Historical position and current observation are separate cuts.

# Integration

```text
qualified source facts and original operation evidence
   ↓
temporal module surface
   ↓
reconciled Treasury views and owner receipts
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible temporal module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `ReceiptMissing`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `PolicyEdition`, `CommitSequence`, `Status`, `Currency`, `Fence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read old fiscal-cut position after later import; equal balances but changed currency evidence must fail historic reconciliation, and original remains accessible. If an original synthetic movement reply was lost, read the original receipt once against its historical cut without a new movement.

Original acceptance context: Apply [R](../../TREASURY-ACCEPTANCE-157.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
