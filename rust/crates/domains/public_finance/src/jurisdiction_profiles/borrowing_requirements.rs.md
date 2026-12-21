# Ownership

This file owns the borrowing requirements contract for Public Finance `jurisdiction_profiles`. Planned target `src/jurisdiction_profiles/borrowing_requirements.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 3043. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Record instrument identity, issuer, applicable period, function and evidence. A profile describes requirements, not current legal applicability. Neither fiscal delegation, office nor institution membership confers Book access in the absence of current independent permission. Attach borrowing requirements to the qualified jurisdiction profiles record and keep its issuer, authority context and evidentiary status explicit.

Preserve each declared borrowing review prerequisite with the originating profile version and institution scope; do not infer law or approval.

# Integration

```text
verified enacted instrument and qualified institutional references
   ↓
borrowing requirements
   ↓
statutory authority qualification
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible borrowing requirements inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `MandateMissing`, `DelegationExpired`, `JurisdictionAmbiguous`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `AuthorityId`, `InstitutionId`, `JurisdictionId`, `InstrumentRevision`, `Scope`, `FiscalPeriod`, `EffectiveInterval`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Profile P3 lists two required review references, one absent in the fixture; readiness shows one unresolved entry, with no borrowing action.

Apply [A](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#a) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
