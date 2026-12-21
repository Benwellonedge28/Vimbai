# Ownership

This file owns the offline module surface contract for Treasury `offline`. The planned target `src/offline/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 1110.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Reported internal effect, posted Accounting result and independently verified external settlement are separate. Resume using original operation and same scope. Offline/relay ACK remains provisional; never repeat a qualified business effect. Expose declared child interfaces: `cached_cash_position.rs`, `cached_market_observations.rs`, `conflict_resolution_rules.rs`, `offline_cash_record.rs`, `offline_forecast.rs`, `offline_policy_evaluation.rs`, `pending_confirmation.rs`, `provisional_transfer.rs`. Import is inert and cannot approve or move money.

Facade separates cached_cash_position, offline_cash_record and pending_confirmation; offline local data does not have durable external authority.

# Integration

```text
qualified source facts and original operation evidence
   ↓
offline module surface
   ↓
reconciled Treasury views and owner receipts
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible offline module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `ReceiptMissing`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `PolicyEdition`, `CommitSequence`, `Status`, `Currency`, `Fence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Snapshot USD100 and a new provisional USD20 record remain separately displayed; lost reply on resumption refers to original record without duplicating it.

Apply [R](../../TREASURY-ACCEPTANCE-157.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
