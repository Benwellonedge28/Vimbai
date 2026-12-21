<!-- Taxation registration reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the registration reference contract for Taxation `registration`. The planned target `src/registration/registration_reference.rs` appears in the pinned master at source line 805.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Keep taxpayer identity, registration status, statutory context, approved rule edition and filing mandate separate. Preserve effective and publication dates with qualified source. Repository fixtures are not current tax rules. Missing or conflicting authority evidence cannot select a default jurisdiction or rate. Keep registration reference exact under approved basis, edition and source, and return explicit missing or undefined status; never insert a default amount or unknown rate.

# Integration

~~~text
approved versioned rule sources and scoped authority references
   ↓
Taxation registration reference contract
   ↓
qualified determination context
~~~

# Scalability

No semantic limit is imposed on eligible registration reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageUnqualified`, `AuthorityAmbiguous`, `RegistrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxpayerId`, `AuthorityId`, `JurisdictionRef`, `EffectiveInterval`, `TaxPeriod`, `PackageEdition`, `EvidenceRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Same taxpayer reference exists across two scopes. Without qualified jurisdiction and effective rule edition, return unresolved context, not a generic rate or legal determination. Separate synthetic fixture: Reuse the display label of registration reference on a different exact identifier in a second owner namespace. The qualified first identifier stays distinct and the second cannot inherit its classification, relationship or authority.
