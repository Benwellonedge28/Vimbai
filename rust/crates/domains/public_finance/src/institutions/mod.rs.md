# Ownership

This file owns the institutions module surface contract for Public Finance `institutions`. Planned target `src/institutions/mod.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 587. No Rust crate exists here at this pin.

Exact repository placement verified against pinned master line 587; planned design only, not implementation evidence.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Record instrument identity, issuer, applicable period, function and evidence. A profile describes requirements, not current legal applicability. Neither fiscal delegation, office nor institution membership confers Book access in the absence of current independent permission. Expose these declared child interfaces: `budgetary_units/`, `extrabudgetary_units/`, `institution_reference.rs`, `institutional_boundary.rs`, `institutional_classification.rs`, `institutional_history.rs`, `institutional_identity.rs`, `institutional_mandate.rs`, `institutional_revision.rs`, `public_corporations/`, `social_security_units/`, `verification.rs`. Importing them does not grant fiscal authority or perform an effect.

Reconciliation rule: Institution descriptors preserve provenance and separate existing entity identity from fiscal membership. Direct owner-local children: institution_reference.rs, institutional_identity.rs, institutional_classification.rs, institutional_mandate.rs, institutional_revision.rs, institutional_boundary.rs, institutional_history.rs, verification.rs.

# Integration

```text
verified enacted instrument and qualified institutional references
   ↓
institutions module surface
   ↓
statutory authority qualification
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible institutions module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MandateMissing`, `DelegationExpired`, `JurisdictionAmbiguous`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `InstitutionId`, `JurisdictionId`, `InstrumentRevision`, `Scope`, `FiscalPeriod`, `EffectiveInterval`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Two institutions share a display name but have separate registry identifiers and scopes; neither identity is coalesced.

Apply [A](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
