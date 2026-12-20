<!-- Public_Finance statutory pension mandate contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the statutory pension mandate contract for Public Finance `public_pensions_coordination`. Planned target `src/public_pensions_coordination/statutory_pension_mandate.rs` appears in the pinned master at source line 2377. No Rust crate exists here at this pin.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money; no external dispatch, physical control, or financial effect.

# Invariants

Keep grant or benefit eligibility separate from an award, delivered service and verified expense. No automated eligibility inferred from a profile. Protect identifying details and keep target, estimate, observed value and absent data explicit. Qualify statutory pension mandate against enactment, scoped purpose, fiscal period and current decision rights. Mere linkage, historical approval and workflow state cannot authorize a new effect.

# Integration

~~~text
approved programme, workforce, eligibility and measurement evidence
   ↓
Public_Finance statutory pension mandate contract
   ↓
programme performance and accountability
~~~

# Scalability

No semantic limit is imposed on eligible statutory pension mandate inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityPending`, `ObservationMissing`, `DisclosureBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProgrammeId`, `BeneficiaryScope`, `InstrumentRevision`, `MetricEdition`, `EvaluationCutoff`, `QuantityUnit`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** A planned 100 deliveries and qualified evidence for 73 produce 73 observed, with a separately marked coverage gap. No claim of achieved target and no individual beneficiary details in a public summary. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for statutory pension mandate from another Book or owner revision. The current statutory pension mandate evidence must not qualify, even with equal values; neither record is rewritten.
