# Ownership

This file owns the treasury operations module surface contract for Treasury `treasury_operations`. The planned target `src/treasury_operations/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 942.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Reported internal effect, posted Accounting result and independently verified external settlement are separate. Resume using original operation and same scope. Offline/relay ACK remains provisional; never repeat a qualified business effect. Expose declared child interfaces: `operation_approval.rs`, `operation_cancellation.rs`, `operation_confirmation.rs`, `operation_failure.rs`, `operation_recovery.rs`, `operation_request.rs`, `operation_validation.rs`, `payment_instruction_reference.rs`, `settlement_instruction_reference.rs`. Import is inert and cannot approve or move money.

Facade exposes operation_request, operation_confirmation and operation_recovery as independently evidenced records; a lost response is never proof of no operation.

# Integration

```text
qualified source facts and original operation evidence
   ↓
treasury operations module surface
   ↓
reconciled Treasury views and owner receipts
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible treasury operations module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `ReceiptMissing`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `PolicyEdition`, `CommitSequence`, `Status`, `Currency`, `Fence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A fixture records O1 once then loses confirmation response; lookup original O1 once and report unresolved until receipt; no duplicate cash record or bank action.

Apply [R](../../TREASURY-ACCEPTANCE-157.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
