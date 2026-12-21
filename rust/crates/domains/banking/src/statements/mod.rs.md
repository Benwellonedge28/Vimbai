# Ownership

This file owns the statements module surface contract for Banking `statements`. The planned target `src/statements/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 889.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `bank_statement.rs`, `continuity/`, `evidence/`, `lifecycle/`, `statement_balance.rs`, `statement_currency.rs`, `statement_identity.rs`, `statement_line.rs`, `statement_metadata.rs`, `statement_period.rs`, `statement_sequence.rs`, `statement_source.rs`, `statement_totals.rs`, `statement_validation.rs`. Import is inert and cannot approve or move money.

A statement snapshot distinguishes original row count from accepted observations and incomplete parsing or pagination.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
statements module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible statements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two valid USD20 rows with distinct IDs plus one invalid row produce two separate observations, one rejection and incomplete coverage.

Apply [B](../../BANKING-ACCEPTANCE-157.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
