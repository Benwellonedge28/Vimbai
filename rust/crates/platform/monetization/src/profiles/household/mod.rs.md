<!-- Src Profiles Household interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capabilities/mod.rs`, `catalogue/mod.rs`, `descriptor.rs`, `integration/mod.rs`, `policies/mod.rs`, `profile.rs`, `resources/mod.rs`, `validation.rs`. The pinned owner design declares `src/profiles/household/mod.rs` at line 567.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. Expose the mapped local interfaces: `capabilities/`, `catalogue/`, `descriptor.rs`, `integration/`, `policies/`, `profile.rs`, `registration.rs`, `resources/`, `validation.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `capabilities/mod.rs`, `catalogue/mod.rs`, `descriptor.rs`, `integration/mod.rs`, `policies/mod.rs`, `profile.rs`, `resources/mod.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Src Profiles Household interface composition
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible profiles / household module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With Household active show only its offers; switching to Personal Basic does not present Household prices or activate budgeting or cloud backup. For this module, compare closure over `capabilities/mod.rs`, `catalogue/mod.rs`, `descriptor.rs`, `integration/mod.rs`, `policies/mod.rs`, `profile.rs`, `resources/mod.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
