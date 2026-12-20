<!-- Funding Requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the funding requirements contract for Public Finance `institutional_profiles/public_education`. Planned target `src/institutional_profiles/public_education/funding_requirements.rs` appears in the [pinned master](../../../PUBLIC-FINANCE-DESIGN.md) at source line 3019. No Rust crate exists here at this pin. The pinned owner design declares `src/institutional_profiles/public_education/funding_requirements.rs` at line 3019.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Record instrument identity, issuer, applicable period, function and evidence. A profile describes requirements, not current legal applicability. Neither fiscal delegation, office nor institution membership confers Book access in the absence of current independent permission. Attach funding requirements to the qualified institutional profiles / public education record and keep its issuer, authority context and evidentiary status explicit.

# Integration

~~~text
verified enacted instrument and qualified institutional references
   ↓
Funding Requirements
   ↓
statutory authority qualification
~~~

# Scalability

No semantic limit is imposed on eligible funding requirements inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MandateMissing`, `DelegationExpired`, `JurisdictionAmbiguous`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `InstitutionId`, `JurisdictionId`, `InstrumentRevision`, `Scope`, `FiscalPeriod`, `EffectiveInterval`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delegated officer may approve in institution A during fiscal year F1; the same role label in B or after expiry cannot qualify. Historical F1 decisions retain the original mandate reference. For the funding requirements boundary, assert the named invariant without changing owner state; record missing coverage separately.
