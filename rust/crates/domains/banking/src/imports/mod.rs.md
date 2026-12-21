# Ownership

This file owns the imports module surface contract for Banking `imports`. The planned target `src/imports/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1164.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `custom/`, `documents/`, `format_detection.rs`, `import_checkpoint.rs`, `import_error.rs`, `import_format.rs`, `import_mapping.rs`, `import_receipt.rs`, `import_request.rs`, `import_session.rs`, `import_validation.rs`, `iso20022/`, `structured/`, `swift/`. Import is inert and cannot approve or move money.

The import facade reports committed accepted rows, rejected rows and incomplete source continuations separately.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
imports module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible imports module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A four-row source has one malformed row and missing next page; report three decoded observations, one rejection and incomplete coverage rather than complete.

Apply [B](../../BANKING-ACCEPTANCE-157.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
