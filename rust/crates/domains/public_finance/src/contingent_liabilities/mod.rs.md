<!-- Src Contingent Liabilities composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contingent liabilities module surface and declared child composition, including `disaster_exposure_reference.rs`, `explicit_contingent_liability.rs`, `exposure_classification.rs`, `exposure_measurement_reference.rs`, `exposure_probability_reference.rs`, `exposure_reference.rs`, `financial_sector_exposure.rs`, `guarantee_exposure_reference.rs`, `implicit_fiscal_exposure.rs`, `legal_claim_reference.rs`, `partnership_exposure_reference.rs`, `public_enterprise_exposure.rs`, `verification.rs`. The pinned owner design declares `src/contingent_liabilities/mod.rs` at line 2239.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Do not initiate payment, borrowing or transfers. Distinguish estimated cash, restricted cash, availability, contingent exposure, recognized liability and settlement. Use approved FX with explicit direction for any converted presentation. Expose these declared child interfaces: `disaster_exposure_reference.rs`, `disclosure_requirement.rs`, `explicit_contingent_liability.rs`, `exposure_classification.rs`, `exposure_measurement_reference.rs`, `exposure_probability_reference.rs`, `exposure_reference.rs`, `financial_sector_exposure.rs`, `guarantee_exposure_reference.rs`, `implicit_fiscal_exposure.rs`, `legal_claim_reference.rs`, `partnership_exposure_reference.rs`, `public_enterprise_exposure.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Keep the previously verified interfaces `disaster_exposure_reference.rs`, `explicit_contingent_liability.rs`, `exposure_classification.rs`, `exposure_measurement_reference.rs`, `exposure_probability_reference.rs`, `exposure_reference.rs`, `financial_sector_exposure.rs`, `guarantee_exposure_reference.rs`, `implicit_fiscal_exposure.rs`, `legal_claim_reference.rs`, `partnership_exposure_reference.rs`, `public_enterprise_exposure.rs`, `verification.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Treasury and Liabilities authoritative records
   ↓
Src Contingent Liabilities composition boundary
   ↓
cash, exposure and funding review
~~~

# Scalability

No semantic limit is imposed on eligible contingent liabilities module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `CashUnverified`, `QuoteUnavailable`, `OutstandingExposure`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `InstrumentId`, `Currency`, `Maturity`, `CashRestriction`, `AuthorityReceipt`, `QuoteRef`, `SettlementEvidence`, `ExposureStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. USD 100 available and EUR 100 restricted remain separately scoped amounts; neither sums to 200 available nor permits a draw. A guarantee trigger remains exposure until the owner qualifies actual liability. Exercise the composition with the verified neighboring interfaces `disaster_exposure_reference.rs`, `explicit_contingent_liability.rs`, `exposure_classification.rs`, `exposure_measurement_reference.rs`, `exposure_probability_reference.rs`, `exposure_reference.rs`, `financial_sector_exposure.rs`, `guarantee_exposure_reference.rs`, `implicit_fiscal_exposure.rs`, `legal_claim_reference.rs`, `partnership_exposure_reference.rs`, `public_enterprise_exposure.rs`, `verification.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
