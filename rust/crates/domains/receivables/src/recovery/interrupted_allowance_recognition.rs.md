<!-- Receivables interrupted allowance recognition contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the interrupted allowance recognition contract for Receivables `recovery`. The planned target `src/recovery/interrupted_allowance_recognition.rs` appears in the pinned master at source line 2605.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Atomic owned movement and outcome are required before confirmation. Offline work is provisional; current scope and relevant record revision must qualify before effect. Resolve unknown outcomes by original operation, not duplicate retry. For interrupted allowance recognition, compare original scoped operation and immutable payload, then reconcile actual persisted effects before retry. Timeout and request acceptance cannot certify completion.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Receivables interrupted allowance recognition contract
   ↓
durable receivable replay and authorized synchronization
~~~

# Scalability

No semantic limit is imposed on eligible interrupted allowance recognition work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SourceReceipt`, `OwnerEffectReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again. Verify the interrupted allowance recognition result tracks its own scoped evidence; an unavailable owner result stays unresolved.
