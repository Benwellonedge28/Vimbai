<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `duplicate_exposure_resolution.rs`, `historical_balance_reconstruction.rs`, `ledger_receipt_reconciliation.rs`, `legacy_account_code.rs`, `legacy_ageing_value.rs`, `legacy_bad_debt_record.rs`, `legacy_debtor_record.rs`, `legacy_debtor_transaction.rs`, `legacy_doubtful_debtor.rs`, `legacy_doubtful_provision.rs`, `legacy_numeric_fallback.rs`, `legacy_provision_journal.rs`, `legacy_provision_policy.rs`, `legacy_rate.rs`, `legacy_recovery_journal.rs`, `legacy_refund_semantics.rs`, `legacy_risk_grade.rs`, `migration_receipt.rs`, `migration_validation.rs`, `unbalanced_journal_detection.rs`. The pinned owner design declares `src/migration/mod.rs` at line 2950.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Extraction or import returns candidate data. Preserve exact source and issued original; do not infer precision, counterparty match or financial state from text. Block migration on qualified identity or lifecycle disagreement, not only totals. Expose declared child interfaces: `duplicate_exposure_resolution.rs`, `historical_balance_reconstruction.rs`, `ledger_receipt_reconciliation.rs`, `legacy_account_code.rs`, `legacy_ageing_value.rs`, `legacy_bad_debt_record.rs`, `legacy_debtor_record.rs`, `legacy_debtor_transaction.rs`, `legacy_doubtful_debtor.rs`, `legacy_doubtful_provision.rs`, `legacy_numeric_fallback.rs`, `legacy_provision_journal.rs`, `legacy_provision_policy.rs`, `legacy_rate.rs`, `legacy_recovery_journal.rs`, `legacy_refund_semantics.rs`, `legacy_risk_grade.rs`, `migration_receipt.rs`, `migration_validation.rs`, `unbalanced_journal_detection.rs`. Import is inert and cannot approve or move money. Expose each previously verified child interface only in its declared role: `duplicate_exposure_resolution.rs`, `historical_balance_reconstruction.rs`, `ledger_receipt_reconciliation.rs`, `legacy_account_code.rs`, `legacy_ageing_value.rs`, `legacy_bad_debt_record.rs`, `legacy_debtor_record.rs`, `legacy_debtor_transaction.rs`, `legacy_doubtful_debtor.rs`, `legacy_doubtful_provision.rs`, `legacy_numeric_fallback.rs`, `legacy_provision_journal.rs`, `legacy_provision_policy.rs`, `legacy_rate.rs`, `legacy_recovery_journal.rs`, `legacy_refund_semantics.rs`, `legacy_risk_grade.rs`, `migration_receipt.rs`, `migration_validation.rs`, `unbalanced_journal_detection.rs`. Importing the group dispatches no work.

# Integration

~~~text
original source documents, historical records and mapping
   ↓
Src Migration module boundary
   ↓
reviewed intake or cutover
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `PrecisionUnknown`, `DocumentUnreviewed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceRef`, `LegacyId`, `Scope`, `OwnerRef`, `ExactAmount`, `Currency`, `MappingEdition`, `SourceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An OCR candidate amount is uncertain, so no receivable movement is accepted. Two snapshots with same totals but swapped debtors block cutover. In a synthetic composition fixture, import each previously qualified child (`duplicate_exposure_resolution.rs`, `historical_balance_reconstruction.rs`, `ledger_receipt_reconciliation.rs`, `legacy_account_code.rs`, `legacy_ageing_value.rs`, `legacy_bad_debt_record.rs`, `legacy_debtor_record.rs`, `legacy_debtor_transaction.rs`, `legacy_doubtful_debtor.rs`, `legacy_doubtful_provision.rs`, `legacy_numeric_fallback.rs`, `legacy_provision_journal.rs`, `legacy_provision_policy.rs`, `legacy_rate.rs`, `legacy_recovery_journal.rs`, `legacy_refund_semantics.rs`, `legacy_risk_grade.rs`, `migration_receipt.rs`, `migration_validation.rs`, `unbalanced_journal_detection.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
