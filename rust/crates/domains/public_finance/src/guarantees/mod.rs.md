<!-- Src Guarantees interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `beneficiary_reference.rs`, `guarantee_authority.rs`, `guarantee_ceiling.rs`, `guarantee_classification.rs`, `guarantee_eligibility.rs`, `guarantee_expiry.rs`, `guarantee_exposure_reference.rs`, `guarantee_fee_reference.rs`, `guarantee_recovery_reference.rs`, `guarantee_reference.rs`, `guaranteed_obligation_reference.rs`. The pinned owner design declares `src/guarantees/mod.rs` at line 2200.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Do not initiate payment, borrowing or transfers. Distinguish estimated cash, restricted cash, availability, contingent exposure, recognized liability and settlement. Use approved FX with explicit direction for any converted presentation. Expose these declared child interfaces: `beneficiary_reference.rs`, `guarantee_authority.rs`, `guarantee_call_reference.rs`, `guarantee_ceiling.rs`, `guarantee_classification.rs`, `guarantee_eligibility.rs`, `guarantee_expiry.rs`, `guarantee_exposure_reference.rs`, `guarantee_fee_reference.rs`, `guarantee_recovery_reference.rs`, `guarantee_reference.rs`, `guaranteed_obligation_reference.rs`, `reconciliation.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `beneficiary_reference.rs`, `guarantee_authority.rs`, `guarantee_ceiling.rs`, `guarantee_classification.rs`, `guarantee_eligibility.rs`, `guarantee_expiry.rs`, `guarantee_exposure_reference.rs`, `guarantee_fee_reference.rs`, `guarantee_recovery_reference.rs`, `guarantee_reference.rs`, `guaranteed_obligation_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Treasury and Liabilities authoritative records
   ↓
Src Guarantees interface composition
   ↓
cash, exposure and funding review
~~~

# Scalability

No semantic limit is imposed on eligible guarantees module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CashUnverified`, `QuoteUnavailable`, `OutstandingExposure`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `InstrumentId`, `Currency`, `Maturity`, `CashRestriction`, `AuthorityReceipt`, `QuoteRef`, `SettlementEvidence`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 100 available and EUR 100 restricted remain separately scoped amounts; neither sums to 200 available nor permits a draw. A guarantee trigger remains exposure until the owner qualifies actual liability. For this module, compare closure over `beneficiary_reference.rs`, `guarantee_authority.rs`, `guarantee_ceiling.rs`, `guarantee_classification.rs`, `guarantee_eligibility.rs`, `guarantee_expiry.rs`, `guarantee_exposure_reference.rs`, `guarantee_fee_reference.rs`, `guarantee_recovery_reference.rs`, `guarantee_reference.rs`, `guaranteed_obligation_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
