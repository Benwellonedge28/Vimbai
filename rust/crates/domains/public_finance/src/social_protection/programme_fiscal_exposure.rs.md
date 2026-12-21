<!-- Public_Finance programme fiscal exposure contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the programme fiscal exposure contract for Public Finance `social_protection`. Planned target `src/social_protection/programme_fiscal_exposure.rs` appears in the pinned master at source line 1769. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Keep grant or benefit eligibility separate from an award, delivered service and verified expense. No automated eligibility inferred from a profile. Protect identifying details and keep target, estimate, observed value and absent data explicit. Label programme fiscal exposure with its qualified source assumptions, horizon and uncertainty. It is never reported as a verified actual or executable decision.

# Integration

~~~text
approved programme, workforce, eligibility and measurement evidence
   ↓
Public_Finance programme fiscal exposure contract
   ↓
programme performance and accountability
~~~

# Scalability

No semantic limit is imposed on eligible programme fiscal exposure inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityPending`, `ObservationMissing`, `DisclosureBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProgrammeId`, `BeneficiaryScope`, `InstrumentRevision`, `MetricEdition`, `EvaluationCutoff`, `QuantityUnit`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** A planned 100 deliveries and qualified evidence for 73 produce 73 observed, with a separately marked coverage gap. No claim of achieved target and no individual beneficiary details in a public summary. Separate synthetic fixture: Fictional internal ledger-and-evidence records only, with no release or execution: Keep the numeric values equal but substitute the scoped programme fiscal exposure evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
