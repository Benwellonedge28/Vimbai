# Ownership

This file owns the reconciliation contract for Public Finance `social_protection`. Planned target `src/social_protection/reconciliation.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at pinned source line 1770. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Keep grant or benefit eligibility separate from an award, delivered service and verified expense. No automated eligibility inferred from a profile. Protect identifying details and keep target, estimate, observed value and absent data explicit. Reconciliation binds exact original identity, qualified issuer, source decision and revision; conflicting or incomplete evidence remains separately visible.

Reconcile only approved household-programme aggregate administrative evidence; eligibility, approved award, delivery and recognized expense remain distinct without processing individual-level outcomes.

# Integration

```text
approved programme, workforce, eligibility and measurement evidence
   ↓
reconciliation
   ↓
programme performance and accountability
```

Check current eligibility and qualified owner records, then record references and evidence status. A consultation result, report, analytical estimate or command acknowledgement confers no financial effect.

# Scalability

No semantic limit is imposed on eligible reconciliation inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityPending`, `ObservationMissing`, `DisclosureBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProgrammeId`, `BeneficiaryScope`, `InstrumentRevision`, `MetricEdition`, `EvaluationCutoff`, `QuantityUnit`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Synthetic qualifying cohort counts 10, approved awards 8 and independently verified delivered awards 6. Retain all three counts; recognized expense stays unknown until owner records it.

Original acceptance context: Apply [J](../../PUBLIC-FINANCE-ACCEPTANCE-152.md#j) with the named invariant; assert exact qualified values and the relevant independent owner result. Use isolated fixtures, not live deployments. Planned acceptance: **NotRun**.
