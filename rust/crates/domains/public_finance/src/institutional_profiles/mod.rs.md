<!-- Src Institutional Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named institutional profiles module interfaces, including `applicability.rs`, `profile_definition.rs`, `profile_registry.rs`, `verification.rs`. The pinned owner design declares `src/institutional_profiles/mod.rs` at line 2998.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Record instrument identity, issuer, applicable period, function and evidence. A profile describes requirements, not current legal applicability. Neither fiscal delegation, office nor institution membership confers Book access in the absence of current independent permission. Expose these declared child interfaces: `applicability.rs`, `federal_government/`, `international_organisation/`, `local_government/`, `national_government/`, `profile_definition.rs`, `profile_registry.rs`, `provincial_government/`, `public_corporation/`, `public_education/`, `public_health/`, `public_infrastructure/`, `statutory_body/`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Expose each previously verified child interface only in its declared role: `applicability.rs`, `profile_definition.rs`, `profile_registry.rs`, `verification.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified enacted instrument and qualified institutional references
   ↓
Src Institutional Profiles module boundary
   ↓
statutory authority qualification
~~~

# Scalability

No semantic limit is imposed on eligible institutional profiles module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MandateMissing`, `DelegationExpired`, `JurisdictionAmbiguous`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `InstitutionId`, `JurisdictionId`, `InstrumentRevision`, `Scope`, `FiscalPeriod`, `EffectiveInterval`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delegated officer may approve in institution A during fiscal year F1; the same role label in B or after expiry cannot qualify. Historical F1 decisions retain the original mandate reference. In a synthetic composition fixture, import each previously qualified child (`applicability.rs`, `profile_definition.rs`, `profile_registry.rs`, `verification.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
