# Ownership

This file owns the local receivable registration contract for Receivables `offline`. The planned target `src/offline/local_receivable_registration.rs` appears in the [pinned master](../../RECEIVABLES-DESIGN.md) at source line 2457.

# Does not own

This file does not own billing/issue authority, bank observations, provider settlement, Accounting recognition, Ledger posting, grants or external collection. It never moves money.

# Invariants

Atomic owned movement and outcome are required before confirmation. Offline work is provisional; current scope and relevant record revision must qualify before effect. Resolve unknown outcomes by original operation, not duplicate retry. For local receivable registration, preserve exact numeric value, named basis and required currency pair. Unknown, undefined and known zero are different states.

Keep offline proposed record and stable original operation ID distinct from independently accepted record.

# Integration

```text
original scoped operation and qualified owner receipts
   ↓
local receivable registration
   ↓
durable receivable replay and authorized synchronization
```

Preserve original scoped source and exact evidence; observation, external settlement, accepted allocation and durable posting are distinct.

# Scalability

No semantic limit is imposed on eligible local receivable registration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SourceReceipt`, `OwnerEffectReceipt`, `Outcome`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An offline USD10 registration replayed twice remains one provisional operation; no posted balance claimed.

Apply [K](../../RECEIVABLES-ACCEPTANCE-158.md#k) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
