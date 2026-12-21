# Ownership

This file owns the bank feed / synchronisation module surface contract for Banking `bank_feed/synchronisation`. The planned target `src/bank_feed/synchronisation/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 1010.

Exact planned location: [pinned master](../../../BANKING-DESIGN.md) line 1010; design only, not implementation or execution evidence.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `feed_gap_recovery.rs`, `feed_sync_receipt.rs`, `feed_sync_request.rs`, `feed_sync_session.rs`, `historical_sync.rs`, `incremental_sync.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: A feed sync request, observed session, gap status and receipt stay independently labeled. Exact direct child contracts: `feed_gap_recovery.rs`, `feed_sync_receipt.rs`, `feed_sync_request.rs`, `feed_sync_session.rs`, `historical_sync.rs`, `incremental_sync.rs`. This is a future child design only; the existing flat module remains the sole active implementation until independently reviewed atomic compatibility migration.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
bank feed / synchronisation module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible bank feed / synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Session S1 has observation through row 7 but expects row 8; gap remains outstanding and receipt cannot imply a complete statement.

Apply [B](../../../BANKING-ACCEPTANCE-157.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
