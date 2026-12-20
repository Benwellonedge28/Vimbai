<!-- Subsidy Entitlement Reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the subsidy entitlement reference contract for Public Finance `subsidies`. Planned target `src/subsidies/subsidy_entitlement_reference.rs` appears in the [pinned master](../../PUBLIC-FINANCE-DESIGN.md) at source line 1745. No Rust crate exists here at this pin. The pinned owner design declares `src/subsidies/subsidy_entitlement_reference.rs` at line 1745.

# Does not own

This file does not own Budgeting consumption, Accounting recognition, Ledger posting, Treasury cash execution, legal determinations, access grants, or changes to source-owned records. It does not move money.

# Invariants

Keep grant or benefit eligibility separate from an award, delivered service and verified expense. No automated eligibility inferred from a profile. Protect identifying details and keep target, estimate, observed value and absent data explicit. Use the versioned qualified subsidy entitlement reference; same names across institutions, periods or sources cannot imply equivalence or override historical interpretation.

# Integration

~~~text
approved programme, workforce, eligibility and measurement evidence
   ↓
Subsidy Entitlement Reference
   ↓
programme performance and accountability
~~~

# Scalability

No semantic limit is imposed on eligible subsidy entitlement reference inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, purpose, currency, fiscal period, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce private beneficiary data at source and release local guards before independent owner lookup.

# Errors

Return `EligibilityPending`, `ObservationMissing`, `DisclosureBlocked`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ProgrammeId`, `BeneficiaryScope`, `InstrumentRevision`, `MetricEdition`, `EvaluationCutoff`, `QuantityUnit`, `EvidenceStatus`. Keep explicitly typed currency, lossless amounts, stable institutions, fiscal cutoff and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A planned 100 deliveries and qualified evidence for 73 produce 73 observed, with a separately marked coverage gap. No claim of achieved target and no individual beneficiary details in a public summary. File-specific assertion: Keep grant or benefit eligibility separate from an award, delivered service and verified expense. Use synthetic typed records only; verify no owner mutation is inferred from this result.
