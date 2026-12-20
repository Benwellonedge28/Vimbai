<!-- Taxation provincial jurisdiction contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the provincial jurisdiction contract for Taxation `jurisdictions/territorial`. The planned target `src/jurisdictions/territorial/provincial_jurisdiction.rs` appears in the pinned master at source line 539.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Keep taxpayer identity, registration status, statutory context, approved rule edition and filing mandate separate. Preserve effective and publication dates with qualified source. Repository fixtures are not current tax rules. Missing or conflicting authority evidence cannot select a default jurisdiction or rate. Pin qualified owner and effective edition for provincial jurisdiction. A program label, simulated result or stale approval cannot settle legal meaning or create a grant.

# Integration

~~~text
approved versioned rule sources and scoped authority references
   ↓
Taxation provincial jurisdiction contract
   ↓
qualified determination context
~~~

# Scalability

No semantic limit is imposed on eligible provincial jurisdiction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PackageUnqualified`, `AuthorityAmbiguous`, `RegistrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxpayerId`, `AuthorityId`, `JurisdictionRef`, `EffectiveInterval`, `TaxPeriod`, `PackageEdition`, `EvidenceRef`, `ApplicabilityStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Same taxpayer reference exists across two scopes. Without qualified jurisdiction and effective rule edition, return unresolved context, not a generic rate or legal determination. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for provincial jurisdiction from another Book or owner revision. The current provincial jurisdiction evidence must not qualify, even with equal values; neither record is rewritten.
