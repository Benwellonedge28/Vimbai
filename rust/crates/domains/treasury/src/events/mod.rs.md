# Ownership

This file owns the events module surface contract for Treasury `events`. The planned target `src/events/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 991.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Reported internal effect, posted Accounting result and independently verified external settlement are separate. Resume using original operation and same scope. Offline/relay ACK remains provisional; never repeat a qualified business effect. Expose declared child interfaces: `cash_movement_event.rs`, `currency_event.rs`, `funding_event.rs`, `liquidity_event.rs`, `policy_breach_event.rs`, `reservation_event.rs`, `settlement_event.rs`, `transfer_event.rs`, `treasury_event.rs`. Import is inert and cannot approve or move money.

Facade retains treasury_event identity and per-kind state, using source confirmation and explicit projection status; duplicate event observations do not duplicate cash records.

# Integration

```text
qualified source facts and original operation evidence
   ↓
events module surface
   ↓
reconciled Treasury views and owner receipts
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible events module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `ReceiptMissing`, `RevisionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `SourceReceipt`, `PolicyEdition`, `CommitSequence`, `Status`, `Currency`, `Fence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Event E derives from O1; replay E twice returns one event observation and no second recorded cash movement.

Apply [R](../../TREASURY-ACCEPTANCE-157.md#r) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
