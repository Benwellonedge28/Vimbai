# Ownership

This file owns the bank feed / ingestion module surface contract for Banking `bank_feed/ingestion`. The planned target `src/bank_feed/ingestion/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 981.

Exact planned location: [pinned master](../../../BANKING-DESIGN.md) line 981; design only, not implementation or execution evidence.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `ingestion_checkpoint.rs`, `ingestion_pipeline.rs`, `ingestion_receipt.rs`, `ingestion_request.rs`, `ingestion_validation.rs`, `normalised_observation.rs`, `raw_observation.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: The planned ingestion facade exposes distinct raw observations, normalization and receipt descriptors, keeping receipt separate from durable posting. Exact direct child contracts: `ingestion_checkpoint.rs`, `ingestion_pipeline.rs`, `ingestion_receipt.rs`, `ingestion_request.rs`, `ingestion_validation.rs`, `normalised_observation.rs`, `raw_observation.rs`. This is a future child design only; the existing flat module remains the sole active implementation until independently reviewed atomic compatibility migration.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
bank feed / ingestion module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible bank feed / ingestion module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Raw row R1 is supplied, normalized candidate N1 exists, and receipt is absent; view distinguishes raw, normalized and pending receipt records.

Apply [B](../../../BANKING-ACCEPTANCE-157.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
