<!-- Src Rights Economic interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_return_rights.rs`, `distribution_rights.rs`, `dividend_rights.rs`, `income_rights.rs`, `liquidation_rights.rs`, `profit_sharing.rs`. The pinned owner design declares `src/rights/economic/mod.rs` at line 309.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `capital_return_rights`, `distribution_rights`, `dividend_rights`, `income_rights`, `liquidation_rights`, `profit_sharing`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `capital_return_rights.rs`, `distribution_rights.rs`, `dividend_rights.rs`, `income_rights.rs`, `liquidation_rights.rs`, `profit_sharing.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Issuer-approved economic terms
   ↓
Src Rights Economic interface composition
   ↓
Ownership entitlement inputs
~~~

# Scalability

No semantic limit is imposed on eligible rights/economic records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective date, right and policy revision, stable exercise ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check exact exercisable balance under current revision and use only approved owner assumptions for scenarios.

# Errors

Use typed RightNotApplicable / RestrictionActive / StaleTerms / OverExercise outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `interest_ref`, `right_kind`, `class_ref`, `record_date`, `eligible_basis`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Rights and exercise (NotRun). One interest has economic rights without ordinary vote and an independently confirmed reserved-matter consent right. Do not deny the reserved right based only on ordinary vote policy. In a separate employee grant, trigger award, vest and exercise independently; only confirmed issuance changes outstanding units. A revocation or stale record-date revision prevents new application, not reading historic qualified outcomes. For this module, compare closure over `capital_return_rights.rs`, `distribution_rights.rs`, `dividend_rights.rs`, `income_rights.rs`, `liquidation_rights.rs`, `profit_sharing.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
