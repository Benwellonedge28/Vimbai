<!-- Src Rights Property interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `disposal_rights.rs`, `enjoyment_rights.rs`, `exclusion_rights.rs`, `possession_rights.rs`, `usage_rights.rs`. The pinned owner design declares `src/rights/property/mod.rs` at line 328.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `disposal_rights`, `enjoyment_rights`, `exclusion_rights`, `possession_rights`, `usage_rights`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `disposal_rights.rs`, `enjoyment_rights.rs`, `exclusion_rights.rs`, `possession_rights.rs`, `usage_rights.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Qualified title and rights evidence
   ↓
Src Rights Property interface composition
   ↓
Ownership property rights view
~~~

# Scalability

No semantic limit is imposed on eligible rights/property records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by effective date, right and policy revision, stable exercise ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Check exact exercisable balance under current revision and use only approved owner assumptions for scenarios.

# Errors

Use typed RightNotApplicable / RestrictionActive / StaleTerms / OverExercise outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `object_ref`, `interest_ref`, `right_kind`, `scope`, `valid_interval`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Rights and exercise (NotRun). One interest has economic rights without ordinary vote and an independently confirmed reserved-matter consent right. Do not deny the reserved right based only on ordinary vote policy. In a separate employee grant, trigger award, vest and exercise independently; only confirmed issuance changes outstanding units. A revocation or stale record-date revision prevents new application, not reading historic qualified outcomes. For this module, compare closure over `disposal_rights.rs`, `enjoyment_rights.rs`, `exclusion_rights.rs`, `possession_rights.rs`, `usage_rights.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
