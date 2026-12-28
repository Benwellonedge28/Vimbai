**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — PAYROLL CRATE COMPREHENSIVE DESIGN DOCUMENT

Document: `PAYROLL-DESIGN.md` Location: `rust/crates/domains/payroll/` Implementation language: Safe Rust Target readiness: D4 or higher Architecture: Offline-first, modular, deterministic, jurisdiction-neutral, distributed and independently verifiable Document purpose: Expansion and architectural reconciliation of the existing Payroll crate, with explicit separation from Human Resources, Accounting and Ledger Core.

### PART I — Repository assessment

### 1\. Verified existing repository structure

I accessed the actual [Vimbai repository](https://github.com/Benwellonedge28/Vimbai) through the Repository Manager.

The inspected commit is:

```text
29f1fcbd52be9557d964f4df386caecfa00a8153
```

Unlike some of the newly proposed domain crates, Payroll already contains Rust source code and an extensive design document.

The verified directory structure is:

```text
rust/crates/domains/payroll/
├── Cargo.toml
├── PAYROLL-DESIGN.md
└── src/
    ├── benefits.rs
    └── lib.rs
```

| Existing file     | Size          |
| ----------------- | ------------- |
| Cargo.toml        | 382 bytes     |
| PAYROLL-DESIGN.md | 111,290 bytes |
| src/benefits.rs   | 16,278 bytes  |
| src/lib.rs        | 340 bytes     |

The objective is therefore to strengthen and expand the existing Payroll crate, not introduce a competing Payroll V2 crate.

The most important architectural requirement is to establish a single authoritative owner for every employment-related and payroll-related operation, particularly where existing benefits functionality overlaps with the Human Resources design.

### 2\. Existing package and dependencies

The actual `Cargo.toml` contains:

```toml
[package]
name = "vimbai_service_payroll"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Payroll services: the benefits staff are enrolled in and the leave they accrue."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name, workspace inheritance conventions and authoritative shared dependencies shall be preserved.

Both existing Rust source files enforce:

```rust
#![forbid(unsafe_code)]
```

### 3\. Existing functionality and architectural collision

The current `src/benefits.rs` contains three persistent record kinds:

| Record kind       | Ownership relationship |
| ----------------- | ---------------------- |
| BenefitPlan       | OWNS_BENEFIT_PLAN      |
| BenefitEnrollment | OWNS_ENROLLMENT        |
| LeaveAccrual      | OWNS_LEAVE_ACCRUAL     |

The inspected implementation supports:

* Benefit plan registration and retrieval.

* Employee enrolment in benefit plans.

* Duplicate enrolment prevention.

* Book-scoped records.

* Leave accrual and consumption.

* Running leave balances.

* Employee and employer contribution percentages.

It also contains fixed classifications:

```rust
pub const PLAN_TYPES: [&str; 5] = [
    "pension",
    "medical",
    "dental",
    "life_insurance",
    "leave",
];

pub const LEAVE_TYPES: [&str; 4] = [
    "annual",
    "sick",
    "maternity",
    "compassionate",
];
```

These classifications are insufficient as universal employment classifications.

The existing implementation uses `Money` for leave quantities and converts certain decimal results into two-decimal JSON numbers, with invalid parsing potentially returning zero.

These behaviours require reconciliation rather than replication.

### 4\. Human Resources design verification

I also accessed the current repository document:

```text
rust/crates/domains/human_resources/
└── HUMAN-RESOURCES-DESIGN.md
```

The existing Human Resources design explicitly establishes:

| Authority                           | Owning component |
| ----------------------------------- | ---------------- |
| Employment relationships            | Human Resources  |
| Workforce administration            | Human Resources  |
| Financial remuneration calculations | Payroll          |
| Financial recognition               | Accounting       |
| Authoritative financial postings    | Ledger Core      |

However, the existing Payroll design describes its responsibilities as including benefits, leave, compensation and employment-related financial obligations.

This creates a genuine ownership collision that must be corrected.

The rewritten Payroll design shall remove operational employment administration from Payroll while retaining the monetary consequences of employment.

### 5\. Existing Accounting payroll implementation

The repository also contains:

```text
rust/crates/domains/accounting/src/payroll.rs
```

The inspected source explicitly states that a payroll run is calculated before being submitted to Accounting.

Accounting currently receives stated payroll amounts and validates relationships such as:

\\text{Net pay}=\\text{Gross pay}-\\text{Withholdings}\\text{Employer cost}=\\text{Gross pay}+\\text{Employer contributions}

The existing Accounting implementation then records the corresponding expenses and liabilities through its ledger integration.

This confirms the intended separation:

Human Resources establishes employment facts. Payroll calculates monetary obligations. Accounting determines and records financial treatment. Ledger Core preserves authoritative financial records.

Payroll must not duplicate the existing payroll journal implementation.

### PART II — Payroll institutional purpose

### 6\. Primary responsibility

The Payroll crate shall become Vimbai's universal employment remuneration and payroll financial calculation engine.

It shall calculate, validate, explain, reconcile and preserve the monetary consequences of employment, contractual work and other eligible remuneration arrangements.

It shall support employers ranging from individuals employing a single worker to multinational organisations processing millions of remuneration records across multiple jurisdictions.

The Payroll crate shall not become a Human Resources management system, banking system, accounting engine or independent ledger.

### 7\. Strategic objectives

Payroll shall support:

* Universal remuneration calculation.

* Continuous payroll processing.

* Salaried, hourly, daily, piece-rate and commission-based remuneration.

* Multiple employment arrangements.

* Multiple payroll frequencies.

* Multiple currencies and jurisdictions.

* Statutory and voluntary deductions.

* Employee and employer contributions.

* Retroactive remuneration adjustments.

* Benefits taxation and monetary valuation.

* Pension and insurance contribution coordination.

* Termination and retirement remuneration.

* Payroll forecasting and simulations.

* Exact monetary arithmetic.

* Deterministic and independently reproducible calculations.

* Offline-first processing.

* Distributed and concurrent processing.

* Continuous accounting integration.

* Historical payroll reconstruction.

* Explainable payroll intelligence.

* Long-term regulatory extensibility.

* Resource-constrained and enterprise-scale deployments.

No jurisdiction, currency, payroll frequency, employment category, contribution rate or organisation size shall become a permanent architectural restriction.

### PART III — Human Resources and Payroll separation

### 8\. Authoritative ownership matrix

This ownership matrix shall govern both crates.

| Capability                         | Human Resources                     | Payroll                        |
| ---------------------------------- | ----------------------------------- | ------------------------------ |
| Worker identity reference          | Owns employment association         | Consumes                       |
| Employee profile                   | Owns                                | References                     |
| Recruitment                        | Owns                                | None                           |
| Employment contract administration | Owns                                | Consumes approved terms        |
| Employment status                  | Owns                                | Consumes                       |
| Position and job grade             | Owns                                | References                     |
| Department assignment              | Owns assignment                     | Consumes                       |
| Working schedules                  | Owns                                | Consumes                       |
| Attendance                         | Owns                                | Consumes                       |
| Timesheets                         | Owns                                | Consumes approved quantities   |
| Overtime authorisation             | Owns                                | Calculates remuneration        |
| Leave entitlement                  | Owns                                | Consumes                       |
| Leave accrual in hours or days     | Owns                                | None                           |
| Leave approval                     | Owns                                | Consumes                       |
| Paid leave valuation               | Supplies evidence                   | Owns calculation               |
| Unpaid leave                       | Owns approved duration              | Calculates monetary adjustment |
| Benefit eligibility                | Owns                                | Consumes                       |
| Benefit enrolment                  | Owns                                | Consumes                       |
| Benefit plan administration        | Owns employment participation rules | References                     |
| Contribution rates                 | References approved terms           | Applies authoritative rates    |
| Compensation agreements            | Owns approved terms                 | Consumes                       |
| Salary calculation                 | Supplies agreed salary              | Owns calculation               |
| Bonus eligibility                  | Owns approved eligibility           | Calculates amount              |
| Performance evaluation             | Owns                                | Consumes approved awards       |
| Commission remuneration            | Supplies approved entitlement       | Owns payroll calculation       |
| Disciplinary proceedings           | Owns                                | None                           |
| Employment termination             | Owns                                | Calculates final remuneration  |
| Payroll periods                    | References                          | Owns                           |
| Payroll runs                       | None                                | Owns                           |
| Gross remuneration                 | None                                | Owns                           |
| Net remuneration                   | None                                | Owns                           |
| Payroll deductions                 | Supplies relevant evidence          | Owns calculation               |
| Payslip financial data             | References                          | Owns                           |
| Employer payroll cost              | References                          | Owns calculation               |
| Payroll reconciliation             | Supplies employment evidence        | Owns                           |
| Payroll adjustments                | Supplies corrected employment facts | Owns monetary adjustment       |

### 9\. Fundamental non-duplication rule

Human Resources shall answer:

> Who works for the organisation, under what employment terms, for how long, with what approved entitlements?

Payroll shall answer:

> What remuneration and employment-related monetary obligations arise from those approved facts?

Accounting shall answer:

> How must those obligations be recognised, measured, classified and presented financially?

Ledger Core shall answer:

> What authoritative financial transactions have been committed?

### 10\. Existing benefits migration

The existing `benefits.rs` must undergo a controlled ownership transition.

| Existing functionality            | Proposed destination  |
| --------------------------------- | --------------------- |
| Benefit plan registration         | Human Resources       |
| Benefit plan eligibility          | Human Resources       |
| Employee enrolment                | Human Resources       |
| Beneficiary administration        | Human Resources       |
| Leave accrual                     | Human Resources       |
| Leave consumption                 | Human Resources       |
| Leave balances                    | Human Resources       |
| Monetary benefit calculation      | Payroll               |
| Employee contribution calculation | Payroll               |
| Employer contribution calculation | Payroll               |
| Benefit-related deductions        | Payroll               |
| Taxable benefit calculation       | Payroll with Taxation |
| Benefit financial reconciliation  | Payroll               |

Existing record identities and historical data must be preserved.

During migration, compatibility interfaces may remain available, but only one authoritative writer shall exist for each migrated record type.

Payroll must not maintain a second independent employee benefit register or leave balance.

### PART IV — Architectural relationships

### 11\. Domain architecture

Logical authority and information flow. Cross-domain coordination must use approved application contracts rather than uncontrolled sibling-domain imports.

### 12\. Other domain boundaries

| Component             | Authoritative responsibility                  |
| --------------------- | --------------------------------------------- |
| Human Resources       | Employment and workforce administration       |
| Departmental          | Department structures and responsibilities    |
| Contracts             | General contractual representation            |
| Taxation              | Statutory tax rules and tax calculations      |
| Pensions              | Pension obligations and scheme administration |
| Insurance             | Insurance policies and actuarial obligations  |
| Common Actuarial      | Reusable actuarial mathematics                |
| Common Financial Math | Reusable financial mathematics                |
| Costing               | Labour cost allocation                        |
| Budgeting             | Payroll budgets and expenditure controls      |
| Finance               | Financing and financial planning              |
| Treasury              | Liquidity and funding requirements            |
| Payables              | Authoritative payable administration          |
| Banking               | Banking records and reconciliation            |
| Accounting            | Financial recognition and journal preparation |
| Ledger Services       | Ledger orchestration                          |
| Ledger Core           | Authoritative financial postings              |
| Reporting             | Report presentation and distribution          |
| Workflow              | Generic approval execution                    |
| Audit                 | Independent audit procedures                  |
| Compliance            | Regulatory compliance decisions               |
| Security              | Authorisation and security enforcement        |
| Identity              | Verified identity                             |
| Runtime               | Execution and resource management             |
| Platform Events       | Generic event delivery                        |

### PART V — Complete proposed directory architecture

### 13\. Root structure

```text
rust/crates/domains/payroll/
├── Cargo.toml
├── README.md
├── PAYROLL-DESIGN.md
├── PAYROLL-CONTRACT.md
├── PAYROLL-INVARIANTS.md
├── PAYROLL-INTEGRATION.md
├── PAYROLL-SECURITY.md
├── PAYROLL-MIGRATION.md
├── PAYROLL-VERIFICATION.md
├── src/
├── config/
├── schemas/
├── reference_data/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

### 14\. Complete source directory

```text
src/
├── lib.rs
├── foundation/
├── context/
├── policies/
├── profiles/
├── classifications/
├── employment_inputs/
├── compensation_inputs/
├── time_inputs/
├── leave_inputs/
├── benefit_inputs/
├── payroll_groups/
├── payroll_calendar/
├── payroll_periods/
├── payroll_cycles/
├── payroll_runs/
├── continuous_payroll/
├── calculation/
├── remuneration/
├── earnings/
├── salaries/
├── wages/
├── overtime/
├── allowances/
├── bonuses/
├── commissions/
├── incentives/
├── piecework/
├── shift_premiums/
├── tips/
├── equity_compensation/
├── deferred_compensation/
├── noncash_remuneration/
├── benefits/
├── leave_valuation/
├── reimbursements/
├── deductions/
├── statutory_deductions/
├── voluntary_deductions/
├── garnishments/
├── employee_contributions/
├── employer_contributions/
├── taxation_coordination/
├── pension_coordination/
├── insurance_coordination/
├── social_security/
├── gross_pay/
├── net_pay/
├── employer_cost/
├── minimum_remuneration/
├── prorating/
├── rounding/
├── retroactive/
├── adjustments/
├── arrears/
├── overpayments/
├── advances/
├── recoveries/
├── termination_pay/
├── retirement_pay/
├── expatriate_payroll/
├── multi_currency/
├── multi_jurisdiction/
├── multi_employment/
├── shadow_payroll/
├── contractor_remuneration/
├── public_sector/
├── sector_profiles/
├── obligations/
├── remittance_coordination/
├── settlement_reconciliation/
├── payslips/
├── payroll_register/
├── year_to_date/
├── historical/
├── forecasting/
├── simulation/
├── actuarial_integration/
├── labour_costing/
├── budgeting_integration/
├── accounting_integration/
├── financial_references/
├── reconciliation/
├── controls/
├── approvals/
├── compliance/
├── evidence/
├── intelligence/
├── queries/
├── projections/
├── metrics/
├── events/
├── persistence/
├── integration/
├── interoperability/
├── offline/
├── synchronisation/
├── concurrency/
├── distributed/
├── federation/
├── resilience/
├── recovery/
├── security/
├── privacy/
├── compatibility/
├── migration/
├── performance_engineering/
└── verification/
```

The directories represent the proposed target architecture. They shall be implemented progressively with complete functionality, tests and documentation rather than empty files or placeholder implementations.

### PART VI — Foundations and policy infrastructure

### 15\. Foundation

```text
foundation/
├── mod.rs
├── identifiers.rs
├── errors.rs
├── result.rs
├── version.rs
├── capabilities.rs
├── invariants.rs
├── validation.rs
├── references.rs
├── temporal.rs
├── provenance.rs
├── monetary_types.rs
├── quantity_references.rs
└── calculation_identity.rs
```

Foundation shall establish Payroll-specific identities, validation and domain errors.

It must reuse authoritative Common representations for money, currency, duration, rates, quantities and mathematical operations.

### 16\. Context

```text
context/
├── mod.rs
├── book.rs
├── organisation.rs
├── employment.rs
├── jurisdiction.rs
├── payroll.rs
├── authority.rs
├── effective_time.rs
├── calculation_time.rs
└── execution.rs
```

Every payroll calculation shall establish its authorised Book, employment reference, applicable policies, effective period and calculation context.

### 17\. Policies

```text
policies/
├── mod.rs
├── registry.rs
├── versioning.rs
├── resolution.rs
├── precedence.rs
├── effective_dates.rs
├── validation.rs
├── applicability.rs
├── remuneration/
│   ├── mod.rs
│   ├── earnings.rs
│   ├── overtime.rs
│   ├── allowances.rs
│   └── minimum_pay.rs
├── deductions/
│   ├── mod.rs
│   ├── priority.rs
│   ├── limits.rs
│   ├── protected_earnings.rs
│   └── carry_forward.rs
├── contributions/
│   ├── mod.rs
│   ├── employee.rs
│   ├── employer.rs
│   ├── thresholds.rs
│   └── ceilings.rs
├── calculations/
│   ├── mod.rs
│   ├── precision.rs
│   ├── rounding.rs
│   ├── prorating.rs
│   └── sequencing.rs
└── operational/
    ├── mod.rs
    ├── approval.rs
    ├── corrections.rs
    ├── finalisation.rs
    └── offline.rs
```

Policies shall be effective-dated, versioned, attributable and independently reproducible.

Statutory rates and legal rules shall be consumed from their authoritative owners rather than maintained as competing copies.

### 18\. Profiles

```text
profiles/
├── mod.rs
├── registry.rs
├── individual_employer.rs
├── household_employer.rs
├── community.rs
├── sole_trader.rs
├── company.rs
├── nonprofit.rs
├── cooperative.rs
├── multinational.rs
├── government.rs
└── custom.rs
```

Adding another Book type shall not require rewriting the Payroll engine.

### 19\. Classifications

```text
classifications/
├── mod.rs
├── earning_type.rs
├── deduction_type.rs
├── contribution_type.rs
├── remuneration_type.rs
├── payroll_run_type.rs
├── adjustment_type.rs
├── obligation_type.rs
├── taxable_treatment.rs
└── mappings.rs
```

These classifications describe payroll financial treatment, not employee job classifications.

### PART VII — Authoritative Human Resources inputs

### 20\. Employment inputs

```text
employment_inputs/
├── mod.rs
├── employment_reference.rs
├── employment_snapshot.rs
├── worker_reference.rs
├── employment_status.rs
├── contract_reference.rs
├── position_reference.rs
├── department_reference.rs
├── effective_dates.rs
├── validation.rs
└── provenance.rs
```

Payroll shall consume approved employment snapshots.

It shall not create employees, terminate employment, change positions or modify employment contracts.

### 21\. Compensation inputs

```text
compensation_inputs/
├── mod.rs
├── approved_terms.rs
├── salary_reference.rs
├── wage_rate_reference.rs
├── compensation_revision.rs
├── allowance_entitlement.rs
├── bonus_entitlement.rs
├── commission_entitlement.rs
├── effective_dates.rs
├── approval_evidence.rs
└── validation.rs
```

An agreed salary is an employment fact. Calculating the amount due for a particular payroll period is a Payroll responsibility.

### 22\. Time inputs

```text
time_inputs/
├── mod.rs
├── approved_time.rs
├── timesheet_reference.rs
├── attendance_reference.rs
├── ordinary_hours.rs
├── overtime_hours.rs
├── shift_reference.rs
├── holiday_hours.rs
├── approved_absence.rs
├── completeness.rs
└── reconciliation.rs
```

Payroll shall not maintain independent timesheets or attendance registers.

### 23\. Leave inputs

```text
leave_inputs/
├── mod.rs
├── approved_leave.rs
├── leave_reference.rs
├── paid_duration.rs
├── unpaid_duration.rs
├── entitlement_snapshot.rs
├── leave_encashment_authorisation.rs
├── effective_dates.rs
└── validation.rs
```

Human Resources shall remain authoritative for all leave quantities and balances.

### 24\. Benefit inputs

```text
benefit_inputs/
├── mod.rs
├── plan_reference.rs
├── enrolment_reference.rs
├── eligibility_evidence.rs
├── contribution_terms.rs
├── coverage_reference.rs
├── effective_dates.rs
├── approved_changes.rs
└── validation.rs
```

Payroll shall consume approved benefit enrolments and calculate their monetary effects.

### PART VIII — Payroll administration

### 25\. Payroll groups

```text
payroll_groups/
├── mod.rs
├── aggregate.rs
├── registry.rs
├── membership_references.rs
├── calculation_profile.rs
├── currency_context.rs
├── jurisdiction_context.rs
├── processing_schedule.rs
└── validation.rs
```

Payroll groups organise financial processing. They do not replace Human Resources organisational structures.

### 26\. Payroll calendar

```text
payroll_calendar/
├── mod.rs
├── calendar_reference.rs
├── frequency.rs
├── daily.rs
├── weekly.rs
├── fortnightly.rs
├── semi_monthly.rs
├── monthly.rs
├── quarterly.rs
├── annual.rs
├── irregular.rs
├── cutoffs.rs
└── scheduled_dates.rs
```

The authoritative Common Calendar shall provide shared calendar and date functionality.

### 27\. Payroll periods

```text
payroll_periods/
├── mod.rs
├── aggregate.rs
├── registry.rs
├── opening.rs
├── effective_range.rs
├── cutoff.rs
├── status.rs
├── finalisation.rs
├── reopening.rs
└── history.rs
```

Payroll periods shall remain distinct from accounting periods, tax years and employment contract periods.

### 28\. Payroll cycles

```text
payroll_cycles/
├── mod.rs
├── regular.rs
├── supplementary.rs
├── off_cycle.rs
├── emergency.rs
├── correction.rs
├── termination.rs
├── retrospective.rs
└── scheduling_contract.rs
```

### 29\. Payroll runs

```text
payroll_runs/
├── mod.rs
├── aggregate.rs
├── identity.rs
├── registry.rs
├── run_type.rs
├── scope.rs
├── input_snapshot.rs
├── calculation_snapshot.rs
├── worker_results.rs
├── totals.rs
├── revision.rs
├── lifecycle/
│   ├── mod.rs
│   ├── draft.rs
│   ├── validation.rs
│   ├── calculation.rs
│   ├── review.rs
│   ├── approval.rs
│   ├── finalisation.rs
│   ├── accounting_submission.rs
│   └── reconciliation.rs
└── commands/
    ├── mod.rs
    ├── create.rs
    ├── calculate.rs
    ├── recalculate.rs
    ├── submit.rs
    ├── approve.rs
    ├── finalise.rs
    └── correct.rs
```

Finalised payroll results shall be immutable financial calculation records. Corrections shall produce new attributable adjustment records.

### PART IX — Continuous payroll processing

### 30\. Continuous payroll

```text
continuous_payroll/
├── mod.rs
├── employment_events.rs
├── remuneration_events.rs
├── incremental_calculation.rs
├── earned_remuneration.rs
├── accrued_remuneration.rs
├── estimated_deductions.rs
├── provisional_contributions.rs
├── period_to_date.rs
├── year_to_date.rs
├── recalculation_dependencies.rs
├── recognition_evidence.rs
├── finalisation_bridge.rs
└── reconciliation.rs
```

Vimbai shall not require users to wait until month-end to understand payroll expenses and obligations.

It shall distinguish:

| Financial state | Meaning                                      |
| --------------- | -------------------------------------------- |
| Estimated       | Based on projected employment activity       |
| Earned          | Supported by approved employment facts       |
| Calculated      | Processed under applicable payroll rules     |
| Approved        | Authorised for finalisation                  |
| Recognised      | Accepted by Accounting                       |
| Committed       | Supported by an authoritative ledger receipt |
| Settled         | Supported by external settlement evidence    |
| Reconciled      | Relevant authoritative records agree         |

Continuous calculation shall not automatically recognise every estimated obligation as a committed accounting transaction.

Accounting shall determine the appropriate recognition event.

### PART X — Universal calculation engine

### 31\. Calculation architecture

```text
calculation/
├── mod.rs
├── engine.rs
├── request.rs
├── response.rs
├── context.rs
├── execution_plan.rs
├── dependency_graph.rs
├── rule_resolution.rs
├── deterministic_order.rs
├── input_validation.rs
├── intermediate_values.rs
├── calculation_trace.rs
├── result_validation.rs
├── precision.rs
├── exceptions.rs
├── explanation.rs
├── replay.rs
└── stages/
    ├── mod.rs
    ├── employment_inputs.rs
    ├── remuneration_basis.rs
    ├── ordinary_earnings.rs
    ├── variable_earnings.rs
    ├── benefits.rs
    ├── taxable_bases.rs
    ├── employee_contributions.rs
    ├── statutory_deductions.rs
    ├── voluntary_deductions.rs
    ├── employer_contributions.rs
    ├── net_remuneration.rs
    ├── employer_cost.rs
    └── validation.rs
```

The calculation engine shall use a validated dependency graph.

A single permanently hardcoded calculation order is insufficient because jurisdictions may apply deductions, exemptions and contribution bases differently.

Circular rule dependencies shall be detected and rejected.

### 32\. Calculation contract

```rust
pub struct PayrollCalculationRequest {
    pub calculation_id: CalculationId,
    pub employment: EmploymentSnapshotReference,
    pub period: PayrollPeriodReference,
    pub input_snapshot: InputSnapshotReference,
    pub policy_snapshot: PolicySnapshotReference,
    pub currency: CurrencyReference,
    pub calculation_revision: CalculationRevision,
}
```

```rust
pub struct PayrollCalculationResult {
    pub calculation_id: CalculationId,
    pub earnings: Vec<EarningResult>,
    pub benefits: Vec<BenefitResult>,
    pub deductions: Vec<DeductionResult>,
    pub employee_contributions: Vec<ContributionResult>,
    pub employer_contributions: Vec<ContributionResult>,
    pub gross_remuneration: Money,
    pub net_remuneration: Money,
    pub employer_cost: Money,
    pub evidence: CalculationEvidenceReference,
}
```

These are illustrative target contracts. Exact types and import paths must be reconciled with the workspace before implementation.

### PART XI — Remuneration and earnings

### 33\. Remuneration

```text
remuneration/
├── mod.rs
├── aggregate.rs
├── remuneration_basis.rs
├── fixed.rs
├── variable.rs
├── recurring.rs
├── nonrecurring.rs
├── cash.rs
├── noncash.rs
├── taxable.rs
├── exempt.rs
├── deferred.rs
└── classification.rs
```

### 34\. Earnings

```text
earnings/
├── mod.rs
├── earning.rs
├── earning_basis.rs
├── earning_components.rs
├── eligibility.rs
├── calculation.rs
├── aggregation.rs
├── adjustments.rs
├── effective_dates.rs
└── evidence.rs
```

### 35\. Salaries and wages

```text
salaries/
├── mod.rs
├── salary_basis.rs
├── annual_salary.rs
├── monthly_salary.rs
├── periodic_salary.rs
├── salary_revision.rs
├── partial_period.rs
└── calculation.rs

wages/
├── mod.rs
├── wage_basis.rs
├── hourly.rs
├── daily.rs
├── weekly.rs
├── ordinary_time.rs
├── approved_quantities.rs
└── calculation.rs
```

### 36\. Overtime

```text
overtime/
├── mod.rs
├── approved_time_reference.rs
├── overtime_basis.rs
├── applicable_rate.rs
├── multipliers.rs
├── ordinary_overtime.rs
├── weekend_overtime.rs
├── holiday_overtime.rs
├── tiered_overtime.rs
├── calculation.rs
└── validation.rs
```

Overtime rates must be policy-driven. Multipliers such as 1.5 or 2 shall not be universal defaults.

### 37\. Allowances

```text
allowances/
├── mod.rs
├── allowance_reference.rs
├── recurring.rs
├── nonrecurring.rs
├── housing.rs
├── transport.rs
├── meals.rs
├── hardship.rs
├── relocation.rs
├── communication.rs
├── subsistence.rs
├── taxable_treatment.rs
└── calculation.rs
```

### 38\. Bonuses, commissions and incentives

```text
bonuses/
├── mod.rs
├── approved_award.rs
├── annual.rs
├── performance.rs
├── retention.rs
├── signing.rs
├── discretionary.rs
├── prorating.rs
└── calculation.rs

commissions/
├── mod.rs
├── approved_entitlement.rs
├── commission_basis.rs
├── flat_rate.rs
├── tiered_rate.rs
├── threshold.rs
├── clawback.rs
└── calculation.rs

incentives/
├── mod.rs
├── incentive_reference.rs
├── approved_conditions.rs
├── monetary_award.rs
├── vesting_reference.rs
└── calculation.rs
```

Human Resources owns performance evaluation and approved award eligibility. Sales owns sales activity. Payroll calculates remuneration from approved evidence.

### 39\. Piecework and shift premiums

```text
piecework/
├── mod.rs
├── production_reference.rs
├── approved_units.rs
├── unit_rate.rs
├── quality_adjustment.rs
├── minimum_pay_check.rs
└── calculation.rs

shift_premiums/
├── mod.rs
├── shift_reference.rs
├── night_shift.rs
├── weekend_shift.rs
├── holiday_shift.rs
├── differential_rate.rs
└── calculation.rs
```

Manufacturing remains authoritative for production records.

### 40\. Tips and gratuities

```text
tips/
├── mod.rs
├── declared_tip_reference.rs
├── pooled_tip_reference.rs
├── allocation_result.rs
├── taxable_treatment.rs
├── remuneration_inclusion.rs
└── reconciliation.rs
```

Payroll shall not operate an independent collection or custody system for tips.

### 41\. Equity and deferred compensation

```text
equity_compensation/
├── mod.rs
├── award_reference.rs
├── vesting_evidence.rs
├── exercise_reference.rs
├── valuation_reference.rs
├── taxable_event.rs
├── withholding.rs
└── reconciliation.rs

deferred_compensation/
├── mod.rs
├── arrangement_reference.rs
├── earned_amount.rs
├── deferred_amount.rs
├── vesting_reference.rs
├── release_conditions.rs
└── reconciliation.rs
```

Equity, Ownership, Investment and Accounting retain their respective authoritative responsibilities.

### 42\. Noncash remuneration

```text
noncash_remuneration/
├── mod.rs
├── benefit_reference.rs
├── valuation_reference.rs
├── taxable_value.rs
├── exempt_value.rs
├── employee_contribution_offset.rs
├── payroll_inclusion.rs
└── reconciliation.rs
```

Noncash remuneration must not be incorrectly added to the cash amount owed to an employee.

### PART XII — Benefits and leave valuation

### 43\. Benefits

The existing `benefits.rs` shall eventually be replaced by a financial-benefits module after controlled migration of its operational records.

```text
benefits/
├── mod.rs
├── monetary_benefit.rs
├── plan_reference.rs
├── enrolment_reference.rs
├── eligibility_evidence.rs
├── valuation_basis.rs
├── taxable_benefits.rs
├── exempt_benefits.rs
├── employee_cost.rs
├── employer_cost.rs
├── contributions.rs
├── adjustments.rs
└── reconciliation.rs
```

The module shall not create benefit plans or enrol employees.

### 44\. Leave valuation

```text
leave_valuation/
├── mod.rs
├── approved_leave_reference.rs
├── paid_leave.rs
├── unpaid_leave.rs
├── sick_leave.rs
├── parental_leave.rs
├── annual_leave.rs
├── special_leave.rs
├── encashment.rs
├── termination_leave.rs
├── valuation_basis.rs
├── remuneration_adjustment.rs
├── accrued_leave_value.rs
└── reconciliation.rs
```

The distinction is fundamental:

\\text{Leave monetary value}
=
\\text{Approved leave quantity}
\\times
\\text{Applicable remuneration rate}

Human Resources supplies the quantity. Payroll calculates the monetary value. Accounting determines whether and how the amount becomes a recognised expense or liability.

Payroll shall never independently modify the underlying leave balance.

### 45\. Reimbursements

```text
reimbursements/
├── mod.rs
├── approved_expense_reference.rs
├── reimbursement_entitlement.rs
├── taxable_treatment.rs
├── payroll_inclusion.rs
├── duplicate_detection.rs
└── reconciliation.rs
```

Expense administration and approval remain with the appropriate expense-owning domain. Payroll coordinates approved reimbursements included in payroll.

### PART XIII — Deductions and contributions

### 46\. Deduction engine

```text
deductions/
├── mod.rs
├── deduction.rs
├── deduction_basis.rs
├── eligibility.rs
├── authorisation.rs
├── priority.rs
├── sequencing.rs
├── protected_earnings.rs
├── deduction_limits.rs
├── insufficient_earnings.rs
├── partial_deduction.rs
├── carry_forward.rs
├── cancellation.rs
└── reconciliation.rs
```

Deductions shall respect applicable statutory priorities, employee authorisation requirements and protected earnings.

### 47\. Statutory deductions

```text
statutory_deductions/
├── mod.rs
├── statutory_reference.rs
├── income_tax.rs
├── social_security.rs
├── mandatory_pension.rs
├── statutory_insurance.rs
├── statutory_levies.rs
├── exemptions.rs
├── thresholds.rs
├── cumulative_basis.rs
└── reconciliation.rs
```

### 48\. Voluntary deductions

```text
voluntary_deductions/
├── mod.rs
├── authorisation_reference.rs
├── union_subscriptions.rs
├── voluntary_pension.rs
├── insurance.rs
├── savings_arrangements.rs
├── employee_loans.rs
├── charitable_deductions.rs
├── cancellation.rs
└── reconciliation.rs
```

Payroll shall not independently administer the underlying loans, savings arrangements or insurance policies.

### 49\. Garnishments

```text
garnishments/
├── mod.rs
├── legal_order_reference.rs
├── authority_validation.rs
├── protected_income.rs
├── priority.rs
├── applicable_limits.rs
├── outstanding_amount.rs
├── calculation.rs
├── expiry.rs
└── reconciliation.rs
```

Legal deductions must be supported by valid authority and jurisdiction-specific rules.

### 50\. Employee contributions

```text
employee_contributions/
├── mod.rs
├── contribution_basis.rs
├── pension.rs
├── social_security.rs
├── medical.rs
├── insurance.rs
├── thresholds.rs
├── ceilings.rs
├── exemptions.rs
├── calculation.rs
└── reconciliation.rs
```

### 51\. Employer contributions

```text
employer_contributions/
├── mod.rs
├── contribution_basis.rs
├── pension.rs
├── social_security.rs
├── medical.rs
├── insurance.rs
├── employment_levies.rs
├── thresholds.rs
├── ceilings.rs
├── calculation.rs
└── reconciliation.rs
```

Employer contributions must remain separate from employee deductions and net remuneration.

### PART XIV — Taxation, pensions and insurance

### 52\. Taxation coordination

```text
taxation_coordination/
├── mod.rs
├── tax_context.rs
├── tax_registration_reference.rs
├── tax_residency_reference.rs
├── taxable_earnings.rs
├── taxable_benefits.rs
├── allowable_deductions.rs
├── exemptions.rs
├── tax_credits.rs
├── withholding_request.rs
├── cumulative_tax_basis.rs
├── annualisation_request.rs
├── tax_result.rs
├── retroactive_tax.rs
└── reconciliation.rs
```

Taxation shall remain authoritative for tax calculation rules.

Payroll shall assemble the appropriate remuneration facts, request authoritative tax calculations and reconcile the returned results.

The architecture shall accommodate PAYE, progressive taxation, flat-rate taxation, cumulative taxation, tax credits, exemptions and other jurisdiction-specific arrangements.

### 53\. Pension coordination

```text
pension_coordination/
├── mod.rs
├── scheme_reference.rs
├── membership_reference.rs
├── pensionable_earnings.rs
├── employee_contribution.rs
├── employer_contribution.rs
├── additional_contribution.rs
├── contribution_ceiling.rs
├── contribution_holiday.rs
├── arrears.rs
├── obligation_reference.rs
└── reconciliation.rs
```

Payroll shall not maintain an independent pension fund or calculate actuarial pension liabilities.

### 54\. Insurance coordination

```text
insurance_coordination/
├── mod.rs
├── policy_reference.rs
├── coverage_reference.rs
├── premium_reference.rs
├── employee_share.rs
├── employer_share.rs
├── payroll_deduction.rs
├── coverage_adjustment.rs
└── reconciliation.rs
```

Insurance owns premium determination, underwriting, policy administration and actuarial risk.

### 55\. Social security

```text
social_security/
├── mod.rs
├── scheme_reference.rs
├── registration_reference.rs
├── contribution_basis.rs
├── employee_contribution.rs
├── employer_contribution.rs
├── thresholds.rs
├── ceilings.rs
├── exemptions.rs
├── statutory_obligation.rs
└── reconciliation.rs
```

Zimbabwe's NSSA and equivalent arrangements worldwide shall be supported through jurisdictional policies, not embedded as the universal model.

### PART XV — Gross pay, net pay and employer cost

### 56\. Gross pay

```text
gross_pay/
├── mod.rs
├── cash_earnings.rs
├── ordinary_earnings.rs
├── variable_earnings.rs
├── adjustments.rs
├── aggregation.rs
└── validation.rs
```

### 57\. Net pay

```text
net_pay/
├── mod.rs
├── gross_reference.rs
├── employee_deductions.rs
├── employee_contributions.rs
├── cash_adjustments.rs
├── reimbursements.rs
├── negative_net_pay.rs
├── calculation.rs
└── validation.rs
```

### 58\. Employer cost

```text
employer_cost/
├── mod.rs
├── gross_remuneration.rs
├── employer_contributions.rs
├── employer_benefits.rs
├── employment_levies.rs
├── additional_costs.rs
├── aggregation.rs
└── validation.rs
```

### Illustrative payroll calculation

Synthetic payroll example — not a statutory tax calculator

Basic salary ($)

Additional earnings ($)

Assessed income tax ($)

Employee contributions ($)

Other deductions ($)

Employer contributions ($)

Gross cash earnings

### $2,300.00

Total deductions

### $400.00

Net remuneration

### $1,900.00

Total employer cost

### $2,450.00

Net remuneration

$1,900.00

Income tax

$250.00

Employee contributions

$100.00

Other deductions

$50.00

Employer contributions

$150.00

Production calculations shall use authoritative exact decimal arithmetic. This example uses simplified cent-based arithmetic for illustration.

The general production model must distinguish cash earnings, taxable earnings, pensionable earnings, noncash benefits, reimbursable expenses and employer costs.

They are not necessarily equal.

### PART XVI — Precision and remuneration controls

### 59\. Minimum remuneration

```text
minimum_remuneration/
├── mod.rs
├── applicable_policy.rs
├── remuneration_basis.rs
├── hourly_equivalent.rs
├── piecework_equivalent.rs
├── permitted_exclusions.rs
├── shortfall.rs
├── adjustment_request.rs
└── compliance_evidence.rs
```

Minimum wage rules shall be jurisdiction-specific and effective-dated.

### 60\. Prorating

```text
prorating/
├── mod.rs
├── basis.rs
├── calendar_days.rs
├── working_days.rs
├── working_hours.rs
├── fixed_divisor.rs
├── partial_employment.rs
├── midperiod_changes.rs
├── multiple_rates.rs
└── validation.rs
```

There shall be no universal assumption that every month contains 30 working or calendar days.

### 61\. Rounding

```text
rounding/
├── mod.rs
├── policy_reference.rs
├── currency_precision.rs
├── statutory_precision.rs
├── intermediate_precision.rs
├── final_precision.rs
├── residual_allocation.rs
└── reconciliation.rs
```

Payroll shall preserve Vimbai's authoritative `Money` representation and applicable six-decimal wire convention.

It shall not:

* Use floating-point arithmetic for authoritative monetary calculations.

* Assume every currency has two decimal places.

* Round every intermediate calculation prematurely.

* Convert invalid monetary inputs into zero.

* Silently discard rounding differences.

### PART XVII — Retroactive processing and adjustments

### 62\. Retroactive payroll

```text
retroactive/
├── mod.rs
├── trigger.rs
├── historical_input_snapshot.rs
├── historical_policy_snapshot.rs
├── affected_periods.rs
├── dependency_analysis.rs
├── recalculation.rs
├── original_result.rs
├── corrected_result.rs
├── difference.rs
├── tax_adjustment.rs
├── contribution_adjustment.rs
├── accounting_request.rs
└── reconciliation.rs
```

Retroactive calculations shall preserve both the original result and corrected result.

\\text{Adjustment}
=
\\text{Corrected entitlement}
-
\\text{Previously recognised entitlement}

The adjustment must account for earlier corrections so that differences are not recognised repeatedly.

### 63\. Adjustments

```text
adjustments/
├── mod.rs
├── adjustment.rs
├── reason.rs
├── earning_adjustment.rs
├── deduction_adjustment.rs
├── contribution_adjustment.rs
├── tax_adjustment.rs
├── effective_period.rs
├── approval_reference.rs
├── original_result_reference.rs
└── reconciliation.rs
```

### 64\. Arrears and overpayments

```text
arrears/
├── mod.rs
├── arrears_reference.rs
├── outstanding_amount.rs
├── affected_period.rs
├── calculation.rs
├── settlement_reference.rs
└── reconciliation.rs

overpayments/
├── mod.rs
├── detection.rs
├── original_result.rs
├── corrected_entitlement.rs
├── recoverable_amount.rs
├── recovery_authorisation.rs
└── reconciliation.rs
```

### 65\. Advances and recoveries

```text
advances/
├── mod.rs
├── advance_reference.rs
├── outstanding_amount.rs
├── authorised_deduction.rs
├── recovery_schedule_reference.rs
└── reconciliation.rs

recoveries/
├── mod.rs
├── recovery_reference.rs
├── authorisation.rs
├── protected_earnings.rs
├── deduction_schedule.rs
├── partial_recovery.rs
├── outstanding_balance_reference.rs
└── reconciliation.rs
```

Underlying employee loan and advance balances remain authoritative in their appropriate financial domains.

### PART XVIII — Termination and retirement remuneration

### 66\. Termination pay

```text
termination_pay/
├── mod.rs
├── termination_reference.rs
├── final_ordinary_earnings.rs
├── outstanding_overtime.rs
├── notice_pay.rs
├── severance.rs
├── redundancy.rs
├── gratuity.rs
├── leave_encashment.rs
├── outstanding_bonus.rs
├── deductions.rs
├── statutory_treatment.rs
├── final_calculation.rs
└── reconciliation.rs
```

Human Resources establishes the approved employment termination and applicable employment facts.

Payroll calculates the final monetary consequences.

### 67\. Retirement pay

```text
retirement_pay/
├── mod.rs
├── retirement_reference.rs
├── final_remuneration.rs
├── retirement_gratuity.rs
├── accrued_entitlements.rs
├── pension_transition_reference.rs
├── final_contributions.rs
└── reconciliation.rs
```

Pensions remains responsible for pension benefits and pension scheme liabilities.

### PART XIX — International and complex payroll

### 68\. Expatriate payroll

```text
expatriate_payroll/
├── mod.rs
├── assignment_reference.rs
├── home_jurisdiction.rs
├── host_jurisdiction.rs
├── expatriate_allowances.rs
├── tax_equalisation.rs
├── tax_protection.rs
├── hypothetical_tax.rs
├── split_remuneration.rs
├── social_security_coordination.rs
└── reconciliation.rs
```

### 69\. Multi-currency payroll

```text
multi_currency/
├── mod.rs
├── contract_currency.rs
├── calculation_currency.rs
├── settlement_currency.rs
├── functional_currency_reference.rs
├── exchange_rate_reference.rs
├── conversion_request.rs
├── split_currency.rs
├── rounding_residual.rs
└── reconciliation.rs
```

Currency conversion shall use authoritative exchange-rate evidence and shared monetary operations.

### 70\. Multi-jurisdiction payroll

```text
multi_jurisdiction/
├── mod.rs
├── jurisdiction_resolution.rs
├── employment_location_reference.rs
├── tax_residency_reference.rs
├── applicable_legislation.rs
├── treaty_reference.rs
├── social_security_agreement.rs
├── allocation_basis.rs
├── multiple_obligations.rs
└── reconciliation.rs
```

### 71\. Multiple employment relationships

```text
multi_employment/
├── mod.rs
├── employment_references.rs
├── separate_calculations.rs
├── combined_basis.rs
├── shared_thresholds.rs
├── statutory_aggregation.rs
├── duplicate_detection.rs
└── reconciliation.rs
```

A worker may have multiple employment relationships. Their identities must not be collapsed into a single employment record.

Cross-employer aggregation shall occur only when legally applicable and authorised.

### 72\. Shadow payroll

```text
shadow_payroll/
├── mod.rs
├── arrangement_reference.rs
├── reporting_basis.rs
├── host_tax_obligations.rs
├── home_payroll_reference.rs
├── duplicate_remuneration_control.rs
├── calculation.rs
└── reconciliation.rs
```

Shadow payroll must not duplicate actual employee remuneration or employer expenses.

### 73\. Contractor remuneration

```text
contractor_remuneration/
├── mod.rs
├── contractor_reference.rs
├── contract_reference.rs
├── classification_evidence.rs
├── approved_remuneration.rs
├── withholding_request.rs
├── applicable_contributions.rs
└── reconciliation.rs
```

Independent contractor invoices shall ordinarily remain within Purchases and Payables. Payroll shall process contractor remuneration only where the applicable arrangement requires payroll treatment.

### PART XX — Industry and public-sector support

### 74\. Public-sector payroll

```text
public_sector/
├── mod.rs
├── salary_scale_reference.rs
├── grade_reference.rs
├── statutory_allowances.rs
├── appropriation_reference.rs
├── budget_control_reference.rs
├── public_service_contributions.rs
├── arrears.rs
└── reconciliation.rs
```

Human Resources owns grades and employment appointments. Public Finance and Budgeting own appropriation and budget controls.

### 75\. Sector profiles

```text
sector_profiles/
├── mod.rs
├── registry.rs
├── agriculture.rs
├── mining.rs
├── manufacturing.rs
├── construction.rs
├── transport.rs
├── logistics.rs
├── retail.rs
├── hospitality.rs
├── healthcare.rs
├── education.rs
├── banking.rs
├── insurance.rs
├── technology.rs
├── government.rs
├── nonprofit.rs
└── custom.rs
```

Industry-specific rules shall extend the common payroll engine rather than introduce independent payroll engines for each industry.

### PART XXI — Payroll obligations and reconciliation

### 76\. Obligations

```text
obligations/
├── mod.rs
├── aggregate.rs
├── obligation_identity.rs
├── employee_remuneration.rs
├── tax_withholding.rs
├── pension_contribution.rs
├── social_security.rs
├── insurance_contribution.rs
├── third_party_deduction.rs
├── employer_contribution.rs
├── due_date.rs
├── outstanding_reference.rs
└── reconciliation.rs
```

These records describe calculated payroll obligations and their authoritative financial references.

They shall not become a competing general-purpose liabilities register.

### 77\. Remittance coordination

```text
remittance_coordination/
├── mod.rs
├── statutory_schedule.rs
├── employee_schedule.rs
├── contribution_schedule.rs
├── third_party_schedule.rs
├── due_date.rs
├── reporting_reference.rs
├── external_confirmation.rs
└── reconciliation.rs
```

Payroll shall prepare schedules and record authoritative evidence of externally completed remittances.

### 78\. Settlement reconciliation

```text
settlement_reconciliation/
├── mod.rs
├── obligation_reference.rs
├── settlement_reference.rs
├── matching.rs
├── partial_settlement.rs
├── outstanding_amount.rs
├── rejected_settlement.rs
├── duplicate_detection.rs
├── discrepancy.rs
└── verification.rs
```

The existence of a calculated net remuneration amount does not prove that the employee has received it.

### PART XXII — Payslips and payroll records

### 79\. Payslips

```text
payslips/
├── mod.rs
├── payslip_identity.rs
├── financial_content.rs
├── employment_reference.rs
├── earning_lines.rs
├── deduction_lines.rs
├── contribution_lines.rs
├── taxable_bases.rs
├── net_remuneration.rs
├── year_to_date.rs
├── versioning.rs
├── correction.rs
├── confidentiality.rs
└── verification.rs
```

Payroll owns the authoritative financial content of a payslip.

Document rendering, PDF generation and distribution shall use the appropriate Reporting and document infrastructure.

### 80\. Payroll register

```text
payroll_register/
├── mod.rs
├── register_identity.rs
├── run_reference.rs
├── employee_results.rs
├── earning_totals.rs
├── deduction_totals.rs
├── contribution_totals.rs
├── employer_cost_totals.rs
├── currency_totals.rs
├── validation.rs
└── reconciliation.rs
```

### 81\. Year-to-date records

```text
year_to_date/
├── mod.rs
├── tax_year_reference.rs
├── earnings.rs
├── taxable_earnings.rs
├── pensionable_earnings.rs
├── deductions.rs
├── contributions.rs
├── employer_cost.rs
├── opening_values.rs
├── adjustments.rs
├── cumulative_thresholds.rs
└── reconciliation.rs
```

Year-to-date calculations shall prevent duplicated accumulation following retries or retrospective adjustments.

### 82\. Historical payroll

```text
historical/
├── mod.rs
├── as_of.rs
├── effective_time.rs
├── recorded_time.rs
├── calculation_time.rs
├── policy_history.rs
├── input_history.rs
├── result_history.rs
├── reconstruction.rs
└── verification.rs
```

Users shall be able to inspect payroll information as it was originally calculated and as subsequently corrected.

### PART XXIII — Forecasting, simulations and actuarial integration

### 83\. Forecasting

```text
forecasting/
├── mod.rs
├── forecast_context.rs
├── workforce_plan_reference.rs
├── compensation_assumptions.rs
├── headcount_assumptions.rs
├── salary_growth.rs
├── overtime_assumptions.rs
├── contribution_assumptions.rs
├── future_payroll_cost.rs
├── scenario_reference.rs
└── uncertainty.rs
```

Human Resources owns workforce planning. Payroll calculates the financial implications of approved workforce scenarios.

### 84\. Simulation

```text
simulation/
├── mod.rs
├── scenario.rs
├── salary_change.rs
├── contribution_change.rs
├── tax_change.rs
├── workforce_change.rs
├── remuneration_comparison.rs
├── employer_cost_comparison.rs
├── sensitivity_request.rs
└── result.rs
```

Simulated payroll must never create actual employee obligations or financial postings.

### 85\. Actuarial integration

```text
actuarial_integration/
├── mod.rs
├── workforce_cashflow_inputs.rs
├── salary_projection_inputs.rs
├── contribution_projection_inputs.rs
├── retirement_reference.rs
├── mortality_assumption_reference.rs
├── turnover_assumption_reference.rs
├── actuarial_model_reference.rs
├── actuarial_result_reference.rs
└── reconciliation.rs
```

Payroll shall provide employment-related monetary inputs to actuarial models.

It shall not duplicate:

* Mortality modelling.

* Survival probabilities.

* Pension liability valuation.

* Discounting mathematics.

* Insurance reserving.

* Defined-benefit actuarial calculations.

* Long-term actuarial risk models.

These remain within Common Actuarial, Pensions, Insurance and the appropriate financial domains.

Accounting shall determine recognition under applicable employee benefit standards.

### PART XXIV — Costing and budgeting integration

### 86\. Labour costing

```text
labour_costing/
├── mod.rs
├── labour_cost_components.rs
├── department_reference.rs
├── project_reference.rs
├── cost_centre_reference.rs
├── production_reference.rs
├── approved_time_reference.rs
├── allocation_request.rs
├── allocation_result.rs
├── unallocated_cost.rs
└── reconciliation.rs
```

Payroll calculates labour remuneration and employer contributions.

Costing determines how those costs are allocated to products, projects, departments, services and other cost objects.

Payroll shall not create an independent cost allocation engine.

### 87\. Budgeting integration

```text
budgeting_integration/
├── mod.rs
├── payroll_budget_reference.rs
├── forecast_request.rs
├── actual_cost_reference.rs
├── commitment_reference.rs
├── budget_control_request.rs
├── variance_reference.rs
└── reconciliation.rs
```

Budgeting remains authoritative for budget formulation, allocation and variance analysis.

### PART XXV — Accounting and Ledger Core integration

### 88\. Accounting integration

```text
accounting_integration/
├── mod.rs
├── economic_event_reference.rs
├── recognition_evidence.rs
├── remuneration_event.rs
├── employer_contribution_event.rs
├── deduction_event.rs
├── benefit_event.rs
├── accrued_remuneration.rs
├── retroactive_adjustment.rs
├── termination_event.rs
├── accounting_request.rs
├── accounting_receipt.rs
├── recognition_status.rs
└── reconciliation.rs
```

The existing:

```text
domains/accounting/src/payroll.rs
```

shall remain the authoritative payroll accounting integration until an approved architectural refactoring establishes otherwise.

The Payroll crate must not reproduce its journal generation logic.

### 89\. Illustrative accounting relationship

For the earlier illustrative payroll calculation:

| Financial consequence          | Debit  | Credit |
| ------------------------------ | ------ | ------ |
| Gross remuneration expense     | $2,300 | —      |
| Employer contribution expense  | $150   | —      |
| Employee remuneration payable  | —      | $1,900 |
| Tax withheld payable           | —      | $250   |
| Employee contributions payable | —      | $100   |
| Other deductions payable       | —      | $50    |
| Employer contributions payable | —      | $150   |
| Total                          | $2,450 | $2,450 |

This illustrates the financial relationship only.

The existing Accounting implementation groups certain liabilities into a deductions account with itemised evidence. The example above does not claim that the current implementation generates these seven separate lines.

Account selection, grouping, recognition and posting remain Accounting responsibilities.

### 90\. Financial references

```text
financial_references/
├── mod.rs
├── payroll_result_reference.rs
├── payable_reference.rs
├── liability_reference.rs
├── tax_obligation_reference.rs
├── pension_obligation_reference.rs
├── accounting_event_reference.rs
├── journal_reference.rs
├── ledger_receipt.rs
└── verification_reference.rs
```

### 91\. Ledger guarantees

Payroll integration shall preserve:

| Guarantee                | Required behaviour                                                 |
| ------------------------ | ------------------------------------------------------------------ |
| Atomicity                | No partially committed authoritative journal                       |
| Consistency              | Payroll financial facts satisfy required relationships             |
| Isolation                | Concurrent runs cannot corrupt shared obligations                  |
| Durability               | Committed results survive failures                                 |
| Immutability             | Finalised history cannot be silently rewritten                     |
| Determinism              | Identical validated inputs produce reproducible results            |
| Idempotency              | Retried operations do not duplicate obligations                    |
| Traceability             | Financial records resolve to payroll evidence                      |
| Recoverability           | Interrupted processing can resume safely                           |
| Independent verification | Results can be verified outside the original calculation execution |

Payroll shall consume these ledger guarantees through the existing architecture, not implement a separate ledger.

### PART XXVI — Reconciliation and internal controls

### 92\. Reconciliation

```text
reconciliation/
├── mod.rs
├── case.rs
├── employment_matching.rs
├── compensation_matching.rs
├── time_matching.rs
├── leave_matching.rs
├── benefit_matching.rs
├── gross_pay_matching.rs
├── deduction_matching.rs
├── contribution_matching.rs
├── tax_matching.rs
├── net_pay_matching.rs
├── employer_cost_matching.rs
├── accounting_matching.rs
├── ledger_receipt_matching.rs
├── settlement_matching.rs
├── discrepancies.rs
├── resolution.rs
└── verification.rs
```

### 93\. Controls

```text
controls/
├── mod.rs
├── control_context.rs
├── segregation_of_duties.rs
├── employment_validation.rs
├── duplicate_worker_detection.rs
├── duplicate_run_detection.rs
├── abnormal_remuneration.rs
├── unauthorised_adjustment.rs
├── deduction_limits.rs
├── negative_net_pay.rs
├── statutory_validation.rs
├── total_validation.rs
├── financial_reference_validation.rs
└── override_evidence.rs
```

### 94\. Approvals

```text
approvals/
├── mod.rs
├── approval_requirement.rs
├── calculation_review.rs
├── payroll_approval.rs
├── adjustment_approval.rs
├── authority_reference.rs
├── decision_reference.rs
├── conditional_approval.rs
├── rejection.rs
├── expiry.rs
└── revocation.rs
```

Workflow executes generic approvals. Payroll defines the business conditions that require approval.

### 95\. Compliance

```text
compliance/
├── mod.rs
├── jurisdiction_context.rs
├── statutory_requirements.rs
├── remuneration_requirements.rs
├── deduction_requirements.rs
├── contribution_requirements.rs
├── reporting_requirements.rs
├── assessment_request.rs
├── decision_reference.rs
├── exceptions.rs
└── remediation.rs
```

Payroll shall not duplicate the general regulatory policy engine.

### PART XXVII — Evidence and intelligence

### 96\. Evidence

```text
evidence/
├── mod.rs
├── evidence_reference.rs
├── input_snapshot.rs
├── policy_snapshot.rs
├── calculation_trace.rs
├── intermediate_values.rs
├── rounding_evidence.rs
├── authority_reference.rs
├── approval_evidence.rs
├── financial_evidence.rs
├── reconciliation_evidence.rs
├── integrity_reference.rs
└── verification.rs
```

Every material payroll result must explain:

* Which employment facts were used.

* Which remuneration terms were applicable.

* Which policy versions were applied.

* Which calculation steps were performed.

* Which rates and bases were used.

* Which rounding rules were applied.

* Who authorised the result.

* Which accounting and ledger references resulted.

### 97\. Payroll intelligence

```text
intelligence/
├── mod.rs
├── rules/
│   ├── mod.rs
│   ├── registry.rs
│   ├── evaluation.rs
│   └── explanations.rs
├── detection/
│   ├── mod.rs
│   ├── duplicate_remuneration.rs
│   ├── unexpected_salary_change.rs
│   ├── unusual_overtime_cost.rs
│   ├── excessive_deductions.rs
│   ├── missing_contributions.rs
│   ├── expired_policy.rs
│   ├── inactive_employment_reference.rs
│   └── reconciliation_anomaly.rs
├── opportunities/
│   ├── mod.rs
│   ├── calculation_improvement.rs
│   ├── cost_visibility.rs
│   ├── policy_update.rs
│   └── reconciliation_improvement.rs
└── recommendations/
    ├── mod.rs
    ├── recommendation.rs
    ├── evidence.rs
    ├── confidence.rs
    └── limitations.rs
```

Payroll intelligence shall function without requiring an external AI model.

It shall not autonomously change employment terms, salaries, deductions or finalised payroll results.

### PART XXVIII — Queries, projections and reporting

### 98\. Queries

```text
queries/
├── mod.rs
├── payroll_run.rs
├── payroll_runs.rs
├── worker_result.rs
├── payroll_period.rs
├── payslip.rs
├── earnings.rs
├── deductions.rs
├── contributions.rs
├── employer_cost.rs
├── outstanding_obligations.rs
├── year_to_date.rs
├── historical.rs
├── filtering.rs
├── pagination.rs
└── authorisation.rs
```

No fixed record limit shall silently truncate a complete payroll query.

### 99\. Projections

```text
projections/
├── mod.rs
├── payroll_summary.rs
├── payroll_register.rs
├── remuneration_summary.rs
├── deduction_summary.rs
├── contribution_summary.rs
├── employer_cost_summary.rs
├── department_cost_reference.rs
├── jurisdiction_summary.rs
├── currency_summary.rs
├── outstanding_obligations.rs
├── reconciliation_status.rs
├── checkpoints.rs
├── freshness.rs
└── rebuild.rs
```

### 100\. Metrics

```text
metrics/
├── mod.rs
├── gross_remuneration.rs
├── net_remuneration.rs
├── employer_cost.rs
├── overtime_cost.rs
├── contribution_cost.rs
├── benefit_cost.rs
├── adjustment_frequency.rs
├── calculation_accuracy.rs
├── processing_duration.rs
├── reconciliation_rate.rs
└── exception_rate.rs
```

### Illustrative payroll dashboard

Example organisation · Synthetic payroll data

Workers processed

### 1,248

Gross remuneration

### $624,000

Net remuneration

### $493,000

Total employer cost

### $681,000

Monthly payroll cost

Calculation exceptions

3

Awaiting approval

12

Reconciled results

99.2%

Payroll supplies authorised financial data. Reporting and application interfaces own presentation.

### PART XXIX — Events and persistence

### 101\. Events

```text
events/
├── mod.rs
├── envelope.rs
├── versioning.rs
├── classification.rs
├── input_events.rs
├── calculation_events.rs
├── payroll_run_events.rs
├── remuneration_events.rs
├── deduction_events.rs
├── contribution_events.rs
├── adjustment_events.rs
├── obligation_events.rs
├── accounting_events.rs
├── reconciliation_events.rs
└── publication_contract.rs
```

Proposed Payroll-owned events:

```text
PayrollRunCreated
PayrollInputsValidated
PayrollCalculationCompleted
PayrollCalculationRejected
PayrollRunApproved
PayrollRunFinalised
PayrollAdjustmentCalculated
PayrollObligationEstablished
PayrollAccountingRequested
PayrollAccountingReceiptRecorded
PayrollSettlementEvidenceRecorded
PayrollReconciliationCompleted
PayrollDiscrepancyDetected
```

Payroll shall consume, rather than redefine, Human Resources events such as employment commencement, approved timesheet, approved leave and compensation revision.

### 102\. Persistence

```text
persistence/
├── mod.rs
├── repository_contract.rs
├── record_kinds.rs
├── record_mapping.rs
├── payroll_run_repository.rs
├── calculation_repository.rs
├── result_repository.rs
├── obligation_repository.rs
├── evidence_repository.rs
├── revision_control.rs
├── transaction_boundary.rs
├── indexes.rs
├── checkpoints.rs
└── consistency.rs
```

The existing `vimbai_store` abstraction shall be reused.

Payroll shall not implement independent SQLite or PostgreSQL providers.

### PART XXX — Integration and interoperability

### 103\. Integration

```text
integration/
├── mod.rs
├── contracts.rs
├── capabilities.rs
├── requests.rs
├── responses.rs
├── human_resources.rs
├── departmental.rs
├── contracts_domain.rs
├── taxation.rs
├── pensions.rs
├── insurance.rs
├── costing.rs
├── budgeting.rs
├── finance.rs
├── treasury.rs
├── payables.rs
├── banking.rs
├── accounting.rs
├── ledger_services.rs
├── reporting.rs
├── workflow.rs
├── compliance.rs
├── security.rs
└── identity.rs
```

These modules shall define Payroll-owned boundary contracts and mappings. They do not authorise direct imports between sibling domain crates.

### 104\. Interoperability

```text
interoperability/
├── mod.rs
├── capabilities.rs
├── mapping.rs
├── validation.rs
├── import/
│   ├── mod.rs
│   ├── legacy_payroll.rs
│   ├── payroll_register.rs
│   ├── opening_balances.rs
│   ├── year_to_date.rs
│   └── structured_records.rs
├── export/
│   ├── mod.rs
│   ├── payroll_register.rs
│   ├── statutory_schedule.rs
│   ├── contribution_schedule.rs
│   ├── payslip_data.rs
│   └── evidence_package.rs
└── standards/
    ├── mod.rs
    ├── jurisdiction_profiles.rs
    ├── payroll_schema_mapping.rs
    └── reporting_mapping.rs
```

Vimbai's Multimodal and OCR capabilities may assist in importing legacy payslips, handwritten wage schedules and payroll records.

Extracted information shall be treated as unverified input until validated.

### PART XXXI — Offline-first operation

### 105\. Offline

```text
offline/
├── mod.rs
├── capabilities.rs
├── local_drafts.rs
├── employment_snapshot_reference.rs
├── cached_policy_reference.rs
├── policy_freshness.rs
├── local_calculation.rs
├── provisional_results.rs
├── pending_authorisation.rs
├── pending_accounting.rs
├── deferred_operations.rs
└── reconnection.rs
```

| Operation                              | Offline capability                                 |
| -------------------------------------- | -------------------------------------------------- |
| Prepare payroll draft                  | Supported                                          |
| Calculate using valid local inputs     | Supported                                          |
| Review historical payroll              | Supported with authorisation                       |
| Simulate remuneration                  | Supported                                          |
| Apply verified cached policies         | Supported within validity constraints              |
| Obtain newly published statutory rates | Requires updated authoritative evidence            |
| Finalise payroll                       | Conditional on local authority and valid policies  |
| Commit accounting results              | Depends on authoritative local ledger availability |
| Confirm external settlement            | Requires authoritative evidence                    |

Offline-first shall not mean financially incorrect or legally unverified processing.

### 106\. Synchronisation

```text
synchronisation/
├── mod.rs
├── revision.rs
├── change_set.rs
├── dependencies.rs
├── conflict_detection.rs
├── conflict_classification.rs
├── merge_policy.rs
├── authoritative_resolution.rs
├── policy_conflicts.rs
├── calculation_conflicts.rs
├── duplicate_suppression.rs
└── reconciliation.rs
```

Finalised payroll results must never be resolved through unrestricted last-write-wins synchronisation.

### PART XXXII — Concurrency and distributed operation

### 107\. Concurrency

```text
concurrency/
├── mod.rs
├── run_revision.rs
├── worker_calculation_identity.rs
├── optimistic_control.rs
├── transition_guards.rs
├── period_ownership.rs
├── cumulative_basis_reservation.rs
├── deduction_reservation.rs
├── idempotency.rs
├── contention.rs
├── retry_safety.rs
└── conflict_resolution.rs
```

Concurrency controls must prevent two simultaneous runs from consuming the same cumulative deduction allowance or duplicating the same remuneration entitlement.

### 108\. Distributed processing

```text
distributed/
├── mod.rs
├── operation_identity.rs
├── coordination_contract.rs
├── ownership.rs
├── partition_context.rs
├── worker_partitioning.rs
├── calculation_partitioning.rs
├── deterministic_aggregation.rs
├── cross_partition_obligations.rs
├── saga_state.rs
├── compensation.rs
├── checkpoints.rs
└── reconciliation.rs
```

Payroll calculations may be partitioned across workers, organisations or processing groups.

However, calculations sharing cumulative thresholds or obligations must be coordinated consistently.

Generic distributed execution belongs to Runtime.

### 109\. Federation

```text
federation/
├── mod.rs
├── organisation_reference.rs
├── trust_context.rs
├── shared_employment_reference.rs
├── cross_organisation_calculation.rs
├── selective_disclosure.rs
├── external_attestation.rs
├── acknowledgement.rs
└── reconciliation.rs
```

Federation shall support authorised coordination between independently operated organisations without exposing complete payroll registers.

### PART XXXIII — Resilience and recovery

### 110\. Resilience

```text
resilience/
├── mod.rs
├── failure_classification.rs
├── dependency_availability.rs
├── degraded_capabilities.rs
├── pending_operations.rs
├── retry_policy_reference.rs
├── calculation_isolation.rs
├── compensation_requirements.rs
└── escalation.rs
```

A failed calculation for one employee should not unnecessarily destroy valid calculations for thousands of unrelated employees.

Run finalisation must nevertheless respect its declared completeness and atomicity requirements.

### 111\. Recovery

```text
recovery/
├── mod.rs
├── interrupted_runs.rs
├── interrupted_calculations.rs
├── pending_approvals.rs
├── pending_accounting_requests.rs
├── missing_ledger_receipts.rs
├── orphaned_references.rs
├── checkpoint_recovery.rs
├── projection_rebuild.rs
├── reconciliation_recovery.rs
├── quarantine.rs
└── recovery_verification.rs
```

### Critical failure scenario

If Accounting commits a payroll journal and Payroll crashes before receiving the receipt, recovery shall retrieve the already committed result using its stable operation identity.

It must not submit a second unrelated journal.

### PART XXXIV — Security and privacy

### 112\. Security

```text
security/
├── mod.rs
├── access_context.rs
├── resource_classification.rs
├── permission_requirements.rs
├── book_isolation.rs
├── organisation_isolation.rs
├── worker_isolation.rs
├── payroll_group_isolation.rs
├── segregation_of_duties.rs
├── sensitive_operations.rs
├── approval_requirements.rs
├── security_decision_reference.rs
├── replay_protection_requirements.rs
└── incident_references.rs
```

Payroll shall integrate with Vimbai's zero-trust security architecture.

Client-supplied claims of identity, role, authority or clearance shall not constitute authoritative evidence.

### 113\. Privacy

```text
privacy/
├── mod.rs
├── salary_confidentiality.rs
├── personal_data_references.rs
├── data_minimisation.rs
├── selective_disclosure.rs
├── payslip_access.rs
├── redaction_requirements.rs
├── retention_requirements.rs
├── jurisdiction_requirements.rs
├── anonymised_analytics.rs
└── disclosure_evidence.rs
```

An employee authorised to view their own payslip must not automatically gain access to another employee's remuneration.

Managers shall receive only the payroll information necessary for their authorised responsibilities.

Payroll shall avoid storing unnecessary personnel, medical, biometric or family information.

### PART XXXV — Compatibility and migration

### 114\. Compatibility

```text
compatibility/
├── mod.rs
├── schema_versions.rs
├── event_versions.rs
├── legacy_benefit_interface.rs
├── legacy_enrolment_interface.rs
├── legacy_leave_interface.rs
├── legacy_payroll_results.rs
├── capability_negotiation.rs
└── deprecated_contracts.rs
```

### 115\. Migration

```text
migration/
├── mod.rs
├── discovery.rs
├── source_inventory.rs
├── consumer_inventory.rs
├── mapping.rs
├── validation.rs
├── identity_preservation.rs
├── benefits_migration.rs
├── enrolment_migration.rs
├── leave_migration.rs
├── historical_payroll_linking.rs
├── financial_reference_linking.rs
├── precision_reconciliation.rs
├── duplicate_detection.rs
├── quarantine.rs
├── single_writer_cutover.rs
├── rollback.rs
└── verification.rs
```

### 116\. Migration sequence for the existing `benefits.rs`

| Stage | Required action                                          |
| ----- | -------------------------------------------------------- |
| 1     | Inventory existing benefit and leave records             |
| 2     | Identify all API and application consumers               |
| 3     | Preserve existing record identities                      |
| 4     | Implement Human Resources authoritative record ownership |
| 5     | Implement Payroll financial input contracts              |
| 6     | Validate historical leave quantities                     |
| 7     | Identify any historical precision loss                   |
| 8     | Reconcile benefit contribution terms                     |
| 9     | Introduce compatibility interfaces                       |
| 10    | Transfer authoritative write ownership                   |
| 11    | Verify historical and current results                    |
| 12    | Retire duplicated operational administration             |
| 13    | Replace benefits.rs with financial-benefits modules      |

The Rust file `benefits.rs` and directory `benefits/mod.rs` must not coexist as competing module definitions.

The transition must be coordinated within the implementation change.

Historical financial records must not be reposted merely because operational ownership has changed.

### PART XXXVI — Performance engineering

### 117\. Performance

```text
performance_engineering/
├── mod.rs
├── workload_profiles.rs
├── calculation_requirements.rs
├── batch_processing.rs
├── streaming_inputs.rs
├── incremental_calculation.rs
├── deterministic_parallelism.rs
├── policy_cache_requirements.rs
├── memory_requirements.rs
├── query_requirements.rs
├── index_requirements.rs
├── backpressure_contract.rs
├── large_payroll_runs.rs
└── performance_evidence.rs
```

### 118\. Scalability targets

| Deployment           | Target workload                                                 |
| -------------------- | --------------------------------------------------------------- |
| Household employer   | One or several workers                                          |
| Sole trader          | Small workforce                                                 |
| Small enterprise     | Multiple payroll groups                                         |
| Large enterprise     | Thousands of concurrent calculations                            |
| Multinational        | Multiple currencies and jurisdictions                           |
| Government           | Large distributed payroll populations                           |
| Federated deployment | Independent organisations coordinating authorised payroll facts |

These are architectural workload targets, not verified benchmark results.

No artificial employee-count ceiling shall be embedded into the Payroll domain.

Resource limits shall remain configurable and enforceable.

### PART XXXVII — Configuration and reference data

### 119\. Configuration

```text
config/
├── README.md
├── capabilities/
│   ├── household.toml
│   ├── sole_trader.toml
│   ├── company.toml
│   └── enterprise.toml
├── policies/
│   ├── remuneration.schema.json
│   ├── deduction.schema.json
│   ├── contribution.schema.json
│   ├── rounding.schema.json
│   └── finalisation.schema.json
└── deployment/
    ├── constrained.toml
    ├── standard.toml
    └── distributed.toml
```

### 120\. Reference data

```text
reference_data/
├── README.md
├── manifest.json
├── remuneration_classifications/
│   └── registry.json
├── deduction_classifications/
│   └── registry.json
├── contribution_classifications/
│   └── registry.json
├── payroll_profiles/
│   ├── registry.json
│   └── jurisdiction_mappings/
├── calculation_profiles/
│   ├── registry.json
│   └── effective_versions/
└── provenance/
    ├── sources.json
    ├── licences.json
    └── checksums.json
```

Statutory tax rates, pension rules and insurance rates shall remain with their authoritative owners.

Payroll-specific mappings shall reference those rules and their effective versions.

### 121\. Schemas

```text
schemas/
├── payroll_run.schema.json
├── payroll_input_snapshot.schema.json
├── payroll_calculation.schema.json
├── earning_result.schema.json
├── deduction_result.schema.json
├── contribution_result.schema.json
├── payroll_result.schema.json
├── payroll_adjustment.schema.json
├── payroll_obligation.schema.json
├── payslip_data.schema.json
├── payroll_event.schema.json
└── payroll_projection.schema.json
```

### PART XXXVIII — Testing and independent verification

### 122\. Internal verification

```text
src/verification/
├── mod.rs
├── invariants.rs
├── input_verifier.rs
├── calculation_verifier.rs
├── remuneration_verifier.rs
├── deduction_verifier.rs
├── contribution_verifier.rs
├── cumulative_basis_verifier.rs
├── obligation_verifier.rs
├── financial_reference_verifier.rs
├── reconciliation_verifier.rs
├── deterministic_replay.rs
└── verification_result.rs
```

### 123\. Tests

```text
tests/
├── common/
│   ├── mod.rs
│   ├── builders.rs
│   └── fixtures.rs
├── foundation.rs
├── employment_inputs.rs
├── compensation_inputs.rs
├── time_inputs.rs
├── leave_inputs.rs
├── benefit_inputs.rs
├── payroll_periods.rs
├── payroll_runs.rs
├── continuous_payroll.rs
├── calculation.rs
├── salaries.rs
├── wages.rs
├── overtime.rs
├── allowances.rs
├── bonuses.rs
├── commissions.rs
├── benefits.rs
├── leave_valuation.rs
├── deductions.rs
├── statutory_deductions.rs
├── garnishments.rs
├── contributions.rs
├── taxation_integration.rs
├── pension_integration.rs
├── insurance_integration.rs
├── gross_pay.rs
├── net_pay.rs
├── employer_cost.rs
├── prorating.rs
├── rounding.rs
├── retroactive.rs
├── termination_pay.rs
├── multi_currency.rs
├── multi_jurisdiction.rs
├── year_to_date.rs
├── simulation.rs
├── accounting_integration.rs
├── ledger_integration.rs
├── reconciliation.rs
├── human_resources_boundary.rs
├── security.rs
├── privacy.rs
├── offline.rs
├── synchronisation.rs
├── concurrency.rs
├── distributed.rs
├── recovery.rs
├── migration.rs
├── property_tests.rs
└── end_to_end.rs
```

### 124\. Independent verification structure

```text
verification/
├── README.md
├── invariant_matrix.md
├── requirements_traceability.md
├── calculation_conformance/
│   ├── ordinary_remuneration.json
│   ├── variable_remuneration.json
│   ├── deduction_cases.json
│   ├── contribution_cases.json
│   ├── rounding_cases.json
│   └── retroactive_cases.json
├── jurisdiction_conformance/
├── deterministic_replay/
├── backend_conformance/
├── concurrency_verification/
├── fault_injection/
├── security_verification/
├── ownership_verification/
└── readiness/
    ├── D0.md
    ├── D1.md
    ├── D2.md
    ├── D3.md
    └── D4.md
```

### 125\. Benchmarks

```text
benches/
├── individual_calculation.rs
├── bulk_calculation.rs
├── concurrent_calculation.rs
├── policy_resolution.rs
├── cumulative_tax_basis.rs
├── retroactive_calculation.rs
├── payroll_reconciliation.rs
├── projection_rebuild.rs
├── constrained_device.rs
└── large_payroll_run.rs
```

Benchmarks shall measure latency distributions, throughput, memory consumption, contention, recovery duration and calculation reproducibility.

### PART XXXIX — Mandatory Payroll invariants

### 126\. Financial and architectural invariants

| ID      | Mandatory requirement                                                                       |
| ------- | ------------------------------------------------------------------------------------------- |
| PAY-001 | Every payroll run has a stable identity.                                                    |
| PAY-002 | Every result belongs to an authorised Book.                                                 |
| PAY-003 | Organisation isolation must be preserved.                                                   |
| PAY-004 | Employment facts must originate from authoritative sources.                                 |
| PAY-005 | Payroll must not create independent employee master records.                                |
| PAY-006 | Payroll must not independently modify employment contracts.                                 |
| PAY-007 | Payroll must not independently approve attendance.                                          |
| PAY-008 | Payroll must not independently modify timesheets.                                           |
| PAY-009 | Payroll must not maintain independent leave balances.                                       |
| PAY-010 | Payroll must not independently enrol employees in benefits.                                 |
| PAY-011 | Monetary calculations must use authoritative Money.                                         |
| PAY-012 | Monetary values must carry applicable currency identity.                                    |
| PAY-013 | Invalid monetary values must not silently become zero.                                      |
| PAY-014 | Floating-point arithmetic must not determine authoritative remuneration.                    |
| PAY-015 | Calculation policies must be versioned.                                                     |
| PAY-016 | Effective dates must be preserved.                                                          |
| PAY-017 | Identical validated inputs must produce reproducible results.                               |
| PAY-018 | Calculation dependencies must be validated.                                                 |
| PAY-019 | Circular calculation dependencies must be rejected.                                         |
| PAY-020 | Intermediate precision must be preserved.                                                   |
| PAY-021 | Rounding must follow applicable policy.                                                     |
| PAY-022 | Rounding residuals must remain traceable.                                                   |
| PAY-023 | Cash and noncash remuneration must remain distinguishable.                                  |
| PAY-024 | Taxable and pensionable earnings must remain distinguishable.                               |
| PAY-025 | Employee deductions must not be counted twice.                                              |
| PAY-026 | Employer contributions must not reduce net pay unless legally attributable to the employee. |
| PAY-027 | Gross remuneration must reconcile to its components.                                        |
| PAY-028 | Net remuneration must reconcile to applicable cash components.                              |
| PAY-029 | Employer cost must reconcile to its components.                                             |
| PAY-030 | Statutory deductions require applicable authoritative rules.                                |
| PAY-031 | Voluntary deductions require valid authorisation.                                           |
| PAY-032 | Garnishments require valid legal authority.                                                 |
| PAY-033 | Protected earnings requirements must be respected.                                          |
| PAY-034 | Deduction priority must be policy-driven.                                                   |
| PAY-035 | Contribution ceilings must be respected.                                                    |
| PAY-036 | Shared cumulative thresholds must not be consumed twice.                                    |
| PAY-037 | Negative net remuneration requires explicit resolution.                                     |
| PAY-038 | Invalid employment references must not produce finalised results.                           |
| PAY-039 | Missing mandatory inputs must be reported.                                                  |
| PAY-040 | Expired policy evidence must not silently remain valid.                                     |
| PAY-041 | Estimated payroll must remain distinguishable from finalised payroll.                       |
| PAY-042 | Simulations must not create actual obligations.                                             |
| PAY-043 | Finalised calculations must remain immutable.                                               |
| PAY-044 | Corrections must preserve original results.                                                 |
| PAY-045 | Retroactive calculations must preserve historical policies.                                 |
| PAY-046 | Adjustment amounts must account for previous corrections.                                   |
| PAY-047 | Duplicate commands must not duplicate remuneration.                                         |
| PAY-048 | Duplicate runs must not duplicate obligations.                                              |
| PAY-049 | Concurrent changes must detect stale revisions.                                             |
| PAY-050 | Payroll must not directly mutate ledger balances.                                           |
| PAY-051 | Payroll must not independently generate authoritative journals.                             |
| PAY-052 | Accounting recognition must remain authoritative in Accounting.                             |
| PAY-053 | Ledger receipts must resolve to authoritative records.                                      |
| PAY-054 | Interrupted accounting requests must be recoverable.                                        |
| PAY-055 | Recovery must not duplicate financial postings.                                             |
| PAY-056 | Calculated obligations must not imply settlement.                                           |
| PAY-057 | Settlement requires authoritative evidence.                                                 |
| PAY-058 | Partial settlement must preserve outstanding obligations.                                   |
| PAY-059 | Payslip financial content must reconcile to the finalised result.                           |
| PAY-060 | Year-to-date accumulation must be idempotent.                                               |
| PAY-061 | Historical payroll must remain reconstructable.                                             |
| PAY-062 | Cross-currency aggregation requires valid conversion evidence.                              |
| PAY-063 | Multiple employment relationships must remain distinct.                                     |
| PAY-064 | Shadow payroll must not duplicate remuneration.                                             |
| PAY-065 | Contractor classification must not be silently altered.                                     |
| PAY-066 | Payroll must not duplicate actuarial models.                                                |
| PAY-067 | Payroll must not duplicate cost allocation engines.                                         |
| PAY-068 | Payroll must not duplicate tax calculation authority.                                       |
| PAY-069 | Payroll must not duplicate pension scheme administration.                                   |
| PAY-070 | Payroll must not duplicate insurance administration.                                        |
| PAY-071 | Projections must be rebuildable.                                                            |
| PAY-072 | Projection freshness must be disclosed.                                                     |
| PAY-073 | Reconciliation differences must remain visible.                                             |
| PAY-074 | Offline provisional results must be clearly identified.                                     |
| PAY-075 | Synchronisation must preserve payroll invariants.                                           |
| PAY-076 | Financial conflicts must not use unrestricted last-write-wins.                              |
| PAY-077 | Confidential remuneration data must be protected.                                           |
| PAY-078 | Employee access must be appropriately scoped.                                               |
| PAY-079 | Cross-organisation disclosure requires authorisation.                                       |
| PAY-080 | Security decisions require authoritative evidence.                                          |
| PAY-081 | Sensitive overrides require traceable authority.                                            |
| PAY-082 | Calculation evidence must remain independently verifiable.                                  |
| PAY-083 | Historical policy changes must not silently rewrite results.                                |
| PAY-084 | Imported payroll records require validation.                                                |
| PAY-085 | Migration must preserve historical identities.                                              |
| PAY-086 | Migrated record types must have one authoritative writer.                                   |
| PAY-087 | Historical financial records must not be reposted during migration.                         |
| PAY-088 | Unsupported jurisdictional rules must be explicitly reported.                               |
| PAY-089 | Business limits must be configurable.                                                       |
| PAY-090 | Queries must not silently truncate complete results.                                        |
| PAY-091 | Runtime resource constraints must be respected.                                             |
| PAY-092 | Independent worker failures must be isolated where appropriate.                             |
| PAY-093 | Run finalisation must satisfy declared completeness requirements.                           |
| PAY-094 | Distributed aggregation must preserve exact monetary results.                               |
| PAY-095 | Every production calculation must have an explanation trace.                                |
| PAY-096 | Every material financial decision must be attributable.                                     |
| PAY-097 | Safe Rust must be enforced.                                                                 |
| PAY-098 | Database neutrality must be preserved.                                                      |
| PAY-099 | Placeholder implementations must not qualify as completed capabilities.                     |
| PAY-100 | Production readiness must be established through independent evidence.                      |

### PART XL — Cargo and library integration

### 127\. Proposed updated manifest

The existing dependency paths are preserved.

```toml
[package]
name = "vimbai_service_payroll"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = """
Universal payroll remuneration calculation,
employment-related monetary obligations,
contributions, deductions and reconciliation.
"""

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

Additional dependencies shall be introduced only after workspace reconciliation establishes their necessity and compatibility.

### 128\. Proposed initial library entry point

```rust
#![forbid(unsafe_code)]

//! Universal payroll calculation and financial
//! coordination services.
//!
//! Payroll consumes authoritative employment
//! facts and calculates remuneration,
//! deductions, contributions and associated
//! monetary obligations.
//!
//! Employment administration belongs to
//! Human Resources.
//!
//! Financial recognition belongs to Accounting.
//! Authoritative postings belong to Ledger Core.

pub mod foundation;
pub mod context;
pub mod policies;

pub mod employment_inputs;
pub mod compensation_inputs;
pub mod time_inputs;
pub mod leave_inputs;
pub mod benefit_inputs;

pub mod payroll_periods;
pub mod payroll_runs;
pub mod calculation;

pub mod remuneration;
pub mod earnings;
pub mod deductions;

pub mod gross_pay;
pub mod net_pay;
pub mod employer_cost;

pub mod accounting_integration;
pub mod reconciliation;
pub mod verification;
```

The existing `benefits` module shall remain available during migration until its replacement and compatibility requirements have been satisfied.

Modules shall only be exported once their implementations exist.

### PART XLI — End-to-end processing

### 129\. Payroll lifecycle

1

Employment facts

Human Resources supplies approved employment, time, leave and compensation evidence.

2

Input validation

Payroll validates authority, completeness and effective dates.

3

Policy resolution

Applicable remuneration, taxation and contribution rules are established.

4

Calculation

Gross earnings, deductions, contributions and net remuneration are calculated.

5

Review and approval

Required controls and authorised approvals are satisfied.

6

Finalisation

An immutable, versioned payroll result is established.

7

Accounting recognition

Accounting receives the economic facts and determines financial treatment.

8

Ledger commitment

Authoritative financial records are committed and verified.

9

Settlement reconciliation

External settlement evidence is matched against obligations.

10

Continuous visibility

Authorised payroll and financial projections remain current.

### 130\. Continuous financial visibility

An organisation shall be able to inspect, subject to authority:

| Time            | Available information                              |
| --------------- | -------------------------------------------------- |
| Any minute      | Latest calculated payroll and projection freshness |
| Any hour        | Accrued and estimated employment costs             |
| Any day         | Approved remuneration and outstanding obligations  |
| Any week        | Payroll costs and deduction summaries              |
| Any month       | Period payroll results and reconciliation          |
| Any year        | Annual and cumulative payroll information          |
| Historical date | Reconstructed historical payroll position          |

Users shall not be required to wait for an arbitrary monthly closing event to view valid financial information.

Estimates, recognised liabilities and committed financial records must remain clearly distinguishable.

### PART XLII — Implementation roadmap

### 131\. Implementation sequence

| Phase | Deliverable                                                |
| ----- | ---------------------------------------------------------- |
| 1     | Complete repository governance reconciliation              |
| 2     | Complete Payroll and Human Resources design reconciliation |
| 3     | Approve authoritative ownership boundaries                 |
| 4     | Inventory existing benefits consumers                      |
| 5     | Preserve existing package and dependencies                 |
| 6     | Implement foundation types                                 |
| 7     | Implement authorised payroll context                       |
| 8     | Implement policy resolution                                |
| 9     | Implement Human Resources input contracts                  |
| 10    | Implement employment snapshots                             |
| 11    | Implement compensation snapshots                           |
| 12    | Implement time input validation                            |
| 13    | Implement leave input validation                           |
| 14    | Implement benefit input validation                         |
| 15    | Migrate operational benefits administration                |
| 16    | Migrate operational leave administration                   |
| 17    | Implement payroll groups                                   |
| 18    | Implement payroll periods                                  |
| 19    | Implement payroll runs                                     |
| 20    | Implement deterministic calculation engine                 |
| 21    | Implement ordinary salaries and wages                      |
| 22    | Implement overtime and allowances                          |
| 23    | Implement variable remuneration                            |
| 24    | Implement monetary benefits                                |
| 25    | Implement leave valuation                                  |
| 26    | Implement deductions                                       |
| 27    | Implement employee contributions                           |
| 28    | Implement employer contributions                           |
| 29    | Integrate Taxation                                         |
| 30    | Integrate Pensions and Insurance                           |
| 31    | Implement gross and net remuneration                       |
| 32    | Implement employer cost                                    |
| 33    | Implement rounding and prorating                           |
| 34    | Implement retroactive calculations                         |
| 35    | Implement termination remuneration                         |
| 36    | Implement multi-currency processing                        |
| 37    | Implement multi-jurisdiction processing                    |
| 38    | Implement cumulative payroll calculations                  |
| 39    | Implement payroll obligations                              |
| 40    | Implement payslip financial content                        |
| 41    | Integrate existing Accounting payroll service              |
| 42    | Verify ledger integration                                  |
| 43    | Implement settlement reconciliation                        |
| 44    | Implement continuous payroll                               |
| 45    | Integrate Costing and Budgeting                            |
| 46    | Implement forecasts and simulations                        |
| 47    | Integrate actuarial calculation inputs                     |
| 48    | Implement payroll intelligence                             |
| 49    | Implement queries and projections                          |
| 50    | Implement offline processing                               |
| 51    | Implement synchronisation                                  |
| 52    | Implement concurrency controls                             |
| 53    | Implement distributed processing                           |
| 54    | Implement federated coordination                           |
| 55    | Implement security and privacy controls                    |
| 56    | Implement recovery and fault injection                     |
| 57    | Complete historical migration                              |
| 58    | Verify backend conformance                                 |
| 59    | Complete performance benchmarks                            |
| 60    | Complete independent D4 assessment                         |

### 132\. First production vertical slice

Before implementing every specialised payroll arrangement, Vimbai should demonstrate the following complete working pathway:

* Human Resources establishes an approved employment relationship.

* Approved salary and working-time evidence become available.

* Payroll validates the inputs.

* Payroll calculates ordinary remuneration.

* Applicable tax and contribution calculations are obtained.

* Gross and net remuneration are calculated.

* Employer cost is established.

* The payroll result is approved and finalised.

* Payslip financial content is generated.

* Accounting receives the payroll facts.

* Ledger Services obtains an authoritative ledger commitment.

* Payroll records and verifies the receipt.

* External settlement evidence is reconciled.

* Current payroll and financial projections become available.

* Crash recovery demonstrates that no duplicate obligation or journal is created.

This establishes the foundation on which all advanced payroll capabilities can be built.

### PART XLIII — D4 readiness requirements

### 133\. Mandatory acceptance checklist

### Payroll readiness assessment

0/44

Manual acceptance checklist. Selecting a requirement does not constitute technical verification.

Complete repository governance reconciliation

Human Resources ownership boundaries approved

Existing benefits consumers reconciled

Operational benefit administration migrated

Operational leave administration migrated

Single authoritative writer verified

Workspace compilation successful

Safe Rust enforcement verified

Authoritative Money integration verified

Employment input validation verified

Policy versioning verified

Deterministic calculation verified

Ordinary remuneration verified

Variable remuneration verified

Deduction priorities verified

Employee contributions verified

Employer contributions verified

Taxation integration verified

Pension integration verified

Insurance integration verified

Gross and net reconciliation verified

Employer cost reconciliation verified

Retroactive calculations verified

Multi-currency processing verified

Multi-jurisdiction processing verified

Payslip financial accuracy verified

Continuous payroll verified

Accounting integration verified

Ledger commitment verification completed

Settlement reconciliation verified

Book and organisation isolation verified

Zero-trust enforcement verified

Payroll confidentiality verified

Idempotency verified

Concurrency verified

Offline processing verified

Synchronisation verified

Distributed processing verified

Crash recovery verified

Historical migration verified

SQLite and PostgreSQL conformance verified

Performance benchmarks completed

No placeholder implementations

Independent D4 assessment completed

Copy readiness checklist

### PART XLIV — Final architectural position

### 134\. What Payroll shall become

The Payroll crate shall become a universal, deterministic and independently verifiable employment remuneration engine capable of supporting individual employers, households, sole traders, companies, multinational organisations, public institutions and governments.

It shall support continuous payroll visibility, complex remuneration arrangements, international employment, statutory obligations, exact monetary calculations, distributed processing and comprehensive financial integration.

It shall remain lightweight enough for an offline mobile device while supporting large-scale enterprise deployments.

### 135\. Final separation of responsibilities

| Domain          | Fundamental question                                                     |
| --------------- | ------------------------------------------------------------------------ |
| Human Resources | Who works, under what terms, and with what approved entitlements?        |
| Payroll         | How much remuneration and employment-related monetary obligation arises? |
| Taxation        | What statutory tax treatment applies?                                    |
| Pensions        | What pension obligations and scheme rules apply?                         |
| Insurance       | What insurance coverage and premium obligations apply?                   |
| Costing         | Where should employment costs be allocated?                              |
| Budgeting       | What employment expenditure is planned and authorised?                   |
| Accounting      | How should the financial consequences be recognised?                     |
| Ledger Core     | What authoritative financial records have been committed?                |

Human Resources manages people and employment. Payroll manages the monetary consequences of employment. Accounting manages financial recognition. Ledger Core maintains authoritative financial truth.

This separation must remain intact regardless of how large or sophisticated Vimbai becomes.

### 136\. Repository verification and limitations

| Verification activity                      | Status                      |
| ------------------------------------------ | --------------------------- |
| Current repository commit identified       | Verified                    |
| Complete Payroll directory inventory       | Verified                    |
| Existing Payroll manifest                  | Fully inspected             |
| Existing Payroll library entry point       | Fully inspected             |
| Existing benefits implementation           | Partially inspected         |
| Existing Accounting payroll implementation | Partially inspected         |
| Existing Payroll design document           | Partially inspected         |
| Existing Human Resources design document   | Partially inspected         |
| Human Resources ownership collision        | Identified                  |
| Proposed ownership resolution              | Specified, not yet approved |
| Complete existing design reconciliation    | Pending                     |
| Complete ADR and dependency audit          | Pending                     |
| Implementation                             | Not performed               |
| Compilation and testing                    | Not performed               |
| Repository modification                    | None                        |

The principal architectural decision in this rewrite is to transfer operational benefit administration, enrolment and leave administration to Human Resources while preserving all payroll-related monetary calculations within Payroll.

This is a proposed ownership transition, not an already implemented repository change. A complete reading and reconciliation of both existing design documents, their consumers and applicable architectural decisions remains necessary before replacing the existing normative specification.

Recommended document location:

```text
rust/crates/domains/payroll/PAYROLL-DESIGN.md
```

Final target: A secure, sovereign, scalable, exact, continuous, resilient, offline-first and independently verifiable Payroll domain that integrates with Human Resources and Vimbai's financial infrastructure without duplicating their responsibilities.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 079 implementation handoff reconciliation.** Employee status is not authority to route reimbursement through payroll. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Approved job time and cost-rate inputs are not Payroll liability or payment; Payroll remains independently authoritative. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Keep sealed run and correction separately addressable; approved payroll carries exact configured components, not posting or settlement evidence. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 115 reconciliation.** Distinguish benefits and leave facts, computations, approved runs, posted liabilities and verified payment application without moving money. See [depth review](../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md).


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns payroll lifecycle and authority reconciliation. The original design below is preserved from the repository.

# Does not own

This file does not own upstream sources, grant issuance, journal durability, or independent settlement.

# Invariants

Observed pinned source `rust/crates/domains/payroll/src/benefits.rs:123` (`pub fn benefit_plans_offered(`): The payroll benefits module provides offered-plan listing separately from employee enrolment and leave accrual records.

Revision 59 source observation at 2187ba166dcc (blob cfaf06f0e62824ca473d86d4f0afd72b8cb3629d): The master lays out run snapshots and immutable finalized records alongside legacy benefits and leave.

Proposed qualified behavior: Freeze employer, worker population, input coverage and policy versions. Accounting posting, payroll funding and observed payment application are separate outcomes.

Revision 38 source observation at 2187ba166dcc (blob cfaf06f0e62824ca473d86d4f0afd72b8cb3629d): Existing Payroll contains benefits and leave compatibility records.

Proposed protected behavior: Take approved time snapshot by stable version; only Payroll selects pay rule and only Accounting prepares posting.

Revision 36 source observation at 2187ba166dcc (blob cfaf06f0e62824ca473d86d4f0afd72b8cb3629d): Current Benefits stores offered plans and employee enrollments; Accounting posts payroll effects through a different module.

Proposed protected behavior: Pension administration owns scheme membership and credited service; Payroll owns earnings and deduction inputs. No duplicated authority or automatic contribution application.

Revision 19, source observation at 2187ba166dcc (Git blob cfaf06f0e62824ca473d86d4f0afd72b8cb3629d): The original design predates this pin and the implementation module remains benefits-only; keep its feature catalogue intact.

Proposed protected behavior: Use immutable Draft, Calculated, Approved and PostingPending revisions; terminal Posted references the complete owner receipt. Settlement is a separate derived projection. Correction binds original receipt and has a new approved revision, distinct operation key and explicit cut; legacy history remains readable. No money is transmitted by Vimbai.

Preserve existing behavior and public names unless separate migration evidence qualifies a change.

Reconciliation rule: Administrative plan catalogue identity and edition remain independent from enrolment observations and payroll results; listed plan does not imply membership or deductions.

# Integration

```text
scoped owner evidence
   ↓
rust/crates/domains/payroll/PAYROLL-DESIGN.md
   ↓
authorized consumer
```

# Scalability

No semantic limit is imposed on eligible records or exact quantity precision. Bound working sets by explicit per-scope budgets.

# Determinism

Freeze policy and evidence versions; order scoped effects by stable identity.

# Resource safety

Use Safe Rust and native concurrency in the implementation. Do not keep database locks during external lookups.

# Errors

Refusal, stale revision, conflict and unknown outcome have separate meanings.

# Serialization

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Versioned scoped IDs and effective/revision cuts. Preserve exact decimal strings with their currency or time unit, and explicit missing and withheld states where applicable.

Protected representation: Preserve approved Payroll evidence references but never copy beneficiary descriptions into general reporting.

Protected representation: Persist immutable source identity, calculation digest, approver proof, cut, account resolution and journal attribution. Restrict employee-specific reads independently of aggregate payroll visibility.

Keep typed scope, exact values and immutable evidence identifiers.

# Testing

File-specific proposed acceptance (NotRun): Mock plan B offered in catalogue with no observed enrolment or payroll record; show plan listing and both enrolment and deduction evidence unresolved.

Proposed acceptance IDs WFX01, WFX03, WFX04, WFX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs WF01, WF03, WF04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP10, IP11, IP12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PR01, PR03, PR04, PR13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Keep compatibility tests passing. Proposed cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Revision 19: protected run and correction protocol

This protocol is proposed. The legacy benefits, payroll journal and calculation
routes remain in place. No live payments, remittances or filings are performed.

| Record | Required fields and owner |
|---|---|
| Run revision | Payroll owns immutable `(tenant, book, employer, run_id, revision)`, economic period, sorted employee-line IDs, exact currency amounts, calculation digest and predecessor digest if corrected. |
| Approval | The policy/approval owner binds a valid decision to that exact revision digest, current policy generation and entitled actor. Access Control resolves grants; the payroll store does not mint grants from a label. |
| Posting intent | Accounting owns a versioned intent containing approved revision, exact amounts by liability class, scoped account IDs, recognized posting date, period fence and optional original journal receipt for correction. |
| Commit receipt | Qualified persistence commits balanced journal effects and operation identity as one durable unit; Ledger Services verifies receipt by Book, operation kind and operation ID. The Payroll display record is a projection, not the commit authority. |
| Settlement evidence | External bank/provider evidence and its scoped allocation are independent of both the approval and journal. A known journal does not change a run to paid. |

1. Resolve authorized scope before any read or write. Resolve employee identities
   through the owning directory without admitting an unverified alias. Freeze
   the exact amounts, currency, rule versions, rounding policy and source cut.
2. Calculate and validate with Common exact values. Bind approval to the frozen
   revision. Any changed input, eligible workforce, account map, or policy
   requiring reapproval invalidates the pending intent. Do not silently refresh.
3. Admit an operation under `(tenant, book, operation_kind, operation_id)`.
   Hash a versioned canonical encoding of semantic inputs and excluding volatile
   transport fields. Keep record order deterministic using stable line IDs.
   A matching committed intent returns its original authorized result; a digest
   mismatch returns Conflict. Missing or unavailable owner evidence is Unknown
   unless the owner proves no application is possible.
4. In one commit, compare the current period fence and claim operation identity,
   validate final accounting invariants and persist effects plus receipt.
   Serialize same-key submissions and competing period closures at the durable
   owner. Keep CPU work and approvals outside the commit lock. If the store
   cannot provide the primitive, refuse protected execution.
5. Read back before labeling a run Posted. On a legacy partial write, quarantine
   the run until its journal, amounts, scope and original identity are
   corroborated. Rebuild a projection only; never mutate the old journal or
   create a replacement based on a missing summary. Existing historic formats
   remain readable and unchanged. Deduplicate migration by verified source
   identity, not merely by date, reference or matching total.
6. For corrections, preserve the original graph of effects. Use a new approval
   and correction operation bound to the original receipt. Recognize a signed
   delta or explicit reversal/replacement according to Accounting policy, not
   both for the same cost. Validate the eligible open period at commit; an
   authorized restatement publishes a new report edition and never rewrites old
   posts or previously issued reports.


## Revision 59: exact run and workforce handoff

The file-level contracts for modules named in the master tree are **planned paths**, not Rust source, not implemented features and not new crates. Existing benefits/leave routes and Accounting posting remain available under their current compatibility contracts. Never use a legacy status as evidence of a financial effect it did not own.

### Stable objects and authority

- WorkforceInput is immutable for a run. Bind tenant, Book, employer, pay group, stable worker and contract revisions, effective/record dates, assigned department shares, approved time/absence/break evidence and benefit eligibility. Record source cut and completeness receipt. Human Resources owns approved employment inputs; Payroll consumes the snapshot but cannot update employment or issue an access grant. A shift is made of half-open actual instants with timezone/calendar version. Repeated wall time at offset change remains distinct. Use exact duration and retain a named policy basis for rounding or classification. A missing interval is incomplete, not zero.
- RunIdentity uses employer/Book/pay group/pay period/class plus protected root operation ID; record immutable InputDigest and CalculationDigest. A regular run slot permits one active authoritative run. Worker results include exact line-level quantity, rate and currency, signed class (earning, employee deduction, employer contribution, noncash or adjustment) and issuer/rule reference. No unidentified rates, cross-currency aggregation or assumed on-time knowledge. Employee pay and employer cost are separately reportable. Approval binds exact run edition, source coverage, policy and authorized reviewer scope.
- PayObligation records the exact approved recognized amount with independent Accounting decision and Ledger effect status. SettlementObservation is supplied by Banking/Payments under scoped external evidence. ApplicationReceipt separately identifies external amount applied to that obligation. Payslip issuance/disclosure is a separate, role-scoped document action. Payroll does not hold, send or advance money. A signed approval, delivered payslip, recorded funding or journal doesn't prove a worker has been paid.

### Commit and recovery

1. Prepare and compare expected scope, terms and policy revisions, appropriate period and approval; seal complete covered sources. Capture date and timezone generations, reject conflicting duplicates and serialize exact Common amounts with units. Before accepting an irreversible local effect, recheck current authorization and writer fence. Process independently in Safe Rust with bounded partitions; deterministic merges must preserve worker/row cardinality and signed totals. If expensive source reads are needed perform them outside mutation locks.
2. Commit one immutable run result/proposed Accounting intent and receipt or no effect. An applied action is distinct from a staged action. Scope and operation digest form the stable key. An identical retry resolves to the existing authorized receipt, different bytes conflict, and lost replies remain unknown until authoritative lookup. Never repost because an acknowledgment or UI record was absent. Verify accounting-period and Security decision at the financial write barrier, not hours earlier when approved time was accepted.
3. Correct by new separately approved revision with evidence and named applicable period. If 24 hours at USD 10 were finalized and 26 hours become qualified later, keep USD 240 and the original payslip; record new exact USD 20 gross delta before the independent deductions and Accounting decisions. Never rewrite closed time/cut. Effective assignment changes don't move prior payroll allocations. A disputed contribution, reimbursement or leave rule or missing rate holds the relevant qualified result, with no fabricated rule or confirmed external effect.
4. For a USD 300 obligation and USD 120 externally verified payment, outstanding is USD 300 until authorized application; afterward it is USD 180. Before release of protected files/views, revalidate intended recipient and current scope and suppress all confidential metadata on rejection. A feed read or UI success cannot certify exact accounting, transfer or payout.
5. Migrate through exact worker/contract mappings and immutable payslip/run/receipt evidence rather than equal row counts. A foreign contract or missing scope fails the affected cutover and keeps old authority. Version historical policy and change generation only after readback. Don't expose new scope from read-only restored records.

The WFX cases are proposed and **NotRun**. Require independent observation of calculation coverage, durable result/no-effect, linked Ledger receipt and external payment application on the named build and backend before promotion.

## Built so far, 2026-12-26

This section says what runs. Everything above it is design.

| Master section | State |
| --- | --- |
| 29 Payroll runs | Built, with limits: [page](src/payroll_runs/mod.rs.md) |
| 56 to 58 Gross pay, net pay and employer cost | Built inside a run, from stated items |
| 61 Rounding | Each payslip line is rounded once, to the money's smallest coin; totals add the rounded lines |
| 88 Accounting integration | Built for an approved run: [page](../../application/src/financial/payroll/mod.rs.md) |
| 25 to 28 Groups, calendar, periods and cycles | Specified, not built |
| 43 Benefits and leave | The older `benefits.rs` runs. Its move to Human Resources has not started |
| The app's payroll screen | Built on these runs: [page](../../../../apps/flutter/lib/features/payroll/presentation/payroll_page.dart.md) |
| Everything else | Design |

**Layout.** A run is six files, not the 29 the master lists, because one record and one set of moves do the work. The folder page maps each other name to
the file that does its job. Its three unbuilt steps keep their files.

**Rates.** No tax or contribution rate is written in this crate, and none may be (PAY-030, [ADR-014](../../../../docs/decisions/ADR-014-nothing-business-specific.md)). An item nobody stated is not
taken off.

**Next.** In this order: groups with standing items, then tax bands from Taxation, then corrections.
