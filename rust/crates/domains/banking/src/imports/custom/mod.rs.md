# Ownership

This file owns the imports / custom module surface contract for Banking `imports/custom`. The planned target `src/imports/custom/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 1209.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `column_mapping.rs`, `custom_import_profile.rs`, `field_transformation.rs`, `mapping_validation.rs`. Import is inert and cannot approve or move money.

Custom mapping requires an explicit source-column edition and distinguishes mandatory missing fields from zero.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
imports / custom module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible imports / custom module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A mapped source omits currency while amount is 0; it yields RowInvalid, not a zero-value accepted USD row.

Apply [B](../../../BANKING-ACCEPTANCE-157.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
