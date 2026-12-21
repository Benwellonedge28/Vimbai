<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `effective_dates.rs`, `fiscal_amounts.rs`, `fiscal_quantities.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 542.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Record instrument identity, issuer, applicable period, function and evidence. A profile describes requirements, not current legal applicability. Neither fiscal delegation, office nor institution membership confers Book access in the absence of current independent permission. Expose these declared child interfaces: `authority_receipts.rs`, `effective_dates.rs`, `errors.rs`, `fiscal_amounts.rs`, `fiscal_quantities.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. Importing them does not grant fiscal authority or perform an effect. Keep the previously verified interfaces `effective_dates.rs`, `fiscal_amounts.rs`, `fiscal_quantities.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified enacted instrument and qualified institutional references
   ↓
Src Foundation composition boundary
   ↓
statutory authority qualification
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MandateMissing`, `DelegationExpired`, `JurisdictionAmbiguous`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `InstitutionId`, `JurisdictionId`, `InstrumentRevision`, `Scope`, `FiscalPeriod`, `EffectiveInterval`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A delegated officer may approve in institution A during fiscal year F1; the same role label in B or after expiry cannot qualify. Historical F1 decisions retain the original mandate reference. Exercise the composition with the verified neighboring interfaces `effective_dates.rs`, `fiscal_amounts.rs`, `fiscal_quantities.rs`, `identifiers.rs`, `invariants.rs`, `provenance.rs`, `references.rs`, `results.rs`, `revisions.rs`, `validation.rs`, `validity_intervals.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
