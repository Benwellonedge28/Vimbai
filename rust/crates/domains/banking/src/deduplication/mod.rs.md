# Ownership

This file owns the deduplication module surface contract for Banking `deduplication`. The planned target `src/deduplication/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1278.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `canonical_fingerprint.rs`, `cross_connection_duplicate.rs`, `duplicate_conflict.rs`, `duplicate_detection.rs`, `duplicate_evidence.rs`, `duplicate_resolution.rs`, `external_identity_match.rs`, `overlapping_feed.rs`, `probable_duplicate.rs`, `statement_duplicate.rs`, `transaction_duplicate.rs`. Import is inert and cannot approve or move money.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
deduplication module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible deduplication module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CurrencyMismatch`, `DuplicateConflict`, `IncompleteStatement`, `RowInvalid`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `ImportId`, `RowId`, `AccountRef`, `ExternalRecordId`, `ExactAmount`, `Currency`, `StatementEdition`, `ValueDate`, `BookingDate`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [B](../../BANKING-ACCEPTANCE-157.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L1278) declares this planned module, not an active implementation. Extend [B](../../BANKING-ACCEPTANCE-157.md#b) using isolated synthetic fixtures only.

Exact provider identity controls replay, not amount. Retain two matching USD20 values with distinct identities; continuation gap remains visible.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
