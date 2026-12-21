<!-- Deferred Accounting Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the deferred accounting binding contract for Receivables `offline`. The pinned owner design declares `src/offline/deferred_accounting_binding.rs` at line 2468.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Atomic owned movement and outcome are required before confirmation. Offline work is provisional; current scope and relevant record revision must qualify before effect. Resolve unknown outcomes by original operation, not duplicate retry. Carry deferred accounting binding with the exact named offline record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Deferred Accounting Binding evidence boundary
   ↓
durable receivable replay and authorized synchronization
~~~

# Scalability

No semantic limit is imposed on eligible deferred accounting binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SourceReceipt`, `OwnerEffectReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Apply a receipt, then lose reply. Recover by original operation and compare exact durable effect; duplicate retry cannot reduce balance again. At the deferred accounting binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry deferred accounting binding with the exact named offline record, original scope and owner status. Compare the independent source result, not an inferred write.
