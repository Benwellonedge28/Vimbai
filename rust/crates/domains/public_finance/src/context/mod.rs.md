<!-- Src Context interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `actor_context.rs`, `appropriation_context.rs`, `authority_context.rs`, `book_context.rs`, `fiscal_period_context.rs`, `fund_context.rs`, `government_context.rs`, `institutional_context.rs`, `jurisdiction_context.rs`, `organisation_context.rs`, `programme_context.rs`, `validation.rs`. The pinned owner design declares `src/context/mod.rs` at line 566.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Record instrument identity, issuer, applicable period, function and evidence. A profile describes requirements, not current legal applicability. Neither fiscal delegation, office nor institution membership confers Book access in the absence of current independent permission. Expose these declared child interfaces: `actor_context.rs`, `appropriation_context.rs`, `authority_context.rs`, `book_context.rs`, `fiscal_period_context.rs`, `fund_context.rs`, `government_context.rs`, `institutional_context.rs`, `jurisdiction_context.rs`, `organisation_context.rs`, `programme_context.rs`, `validation.rs`. Importing them does not grant fiscal authority or perform an effect. Verify the declared composition of these previously qualified child contracts: `actor_context.rs`, `appropriation_context.rs`, `authority_context.rs`, `book_context.rs`, `fiscal_period_context.rs`, `fund_context.rs`, `government_context.rs`, `institutional_context.rs`, `jurisdiction_context.rs`, `organisation_context.rs`, `programme_context.rs`, `validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified enacted instrument and qualified institutional references
   ↓
Src Context interface composition
   ↓
statutory authority qualification
~~~

# Scalability

No semantic limit is imposed on eligible context module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MandateMissing`, `DelegationExpired`, `JurisdictionAmbiguous`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `InstitutionId`, `JurisdictionId`, `InstrumentRevision`, `Scope`, `FiscalPeriod`, `EffectiveInterval`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delegated officer may approve in institution A during fiscal year F1; the same role label in B or after expiry cannot qualify. Historical F1 decisions retain the original mandate reference. For this module, compare closure over `actor_context.rs`, `appropriation_context.rs`, `authority_context.rs`, `book_context.rs`, `fiscal_period_context.rs`, `fund_context.rs`, `government_context.rs`, `institutional_context.rs`, `jurisdiction_context.rs`, `organisation_context.rs`, `programme_context.rs`, `validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
