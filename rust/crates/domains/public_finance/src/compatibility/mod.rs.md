<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_appropriation_contract.rs`, `legacy_classification_mapping.rs`, `legacy_fiscal_position_contract.rs`, `legacy_fund_contract.rs`, `legacy_sovereign_account_contract.rs`, `legacy_sovereign_debt_contract.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 3744.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Preserve original IDs, owner, fiscal year, currency and lifecycle state. Existing bounded or unknown-basis figures may be available as legacy, never as certified inputs. Stop activation on scope mismatch, ambiguous mapping or missing coverage. Expose these declared child interfaces: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_appropriation_contract.rs`, `legacy_classification_mapping.rs`, `legacy_fiscal_position_contract.rs`, `legacy_fund_contract.rs`, `legacy_sovereign_account_contract.rs`, `legacy_sovereign_debt_contract.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_appropriation_contract.rs`, `legacy_classification_mapping.rs`, `legacy_fiscal_position_contract.rs`, `legacy_fund_contract.rs`, `legacy_sovereign_account_contract.rs`, `legacy_sovereign_debt_contract.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
pinned legacy data and qualified original references
   ↓
Src Compatibility interface composition
   ↓
safe cutover and coverage checks
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MigrationBlocked`, `LegacyScopeUnknown`, `CoverageGap`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `LegacyId`, `Scope`, `OriginalCurrency`, `OriginalPeriod`, `MappingEdition`, `BeforeSnapshot`, `AfterSnapshot`, `VerificationStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two fiscal years carry USD 100 but one record is attached to the other year's fund. Equal total cannot qualify cutover; the old view stays available and unchanged. For this module, compare closure over `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_appropriation_contract.rs`, `legacy_classification_mapping.rs`, `legacy_fiscal_position_contract.rs`, `legacy_fund_contract.rs`, `legacy_sovereign_account_contract.rs`, `legacy_sovereign_debt_contract.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
