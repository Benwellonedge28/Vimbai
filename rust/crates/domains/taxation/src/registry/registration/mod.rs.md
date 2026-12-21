<!-- Src Registry Registration interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `definition_registration.rs`, `definition_validation.rs`, `dependency_validation.rs`, `duplicate_definition_guard.rs`, `registration_receipt.rs`. The pinned owner design declares `src/registry/registration/mod.rs` at line 496.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Keep taxpayer identity, registration status, statutory context, approved rule edition and filing mandate separate. Preserve effective and publication dates with qualified source. Repository fixtures are not current tax rules. Missing or conflicting authority evidence cannot select a default jurisdiction or rate. Expose mapped local interfaces: `definition_registration.rs`, `definition_validation.rs`, `dependency_validation.rs`, `duplicate_definition_guard.rs`, `registration_receipt.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `definition_registration.rs`, `definition_validation.rs`, `dependency_validation.rs`, `duplicate_definition_guard.rs`, `registration_receipt.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved versioned rule sources and scoped authority references
   ↓
Src Registry Registration interface composition
   ↓
qualified determination context
~~~

# Scalability

No semantic limit is imposed on eligible registry / registration module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageUnqualified`, `AuthorityAmbiguous`, `RegistrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxpayerId`, `AuthorityId`, `JurisdictionRef`, `EffectiveInterval`, `TaxPeriod`, `PackageEdition`, `EvidenceRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same taxpayer reference exists across two scopes. Without qualified jurisdiction and effective rule edition, return unresolved context, not a generic rate or legal determination. For this module, compare closure over `definition_registration.rs`, `definition_validation.rs`, `dependency_validation.rs`, `duplicate_definition_guard.rs`, `registration_receipt.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
