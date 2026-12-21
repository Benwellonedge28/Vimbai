# Ownership

This file owns the normalisation module surface contract for Banking `normalisation`. The planned target `src/normalisation/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1244.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Keep original source bytes/reference, row occurrence, exact currency and date roles; reject malformed rows without silently accepting an incomplete statement. Deduplicate using qualified transaction identity, not matching amount/date, and preserve repeat payments with distinct IDs. Expose declared child interfaces: `amount_normalisation.rs`, `counterparty_normalisation.rs`, `currency_normalisation.rs`, `date_normalisation.rs`, `description_normalisation.rs`, `identifier_normalisation.rs`, `normalisation_evidence.rs`, `normalisation_pipeline.rs`, `normalisation_profile.rs`, `reference_normalisation.rs`, `sign_normalisation.rs`, `status_normalisation.rs`. Import is inert and cannot approve or move money.

# Integration

```text
authorized bank-source snapshots and reviewed imports
   ↓
normalisation module surface
   ↓
versioned external observation intake
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible normalisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L1244) declares this planned module, not an active implementation. Extend [B](../../BANKING-ACCEPTANCE-157.md#b) using isolated synthetic fixtures only.

Same displayed amount and date under two independent provider IDs normalize to two scoped observations. Missing currency stays unqualified, not a default.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
