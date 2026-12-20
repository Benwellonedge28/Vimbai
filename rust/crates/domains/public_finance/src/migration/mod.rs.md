<!-- Src Migration module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named migration module interfaces, including `appropriation_authority_mapping.rs`, `currency_validation.rs`, `cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `fiscal_position_mapping.rs`, `fund_mandate_mapping.rs`, `historical_snapshot_reconstruction.rs`, `institutional_identity_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `opening_authority_reconciliation.rs`, `reconciliation.rs`, `sovereign_account_reference_mapping.rs`, `sovereign_debt_reference_mapping.rs`. The pinned owner design declares `src/migration/mod.rs` at line 3760.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Preserve original IDs, owner, fiscal year, currency and lifecycle state. Existing bounded or unknown-basis figures may be available as legacy, never as certified inputs. Stop activation on scope mismatch, ambiguous mapping or missing coverage. Expose these declared child interfaces: `appropriation_authority_mapping.rs`, `currency_validation.rs`, `cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `fiscal_position_mapping.rs`, `fund_mandate_mapping.rs`, `historical_snapshot_reconstruction.rs`, `institutional_identity_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `opening_authority_reconciliation.rs`, `reconciliation.rs`, `sovereign_account_reference_mapping.rs`, `sovereign_debt_reference_mapping.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `appropriation_authority_mapping.rs`, `currency_validation.rs`, `cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `fiscal_position_mapping.rs`, `fund_mandate_mapping.rs`, `historical_snapshot_reconstruction.rs`, `institutional_identity_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `opening_authority_reconciliation.rs`, `reconciliation.rs`, `sovereign_account_reference_mapping.rs`, `sovereign_debt_reference_mapping.rs`. Importing the group dispatches no work.

# Integration

~~~text
pinned legacy data and qualified original references
   ↓
Src Migration module boundary
   ↓
safe cutover and coverage checks
~~~

# Scalability

No semantic limit is imposed on eligible migration module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MigrationBlocked`, `LegacyScopeUnknown`, `CoverageGap`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `LegacyId`, `Scope`, `OriginalCurrency`, `OriginalPeriod`, `MappingEdition`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two fiscal years carry USD 100 but one record is attached to the other year's fund. Equal total cannot qualify cutover; the old view stays available and unchanged. In a synthetic composition fixture, import each previously qualified child (`appropriation_authority_mapping.rs`, `currency_validation.rs`, `cutover_verification.rs`, `discrepancy_quarantine.rs`, `duplicate_detection.rs`, `fiscal_position_mapping.rs`, `fund_mandate_mapping.rs`, `historical_snapshot_reconstruction.rs`, `institutional_identity_mapping.rs`, `migration_checkpoint.rs`, `migration_plan.rs`, `migration_validation.rs`, `opening_authority_reconciliation.rs`, `reconciliation.rs`, `sovereign_account_reference_mapping.rs`, `sovereign_debt_reference_mapping.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
