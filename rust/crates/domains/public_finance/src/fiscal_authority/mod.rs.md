<!-- Src Fiscal Authority interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accounting_officer_authority.rs`, `authority_conflict.rs`, `authority_definition.rs`, `authority_hierarchy.rs`, `authority_reference.rs`, `authority_revision.rs`, `authority_scope.rs`, `authority_validation.rs`, `delegated_spending_authority.rs`, `executive_authority.rs`, `legislative_authority.rs`, `treasury_authority.rs`, `verification.rs`. The pinned owner design declares `src/fiscal_authority/mod.rs` at line 659.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record instrument identity, issuer, applicable period, function and evidence. A profile describes requirements, not current legal applicability. Neither fiscal delegation, office nor institution membership confers Book access in the absence of current independent permission. Expose these declared child interfaces: `accounting_officer_authority.rs`, `authority_conflict.rs`, `authority_definition.rs`, `authority_hierarchy.rs`, `authority_reference.rs`, `authority_revision.rs`, `authority_scope.rs`, `authority_validation.rs`, `delegated_spending_authority.rs`, `delegation/`, `executive_authority.rs`, `legislative_authority.rs`, `treasury_authority.rs`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `accounting_officer_authority.rs`, `authority_conflict.rs`, `authority_definition.rs`, `authority_hierarchy.rs`, `authority_reference.rs`, `authority_revision.rs`, `authority_scope.rs`, `authority_validation.rs`, `delegated_spending_authority.rs`, `executive_authority.rs`, `legislative_authority.rs`, `treasury_authority.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified enacted instrument and qualified institutional references
   ↓
Src Fiscal Authority interface composition
   ↓
statutory authority qualification
~~~

# Scalability

No semantic limit is imposed on eligible fiscal authority module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MandateMissing`, `DelegationExpired`, `JurisdictionAmbiguous`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `InstitutionId`, `JurisdictionId`, `InstrumentRevision`, `Scope`, `FiscalPeriod`, `EffectiveInterval`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delegated officer may approve in institution A during fiscal year F1; the same role label in B or after expiry cannot qualify. Historical F1 decisions retain the original mandate reference. For this module, compare closure over `accounting_officer_authority.rs`, `authority_conflict.rs`, `authority_definition.rs`, `authority_hierarchy.rs`, `authority_reference.rs`, `authority_revision.rs`, `authority_scope.rs`, `authority_validation.rs`, `delegated_spending_authority.rs`, `executive_authority.rs`, `legislative_authority.rs`, `treasury_authority.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
