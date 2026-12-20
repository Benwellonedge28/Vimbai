<!-- Src Property interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actual_cash_value_reference.rs`, `building_coverage.rs`, `contents_coverage.rs`, `fire_coverage.rs`, `natural_peril_coverage.rs`, `property_claim.rs`, `property_policy.rs`, `replacement_cost_reference.rs`, `theft_coverage.rs`. The pinned owner design declares `src/property/mod.rs` at line 621.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Product-specific evidence determines eligibility under an approved edition; observation and payment remain separate. Expose only mapped local interfaces: `actual_cash_value_reference.rs`, `building_coverage.rs`, `contents_coverage.rs`, `fire_coverage.rs`, `natural_peril_coverage.rs`, `property_claim.rs`, `property_policy.rs`, `replacement_cost_reference.rs`, `theft_coverage.rs`. Importing the module does not advance a business state. Verify the declared composition of these previously qualified child contracts: `actual_cash_value_reference.rs`, `building_coverage.rs`, `contents_coverage.rs`, `fire_coverage.rs`, `natural_peril_coverage.rs`, `property_claim.rs`, `property_policy.rs`, `replacement_cost_reference.rs`, `theft_coverage.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
bound product edition and authorized event evidence
   ↓
Src Property interface composition
   ↓
product-specific adjudication
~~~

# Scalability

No semantic limit is imposed on eligible property module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EventOutOfScope`, `ObservationUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `policy_revision`, `covered_event_ref`, `occurrence_window`, `trigger_version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two conflicting observations straddle the bound parametric threshold. Preserve both and create no payable until the designated evidence owner resolves them. For this module, compare closure over `actual_cash_value_reference.rs`, `building_coverage.rs`, `contents_coverage.rs`, `fire_coverage.rs`, `natural_peril_coverage.rs`, `property_claim.rs`, `property_policy.rs`, `replacement_cost_reference.rs`, `theft_coverage.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
