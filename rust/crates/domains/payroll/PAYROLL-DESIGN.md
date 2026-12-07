Worked for 1m 31s

### VIMBAI PAYROLL

### Comprehensive domain architecture and engineering design specification

| Specification           | Definition                                                                                                 |
| ----------------------- | ---------------------------------------------------------------------------------------------------------- |
| Target directory        | rust/crates/domains/payroll/                                                                               |
| Existing package        | vimbai_service_payroll                                                                                     |
| Target readiness        | D4 — implementation readiness                                                                              |
| Implementation language | Safe Rust                                                                                                  |
| Architecture            | Offline-first, distributed, federated, modular and resilient                                               |
| Financial authority     | Ledger Core                                                                                                |
| Domain responsibility   | Payroll, remuneration, employee benefits, leave, compensation and employment-related financial obligations |
| Monetary representation | Authoritative vimbai_common::Money                                                                         |
| Money custody           | Prohibited                                                                                                 |
| Implementation strategy | Expand the existing crate                                                                                  |
| Intended scale          | Individual employers through multinational organisations and governments                                   |

### PART I — ACTUAL REPOSITORY VERIFICATION

### 1\. Existing repository structure

I inspected the actual Vimbai repository using the Repository Manager, including the complete source of the existing Payroll crate.

Verified commit:

`e91faae45fd306a5a144123cf024498ad7f4418f`

[View the verified Payroll crate](https://github.com/Benwellonedge28/Vimbai/tree/e91faae45fd306a5a144123cf024498ad7f4418f/rust/crates/domains/payroll?utm_source=chatgpt.com)

```text
rust/crates/domains/payroll/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── benefits.rs
```

Existing Rust source

### 16,618 bytes

benefits.rs

16,278 bytes

lib.rs

340 bytes

The existing Payroll crate is primarily a benefits administration and leave accrual service. It does not currently contain a complete payroll processing engine within this directory.

### 2\. Existing package manifest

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

The package name and workspace inheritance conventions shall be preserved.

Both existing Rust files enforce:

```rust
#![forbid(unsafe_code)]
```

### 3\. Existing functionality

The complete `benefits.rs` implementation exposes six public service functions.

| Existing function           | Responsibility                  |
| --------------------------- | ------------------------------- |
| offer_benefit_plan()        | Create an employee benefit plan |
| benefit_plans_offered()     | Retrieve benefit plans          |
| enroll_employee()           | Enrol an employee in a plan     |
| list_employee_enrollments() | Retrieve employee enrolments    |
| accrue_leave()              | Record leave accrual and usage  |
| list_employee_leave()       | Retrieve employee leave history |

### 4\. Existing persistent record types

```rust
pub const PLAN: RecordKind =
    RecordKind::new("BenefitPlan", "OWNS_BENEFIT_PLAN");

pub const ENROLLMENT: RecordKind =
    RecordKind::new("BenefitEnrollment", "OWNS_ENROLLMENT");

pub const ACCRUAL: RecordKind =
    RecordKind::new("LeaveAccrual", "OWNS_LEAVE_ACCRUAL");
```

These existing record identities and relationships must be considered during migration.

### 5\. Existing classifications

| Classification           | Supported values                                |
| ------------------------ | ----------------------------------------------- |
| Benefit plans            | Pension, medical, dental, life insurance, leave |
| Leave types              | Annual, sick, maternity, compassionate          |
| Initial plan status      | Active                                          |
| Initial enrolment status | Active                                          |

The expanded architecture shall support additional classifications through validated, versioned definitions.

### 6\. Existing strengths

The current implementation already provides useful foundations:

* Safe Rust enforcement.

* Book-scoped persistence.

* Exact decimal arithmetic for leave calculations.

* Cross-Book benefit-plan access protection.

* Duplicate enrolment detection.

* Running leave balances.

* Historical leave records.

* Six existing unit tests covering documented behaviour.

These foundations shall be strengthened rather than discarded.

### 7\. Identified implementation weaknesses

| Existing behaviour                                            | Required improvement                                 |
| ------------------------------------------------------------- | ---------------------------------------------------- |
| Fixed five benefit-plan types                                 | Extensible benefit registry                          |
| Fixed four leave types                                        | Jurisdiction-aware leave definitions                 |
| Fixed 1,000-record retrieval limits                           | Indexed retrieval and pagination                     |
| Leave quantities represented using Money                      | Dedicated exact time and leave quantity types        |
| Leave balance stored to two decimal places                    | Explicit precision and rounding policies             |
| Invalid numeric responses become zero                         | Typed errors and migration quarantine                |
| Contribution percentages lack explicit range validation       | Validated contribution rules                         |
| Eligibility months recorded but not enforced during enrolment | Authoritative eligibility evaluation                 |
| Enrolment checks employee ID is nonempty                      | Authoritative employment reference validation        |
| Enrolment duplicate check precedes separate creation          | Atomic uniqueness enforcement                        |
| Leave balance derived from latest timestamp                   | Deterministic effective-date and revision processing |
| Caller-supplied timestamps                                    | Trusted recording time and validated effective dates |
| Negative leave usage not explicitly rejected                  | Validated movement semantics                         |
| Positive accrual required for every movement                  | Independent accrual, usage and adjustment operations |
| Concurrent leave movements can derive the same prior balance  | Transactional concurrency protection                 |
| Beneficiary stored as unrestricted text                       | Typed, privacy-preserving beneficiary references     |
| No complete payroll-run lifecycle in this crate               | Implement comprehensive payroll processing           |
| No accounting integration in the existing manifest            | Introduce approved orchestration contracts           |

Some existing tests deliberately preserve historical behaviour, including rejection of unknown leave types and zero accruals. Those behaviours must be migrated through versioned contracts rather than silently changed.

### 8\. Expansion strategy

The existing `benefits.rs` shall be expanded into dedicated benefits and leave subsystems while preserving its public compatibility interface.

Payroll must become considerably more than benefits administration. It must manage the entire financial lifecycle of compensating employees and other eligible workers, from employment compensation agreements through earnings, deductions, statutory obligations, accounting recognition and confirmed payment.

It must not become a second Ledger Core, taxation engine, payment processor or general-purpose human resources management system.

### 9\. Critical discovery: existing payroll calculations elsewhere

The repository already contains a separate calculation crate:

```text
rust/crates/calculations/equity_payroll/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── eps.rs
    ├── partnership.rs
    ├── partnership_changes.rs
    ├── partnership_closure.rs
    ├── payroll.rs
    ├── payroll_accounting.rs
    ├── pension.rs
    ├── share_capital.rs
    └── share_registry.rs
```

Package name:

```text
vimbai_equity_payroll
```

I inspected its manifest, public exports and the payroll-related source declarations at the same verified commit.

| Existing calculation function | Responsibility                           |
| ----------------------------- | ---------------------------------------- |
| payroll_run()                 | Payroll computations                     |
| payroll_taxes()               | Payroll tax computations                 |
| process_payroll()             | Payroll accounting calculations          |
| process_payroll_from_json()   | JSON-based payroll calculation interface |
| calculate_pension()           | Defined-benefit pension calculations     |

The existing `payroll.rs` uses floating-point representations, while `payroll_accounting.rs` uses `Money` for monetary amounts but floating-point rates. The pension calculation also requires a precision review.

These calculations must be strengthened at their authoritative location, not copied into `domains/payroll/`.

The Payroll domain owns the payroll lifecycle, employment compensation records, benefits, leave, payroll obligations and operational decisions. The calculation crate owns reusable mathematical computations.

### PART II — FUNDAMENTAL PURPOSE

### 10\. Universal payroll infrastructure

Vimbai Payroll shall support the complete financial relationship between employers, employees, eligible workers, beneficiaries and statutory institutions.

It shall support:

* Salaries and wages.

* Hourly and daily remuneration.

* Piecework and production-based compensation.

* Commissions and bonuses.

* Allowances and benefits.

* Overtime and shift premiums.

* Employee deductions.

* Employer contributions.

* Statutory payroll obligations.

* Pension contributions.

* Leave entitlements.

* Employee advances and loan deductions.

* Termination compensation.

* International payroll.

* Multi-currency payroll.

* Retroactive adjustments.

* Payroll accounting and reconciliation.

Payroll shall support both formal and informal employment arrangements, subject to applicable laws and organisational policies.

### 11\. Supported organisations

Households

Domestic workers and caregivers

Sole traders

Small employers

Companies

Commercial workforces

Communities

Eligible community workers

NPOs

Employees and programme workers

Governments

Public servants

Industries

Shift and production workers

International organisations

Multinational workforces

The same payroll architecture shall support an employer with one employee and an organisation with millions of employment and payroll records.

### PART III — NON-DUPLICATION ARCHITECTURE

### 12\. Authoritative responsibilities

| Component                   | Authoritative responsibility                           |
| --------------------------- | ------------------------------------------------------ |
| Payroll                     | Compensation lifecycle and payroll obligations         |
| calculations/equity_payroll | Payroll and pension mathematics                        |
| ledger-core                 | Authoritative financial transaction integrity          |
| ledger-services             | Ledger operations and account-purpose resolution       |
| Accounting                  | Recognition, measurement and financial classification  |
| Taxation                    | Tax rules, calculations and statutory tax requirements |
| Payments                    | Payment evidence and reconciliation                    |
| Payables                    | Recognised obligations and their settlement            |
| Treasury                    | Liquidity and funding                                  |
| Insurance                   | Insurance policies and claims                          |
| Equity                      | Share-based instruments and ownership                  |
| Budgeting                   | Workforce budgets                                      |
| Costing                     | Cost allocation and production costing                 |
| Finance                     | Financial planning                                     |
| Identity                    | Employee and beneficiary identities                    |
| Documents                   | Document rendering and storage                         |
| Multimodal and OCR+         | Document and evidence extraction                       |
| Security                    | Security decisions                                     |
| RBAC and ABAC               | Access authorisation                                   |
| Compliance                  | Regulatory requirements                                |
| Risk                        | Risk assessment                                        |
| Audit                       | Independent assurance                                  |
| Runtime                     | Execution and resource management                      |
| Database adapters           | Persistence and transaction isolation                  |
| Synchronisation             | Distributed replication                                |
| Common                      | Shared types and exact monetary arithmetic             |
| Application                 | Cross-domain orchestration                             |

Where a neighbouring component's exact path or implementation has not been verified, its ownership in this table represents a proposed architectural boundary.

### 13\. Payroll architecture

Employment agreements

Time and attendance

Benefits and leave

### Vimbai Payroll

Compensation agreements and eligibility

Earnings and deductions

Payroll calculation orchestration

Payroll runs and approvals

Benefits and statutory obligations

Payroll reconciliation

Payroll calculations

Taxation

Accounting

Payments

Payables

Costing

Ledger Core

Authoritative financial recording

Storage · Runtime · Security · Synchronisation

### 14\. Prohibited responsibilities

Payroll shall not independently implement:

* General ledger or double-entry transaction engines.

* A second payroll calculation library.

* Tax legislation engines.

* Banking or money transfer networks.

* Custodial employee wallets.

* Pension fund investment management.

* Insurance underwriting.

* General employee authentication.

* Recruitment and applicant tracking.

* General employee performance management.

* Cryptographic algorithms.

* Distributed consensus.

* General-purpose document rendering.

* Independent financial account balances.

### PART IV — ROOT DIRECTORY

### 15\. Proposed root structure

```text
rust/crates/domains/payroll/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PAYROLL-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── standards/
├── profiles/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

All additional directories and files below represent the proposed expansion of the verified existing crate.

### PART V — FOUNDATION

### 16\. Foundational types and contracts

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── payroll_context.rs
│   ├── organisation_context.rs
│   ├── book_context.rs
│   ├── jurisdiction_context.rs
│   ├── effective_date.rs
│   ├── recording_time.rs
│   ├── version.rs
│   ├── provenance.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── employment.rs
│   ├── compensation.rs
│   ├── payroll_period.rs
│   ├── payroll_run.rs
│   ├── employee_pay.rs
│   ├── earning.rs
│   ├── deduction.rs
│   ├── contribution.rs
│   ├── benefit.rs
│   ├── entitlement.rs
│   ├── obligation.rs
│   ├── payroll_result.rs
│   └── payroll_status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── calculation_provider.rs
    ├── taxation_provider.rs
    ├── accounting_provider.rs
    ├── identity_provider.rs
    ├── employment_provider.rs
    ├── policy_provider.rs
    ├── payment_provider.rs
    ├── calendar_provider.rs
    └── operation_outcome.rs
```

Shared domain types shall be defined once. Other subsystems shall consume them rather than creating incompatible representations.

### PART VI — EMPLOYMENT COMPENSATION REGISTRY

### 17\. Employment relationships

```text
src/employment/
├── mod.rs
├── employment_reference.rs
├── employee_reference.rs
├── employer_reference.rs
├── employment_registry.rs
├── employment_classification.rs
├── employment_status.rs
├── employment_history.rs
│
├── relationships/
│   ├── mod.rs
│   ├── permanent_employment.rs
│   ├── temporary_employment.rs
│   ├── fixed_term_employment.rs
│   ├── casual_employment.rs
│   ├── seasonal_employment.rs
│   ├── part_time_employment.rs
│   ├── apprenticeship.rs
│   ├── internship.rs
│   ├── domestic_employment.rs
│   └── custom_relationship.rs
│
├── assignments/
│   ├── mod.rs
│   ├── position_reference.rs
│   ├── department_reference.rs
│   ├── branch_reference.rs
│   ├── cost_centre_reference.rs
│   ├── project_reference.rs
│   ├── multiple_assignments.rs
│   └── assignment_history.rs
│
└── lifecycle/
    ├── mod.rs
    ├── employment_activation.rs
    ├── employment_amendment.rs
    ├── employment_suspension.rs
    ├── employment_transfer.rs
    ├── employment_termination.rs
    └── employment_reactivation.rs
```

Payroll owns employment information necessary for compensation. If a separate workforce or HR component becomes authoritative, Payroll shall consume its employment records rather than duplicate them.

Independent contractors must not automatically be treated as employees. Their classification determines whether Payroll or Payables owns the applicable obligation.

### PART VII — EMPLOYEE PAYROLL PROFILES

### 18\. Payroll-specific employee information

```text
src/profiles/
├── mod.rs
├── employee_payroll_profile.rs
├── employer_payroll_profile.rs
├── payroll_profile_registry.rs
├── payroll_profile_version.rs
│
├── employee/
│   ├── mod.rs
│   ├── employee_number.rs
│   ├── identity_binding.rs
│   ├── tax_registration_binding.rs
│   ├── statutory_registration_binding.rs
│   ├── payment_preference.rs
│   ├── payment_destination_binding.rs
│   ├── payroll_currency.rs
│   ├── tax_residency_binding.rs
│   ├── benefit_eligibility.rs
│   └── profile_history.rs
│
└── employer/
    ├── mod.rs
    ├── employer_registration_binding.rs
    ├── payroll_registration.rs
    ├── statutory_scheme_binding.rs
    ├── default_pay_schedule.rs
    ├── payroll_authority.rs
    └── employer_profile_history.rs
```

Identity documents, bank credentials and sensitive personal information shall remain with their authoritative components.

Payroll should retain references and only the minimum information necessary to perform its responsibilities.

### PART VIII — COMPENSATION AGREEMENTS

### 19\. Remuneration structures

```text
src/compensation/
├── mod.rs
├── compensation_agreement.rs
├── compensation_registry.rs
├── compensation_version.rs
├── compensation_currency.rs
├── compensation_effective_date.rs
│
├── structures/
│   ├── mod.rs
│   ├── fixed_salary.rs
│   ├── hourly_wage.rs
│   ├── daily_wage.rs
│   ├── weekly_wage.rs
│   ├── piece_rate.rs
│   ├── commission_based.rs
│   ├── performance_based.rs
│   ├── mixed_compensation.rs
│   └── custom_structure.rs
│
├── grades/
│   ├── mod.rs
│   ├── salary_grade.rs
│   ├── salary_band.rs
│   ├── salary_step.rs
│   ├── pay_scale.rs
│   ├── grade_assignment.rs
│   └── grade_progression.rs
│
├── agreements/
│   ├── mod.rs
│   ├── individual_agreement.rs
│   ├── collective_agreement_binding.rs
│   ├── minimum_wage_binding.rs
│   ├── contractual_entitlement.rs
│   └── agreement_validation.rs
│
└── changes/
    ├── mod.rs
    ├── salary_revision.rs
    ├── wage_revision.rs
    ├── promotion_binding.rs
    ├── compensation_reduction.rs
    ├── cost_of_living_adjustment.rs
    ├── retroactive_revision.rs
    └── compensation_history.rs
```

Compensation changes must be effective-dated and historically reproducible.

A salary increase must not overwrite the salary used to calculate a previously committed payroll.

### PART IX — PAYROLL CALENDARS

### 20\. Payroll periods and schedules

```text
src/calendar/
├── mod.rs
├── payroll_calendar.rs
├── payroll_schedule.rs
├── payroll_period.rs
├── pay_date.rs
├── cutoff_date.rs
├── tax_period_binding.rs
├── financial_period_binding.rs
│
├── frequencies/
│   ├── mod.rs
│   ├── daily.rs
│   ├── weekly.rs
│   ├── fortnightly.rs
│   ├── semimonthly.rs
│   ├── monthly.rs
│   ├── irregular.rs
│   └── custom_frequency.rs
│
└── adjustments/
    ├── mod.rs
    ├── holiday_binding.rs
    ├── non_working_day_binding.rs
    ├── pay_date_adjustment.rs
    ├── partial_period.rs
    ├── employment_start_period.rs
    └── employment_end_period.rs
```

The general calendar engine shall remain outside Payroll.

Payroll defines compensation periods and pay schedules using shared calendar services.

### PART X — TIME AND ATTENDANCE

### 21\. Payroll-relevant time records

```text
src/time/
├── mod.rs
├── time_quantity.rs
├── time_unit.rs
├── payable_time.rs
├── time_record_reference.rs
│
├── attendance/
│   ├── mod.rs
│   ├── attendance_binding.rs
│   ├── clock_record_binding.rs
│   ├── attendance_summary.rs
│   ├── absence_record.rs
│   ├── unpaid_absence.rs
│   └── attendance_validation.rs
│
├── timesheets/
│   ├── mod.rs
│   ├── timesheet_reference.rs
│   ├── timesheet_submission.rs
│   ├── timesheet_approval.rs
│   ├── timesheet_correction.rs
│   └── timesheet_reconciliation.rs
│
├── shifts/
│   ├── mod.rs
│   ├── shift_reference.rs
│   ├── ordinary_shift.rs
│   ├── night_shift.rs
│   ├── weekend_shift.rs
│   ├── holiday_shift.rs
│   └── shift_premium_binding.rs
│
└── overtime/
    ├── mod.rs
    ├── overtime_eligibility.rs
    ├── overtime_record.rs
    ├── overtime_approval.rs
    ├── overtime_rate_binding.rs
    ├── compensatory_time.rs
    └── overtime_reconciliation.rs
```

Hours, minutes, days and production quantities must use exact quantity types rather than monetary types.

Attendance monitoring hardware, biometrics and employee surveillance shall not be implemented here.

### PART XI — EARNINGS

### 22\. Earnings subsystem

```text
src/earnings/
├── mod.rs
├── earning_definition.rs
├── earning_registry.rs
├── earning_classification.rs
├── earning_component.rs
├── earning_eligibility.rs
├── earning_period.rs
│
├── regular/
│   ├── mod.rs
│   ├── basic_salary.rs
│   ├── ordinary_wages.rs
│   ├── hourly_earnings.rs
│   ├── daily_earnings.rs
│   └── piecework_earnings.rs
│
├── variable/
│   ├── mod.rs
│   ├── overtime_earnings.rs
│   ├── commission.rs
│   ├── performance_bonus.rs
│   ├── production_bonus.rs
│   ├── annual_bonus.rs
│   ├── signing_bonus.rs
│   ├── retention_bonus.rs
│   └── discretionary_bonus.rs
│
├── allowances/
│   ├── mod.rs
│   ├── housing_allowance.rs
│   ├── transport_allowance.rs
│   ├── meal_allowance.rs
│   ├── travel_allowance.rs
│   ├── hardship_allowance.rs
│   ├── relocation_allowance.rs
│   ├── responsibility_allowance.rs
│   ├── communication_allowance.rs
│   ├── subsistence_allowance.rs
│   └── custom_allowance.rs
│
├── premiums/
│   ├── mod.rs
│   ├── night_shift_premium.rs
│   ├── weekend_premium.rs
│   ├── holiday_premium.rs
│   ├── hazard_premium.rs
│   └── on_call_premium.rs
│
└── adjustments/
    ├── mod.rs
    ├── salary_arrears.rs
    ├── back_pay.rs
    ├── retroactive_earnings.rs
    ├── underpayment_correction.rs
    └── earning_reversal.rs
```

New earning types shall be supported through versioned definitions and calculation bindings.

Taxability must be determined by applicable Taxation policies, not inferred from the earning's name.

### PART XII — DEDUCTIONS

### 23\. Employee deduction management

```text
src/deductions/
├── mod.rs
├── deduction_definition.rs
├── deduction_registry.rs
├── deduction_classification.rs
├── deduction_authority.rs
├── deduction_priority.rs
├── deduction_limit.rs
├── deduction_eligibility.rs
│
├── statutory/
│   ├── mod.rs
│   ├── income_tax_binding.rs
│   ├── social_security_binding.rs
│   ├── mandatory_pension_binding.rs
│   ├── statutory_levy_binding.rs
│   └── statutory_deduction.rs
│
├── voluntary/
│   ├── mod.rs
│   ├── pension_contribution.rs
│   ├── medical_contribution.rs
│   ├── insurance_contribution.rs
│   ├── union_subscription.rs
│   ├── savings_contribution.rs
│   ├── charitable_contribution.rs
│   └── voluntary_deduction.rs
│
├── recovery/
│   ├── mod.rs
│   ├── salary_advance_binding.rs
│   ├── employee_loan_binding.rs
│   ├── overpayment_recovery.rs
│   ├── authorised_debt_recovery.rs
│   └── recovery_schedule.rs
│
├── legal/
│   ├── mod.rs
│   ├── garnishment_order.rs
│   ├── court_order_binding.rs
│   ├── maintenance_order_binding.rs
│   ├── protected_earnings.rs
│   └── legal_priority_binding.rs
│
└── processing/
    ├── mod.rs
    ├── deduction_instruction.rs
    ├── deduction_validation.rs
    ├── deduction_application.rs
    ├── insufficient_earnings.rs
    ├── deduction_arrears.rs
    ├── deduction_suspension.rs
    └── deduction_reconciliation.rs
```

Deductions must have valid authority and must respect applicable protected earnings, statutory priorities and legal restrictions.

Payroll shall not automatically permit deductions merely because an employer entered them.

### PART XIII — EMPLOYER CONTRIBUTIONS

### 24\. Employer-funded obligations

```text
src/contributions/
├── mod.rs
├── contribution_definition.rs
├── contribution_registry.rs
├── contribution_basis.rs
├── contribution_eligibility.rs
├── contribution_component.rs
│
├── employer/
│   ├── mod.rs
│   ├── employer_pension.rs
│   ├── employer_social_security.rs
│   ├── employer_medical.rs
│   ├── employer_insurance.rs
│   ├── employer_levy.rs
│   └── employer_matching.rs
│
├── employee/
│   ├── mod.rs
│   ├── employee_pension.rs
│   ├── employee_social_security.rs
│   ├── employee_medical.rs
│   └── employee_insurance.rs
│
└── reconciliation/
    ├── mod.rs
    ├── contribution_obligation.rs
    ├── contribution_payment_binding.rs
    ├── contribution_arrears.rs
    ├── contribution_difference.rs
    └── contribution_reconciliation.rs
```

Employer contributions must remain distinguishable from deductions from employee earnings.

Employer contributions may increase employment costs without reducing employee net pay.

### PART XIV — BENEFITS ADMINISTRATION

### 25\. Expansion of the existing `benefits.rs`

```text
src/benefits/
├── mod.rs
├── benefit_registry.rs
├── benefit_definition.rs
├── benefit_classification.rs
├── benefit_context.rs
│
├── plans/
│   ├── mod.rs
│   ├── benefit_plan.rs
│   ├── plan_registration.rs
│   ├── plan_version.rs
│   ├── plan_activation.rs
│   ├── plan_amendment.rs
│   ├── plan_suspension.rs
│   ├── plan_termination.rs
│   └── plan_history.rs
│
├── eligibility/
│   ├── mod.rs
│   ├── eligibility_policy.rs
│   ├── service_period_requirement.rs
│   ├── employment_requirement.rs
│   ├── grade_requirement.rs
│   ├── waiting_period.rs
│   ├── dependent_eligibility.rs
│   └── eligibility_evaluation.rs
│
├── enrolment/
│   ├── mod.rs
│   ├── enrolment_registry.rs
│   ├── enrolment_request.rs
│   ├── employee_enrolment.rs
│   ├── dependent_enrolment.rs
│   ├── beneficiary_reference.rs
│   ├── duplicate_enrolment_guard.rs
│   ├── enrolment_amendment.rs
│   ├── enrolment_suspension.rs
│   ├── enrolment_termination.rs
│   └── enrolment_history.rs
│
├── healthcare/
│   ├── mod.rs
│   ├── medical_plan_binding.rs
│   ├── dental_plan_binding.rs
│   ├── optical_plan_binding.rs
│   ├── dependent_coverage.rs
│   └── healthcare_contribution.rs
│
├── insurance/
│   ├── mod.rs
│   ├── life_insurance_binding.rs
│   ├── disability_insurance_binding.rs
│   ├── accident_insurance_binding.rs
│   └── insurance_contribution.rs
│
├── non_cash/
│   ├── mod.rs
│   ├── company_vehicle.rs
│   ├── employer_housing.rs
│   ├── employer_meals.rs
│   ├── education_benefit.rs
│   ├── childcare_benefit.rs
│   ├── communication_benefit.rs
│   ├── wellness_benefit.rs
│   └── custom_benefit.rs
│
└── valuation/
    ├── mod.rs
    ├── benefit_value_binding.rs
    ├── taxable_benefit_binding.rs
    ├── non_taxable_benefit_binding.rs
    ├── benefit_cost_binding.rs
    └── benefit_reconciliation.rs
```

### 26\. Benefit lifecycle

Benefit plan established

Versioned contribution and eligibility rules

Employee eligibility evaluated

Employment and policy evidence checked

Employee enrolled

Authorised enrolment and beneficiary references

Contribution assessed

Employee and employer amounts calculated

Obligation recognised

Accounting and Payables integration

Contribution settlement confirmed

External payment evidence reconciled

The existing benefit-plan and enrolment records shall be preserved through migration.

### PART XV — LEAVE ADMINISTRATION

### 27\. Comprehensive leave management

```text
src/leave/
├── mod.rs
├── leave_registry.rs
├── leave_definition.rs
├── leave_classification.rs
├── leave_quantity.rs
├── leave_unit.rs
├── leave_context.rs
│
├── types/
│   ├── mod.rs
│   ├── annual_leave.rs
│   ├── sick_leave.rs
│   ├── maternity_leave.rs
│   ├── paternity_leave.rs
│   ├── parental_leave.rs
│   ├── adoption_leave.rs
│   ├── compassionate_leave.rs
│   ├── bereavement_leave.rs
│   ├── study_leave.rs
│   ├── examination_leave.rs
│   ├── sabbatical_leave.rs
│   ├── unpaid_leave.rs
│   ├── compensatory_leave.rs
│   └── custom_leave.rs
│
├── entitlements/
│   ├── mod.rs
│   ├── leave_entitlement.rs
│   ├── statutory_entitlement_binding.rs
│   ├── contractual_entitlement.rs
│   ├── service_based_entitlement.rs
│   ├── prorated_entitlement.rs
│   └── entitlement_history.rs
│
├── accrual/
│   ├── mod.rs
│   ├── accrual_policy.rs
│   ├── accrual_schedule.rs
│   ├── accrual_movement.rs
│   ├── periodic_accrual.rs
│   ├── service_based_accrual.rs
│   ├── hourly_accrual.rs
│   ├── accrual_correction.rs
│   └── accrual_reconciliation.rs
│
├── usage/
│   ├── mod.rs
│   ├── leave_request.rs
│   ├── leave_approval.rs
│   ├── leave_reservation.rs
│   ├── leave_consumption.rs
│   ├── partial_day_leave.rs
│   ├── leave_cancellation.rs
│   └── leave_usage_history.rs
│
├── balances/
│   ├── mod.rs
│   ├── opening_balance.rs
│   ├── accrued_balance.rs
│   ├── available_balance.rs
│   ├── reserved_balance.rs
│   ├── consumed_balance.rs
│   ├── carried_forward_balance.rs
│   ├── expired_balance.rs
│   └── historical_balance.rs
│
├── carry_forward/
│   ├── mod.rs
│   ├── carry_forward_policy.rs
│   ├── carry_forward_limit.rs
│   ├── expiry_policy.rs
│   ├── carry_forward_movement.rs
│   └── expiry_movement.rs
│
└── encashment/
    ├── mod.rs
    ├── encashment_eligibility.rs
    ├── encashment_request.rs
    ├── encashment_calculation_binding.rs
    ├── termination_encashment.rs
    ├── accounting_binding.rs
    └── encashment_reconciliation.rs
```

### 28\. Leave balance illustration

### Employee leave balance

Opening days

Days accrued

Days taken

Days expired

Remaining leave

### 9.5 days

Illustrative arithmetic. Production leave balances shall use exact quantities and validated movement records.

### 29\. Leave invariants

The expanded leave subsystem must guarantee that:

* Leave can be consumed without requiring a simultaneous positive accrual.

* Concurrent leave requests cannot consume the same entitlement twice.

* Historical balances can be reconstructed.

* Backdated movements trigger deterministic recalculation.

* Negative balances require explicit applicable policy.

* Accruals, consumption, expiration and adjustments remain separate.

* Leave quantities and financial leave liabilities remain distinct.

Accounting owns the monetary recognition of compensated absences and associated liabilities.

### PART XVI — PENSIONS AND RETIREMENT BENEFITS

### 30\. Pension administration

```text
src/pensions/
├── mod.rs
├── pension_scheme_reference.rs
├── pension_membership.rs
├── pension_eligibility.rs
├── pension_contribution_binding.rs
│
├── defined_contribution/
│   ├── mod.rs
│   ├── scheme_membership.rs
│   ├── employee_contribution.rs
│   ├── employer_contribution.rs
│   ├── contribution_obligation.rs
│   └── contribution_reconciliation.rs
│
├── defined_benefit/
│   ├── mod.rs
│   ├── benefit_scheme_binding.rs
│   ├── pensionable_service.rs
│   ├── pensionable_earnings.rs
│   ├── actuarial_valuation_binding.rs
│   ├── obligation_measurement_binding.rs
│   ├── service_cost_binding.rs
│   └── accounting_binding.rs
│
├── retirement/
│   ├── mod.rs
│   ├── retirement_eligibility.rs
│   ├── retirement_event.rs
│   ├── retirement_benefit_binding.rs
│   ├── pension_payment_binding.rs
│   └── retirement_reconciliation.rs
│
└── portability/
    ├── mod.rs
    ├── scheme_transfer_binding.rs
    ├── preserved_benefit_binding.rs
    └── membership_history.rs
```

### 31\. Actuarial boundaries

Payroll supplies pensionable earnings, employment service periods, contribution histories and relevant benefit data.

Actuarial mathematics, mortality assumptions, discounting, longevity modelling and pension obligation measurement shall remain with the authoritative calculation and actuarial components.

The verified existing `calculations/equity_payroll/src/pension.rs` must be reconciled before introducing additional pension calculation functionality.

### PART XVII — EMPLOYEE INCENTIVES

### 32\. Incentive compensation

```text
src/incentives/
├── mod.rs
├── incentive_definition.rs
├── incentive_eligibility.rs
├── incentive_award.rs
│
├── short_term/
│   ├── mod.rs
│   ├── annual_bonus.rs
│   ├── performance_award.rs
│   ├── profit_sharing_binding.rs
│   └── incentive_payment_binding.rs
│
├── long_term/
│   ├── mod.rs
│   ├── deferred_compensation.rs
│   ├── retention_award.rs
│   ├── vesting_schedule_binding.rs
│   └── deferred_obligation_binding.rs
│
└── share_based/
    ├── mod.rs
    ├── share_award_binding.rs
    ├── employee_option_binding.rs
    ├── restricted_share_binding.rs
    ├── vesting_event_binding.rs
    ├── valuation_binding.rs
    ├── withholding_binding.rs
    └── accounting_binding.rs
```

Equity owns share instruments and ownership changes. Payroll owns their employee compensation relationship.

Accounting owns the recognition and measurement of share-based compensation under applicable standards.

### PART XVIII — EMPLOYEE ADVANCES AND LOANS

### 33\. Payroll-linked recovery

```text
src/advances/
├── mod.rs
├── salary_advance_reference.rs
├── advance_eligibility.rs
├── advance_request.rs
├── advance_approval_binding.rs
├── advance_payment_binding.rs
├── advance_recovery_instruction.rs
├── outstanding_advance_binding.rs
├── recovery_capacity.rs
└── advance_reconciliation.rs

src/employee_loans/
├── mod.rs
├── loan_reference.rs
├── loan_agreement_binding.rs
├── outstanding_principal_binding.rs
├── interest_binding.rs
├── repayment_schedule_binding.rs
├── payroll_recovery_instruction.rs
├── missed_recovery.rs
├── termination_recovery.rs
└── loan_reconciliation.rs
```

Payroll shall not implement an independent lending system.

It shall manage authorised deductions and reconcile them against authoritative loan and advance records.

### PART XIX — EXPENSE REIMBURSEMENTS

### 34\. Payroll reimbursement integration

```text
src/reimbursements/
├── mod.rs
├── expense_claim_binding.rs
├── reimbursement_reference.rs
├── reimbursement_approval_binding.rs
├── reimbursement_eligibility.rs
├── travel_reimbursement.rs
├── subsistence_reimbursement.rs
├── mileage_reimbursement_binding.rs
├── business_expense_reimbursement.rs
├── taxable_reimbursement_binding.rs
├── non_taxable_reimbursement_binding.rs
├── payroll_application.rs
└── reimbursement_reconciliation.rs
```

The authoritative expense claim remains outside Payroll.

Payroll must distinguish reimbursements from earnings and prevent a claim from being paid through both Payroll and Payables.

### PART XX — STATUTORY PAYROLL

### 35\. Statutory obligations

```text
src/statutory/
├── mod.rs
├── statutory_context.rs
├── statutory_scheme_reference.rs
├── statutory_registration_binding.rs
├── statutory_obligation.rs
├── statutory_period.rs
│
├── income_tax/
│   ├── mod.rs
│   ├── withholding_requirement.rs
│   ├── taxable_earnings_binding.rs
│   ├── tax_allowance_binding.rs
│   ├── tax_credit_binding.rs
│   ├── withholding_calculation_binding.rs
│   ├── withholding_obligation.rs
│   └── withholding_reconciliation.rs
│
├── social_security/
│   ├── mod.rs
│   ├── scheme_membership.rs
│   ├── contribution_basis_binding.rs
│   ├── employee_contribution_binding.rs
│   ├── employer_contribution_binding.rs
│   └── contribution_obligation.rs
│
├── levies/
│   ├── mod.rs
│   ├── employment_levy_binding.rs
│   ├── training_levy_binding.rs
│   ├── compensation_fund_binding.rs
│   └── statutory_levy_obligation.rs
│
└── remittance/
    ├── mod.rs
    ├── remittance_schedule.rs
    ├── remittance_obligation.rs
    ├── remittance_statement.rs
    ├── statutory_return_binding.rs
    ├── payment_evidence_binding.rs
    ├── remittance_arrears.rs
    └── remittance_reconciliation.rs
```

Payroll shall support systems such as PAYE, social security contributions, national pension schemes and other employment-related statutory requirements.

No country's tax brackets, contribution ceilings or statutory rates shall be permanently hardcoded into Payroll.

### PART XXI — JURISDICTIONAL PAYROLL

### 36\. Global payroll policies

```text
src/jurisdictions/
├── mod.rs
├── jurisdiction_registry.rs
├── jurisdiction_profile.rs
├── jurisdiction_resolution.rs
├── applicable_law_binding.rs
├── employment_jurisdiction.rs
├── tax_jurisdiction_binding.rs
├── social_security_jurisdiction.rs
├── minimum_wage_binding.rs
├── statutory_leave_binding.rs
├── overtime_requirement_binding.rs
├── deduction_restriction_binding.rs
├── termination_requirement_binding.rs
├── reporting_requirement_binding.rs
├── policy_effective_date.rs
├── policy_version.rs
└── jurisdiction_validation.rs
```

Vimbai shall support multiple national, regional and local jurisdictions simultaneously.

Adding a jurisdiction should involve adding and validating the applicable policy definitions and authoritative Taxation and Compliance bindings.

It must not require rewriting the payroll engine.

### PART XXII — PAYROLL CALCULATION ORCHESTRATION

### 37\. Calculation integration

```text
src/calculation/
├── mod.rs
├── calculation_context.rs
├── calculation_request.rs
├── calculation_snapshot.rs
├── calculation_result.rs
├── calculation_version.rs
│
├── inputs/
│   ├── mod.rs
│   ├── compensation_input.rs
│   ├── time_input.rs
│   ├── earnings_input.rs
│   ├── deduction_input.rs
│   ├── contribution_input.rs
│   ├── benefit_input.rs
│   └── statutory_input.rs
│
├── bindings/
│   ├── mod.rs
│   ├── gross_pay_binding.rs
│   ├── proration_binding.rs
│   ├── overtime_binding.rs
│   ├── commission_binding.rs
│   ├── deduction_binding.rs
│   ├── taxation_binding.rs
│   ├── contribution_binding.rs
│   ├── pension_binding.rs
│   └── net_pay_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── calculation_plan.rs
│   ├── calculation_dependencies.rs
│   ├── calculation_order.rs
│   ├── employee_calculation.rs
│   ├── batch_calculation.rs
│   └── calculation_failure.rs
│
└── verification/
    ├── mod.rs
    ├── input_validation.rs
    ├── output_validation.rs
    ├── monetary_validation.rs
    ├── policy_validation.rs
    ├── deterministic_replay.rs
    └── calculation_reconciliation.rs
```

The calculation subsystem shall orchestrate authoritative computations rather than reimplementing the mathematics.

### 38\. Required changes to existing calculation contracts

| Verified file                                         | Required reconciliation                                     |
| ----------------------------------------------------- | ----------------------------------------------------------- |
| calculations/equity_payroll/src/payroll.rs            | Replace authoritative floating-point monetary arithmetic    |
| calculations/equity_payroll/src/payroll_accounting.rs | Use exact rate representations and external policy inputs   |
| calculations/equity_payroll/src/pension.rs            | Verify actuarial assumptions, precision and reproducibility |
| calculations/equity_payroll/src/lib.rs                | Preserve or version existing public interfaces              |

Existing compatibility functions may remain while new exact calculation contracts are introduced.

### PART XXIII — GROSS-TO-NET PAYROLL

### 39\. Payroll result composition

```text
src/figures/
├── mod.rs
├── gross_cash_earnings.rs
├── gross_remuneration.rs
├── taxable_earnings_binding.rs
├── non_cash_benefit_value.rs
├── pre_tax_deductions.rs
├── statutory_deductions.rs
├── post_tax_deductions.rs
├── employee_contributions.rs
├── employer_contributions.rs
├── reimbursement_amount.rs
├── net_pay.rs
├── employer_cost.rs
├── payroll_obligation_total.rs
├── rounding_difference.rs
└── payroll_reconciliation.rs
```

### 40\. Interactive payroll illustration

### Gross-to-net payroll

Illustrative employee compensation

Basic salary

Overtime

Allowances

Income tax deduction

Employee pension

Other deductions

Employer contributions

Gross earnings $1,800.00

Employee deductions $350.00

Net pay

Deductions

Employee net pay

### $1,450.00

Total employer cost

### $1,920.00

Amounts are hypothetical. Tax and contribution values are manually entered, not calculated from any country's legislation.

Production calculations shall separately account for cash earnings, non-cash benefits, reimbursements, taxable amounts and employer contributions.

### PART XXIV — PAYROLL RUN MANAGEMENT

### 41\. Payroll runs

```text
src/runs/
├── mod.rs
├── payroll_run_registry.rs
├── payroll_run_identity.rs
├── payroll_run_type.rs
├── payroll_run_scope.rs
├── payroll_run_version.rs
├── payroll_run_status.rs
│
├── types/
│   ├── mod.rs
│   ├── regular_run.rs
│   ├── supplementary_run.rs
│   ├── off_cycle_run.rs
│   ├── bonus_run.rs
│   ├── correction_run.rs
│   ├── termination_run.rs
│   ├── retroactive_run.rs
│   └── custom_run.rs
│
├── preparation/
│   ├── mod.rs
│   ├── employee_selection.rs
│   ├── employment_snapshot.rs
│   ├── compensation_snapshot.rs
│   ├── attendance_snapshot.rs
│   ├── benefit_snapshot.rs
│   ├── deduction_snapshot.rs
│   ├── policy_snapshot.rs
│   └── preparation_validation.rs
│
├── processing/
│   ├── mod.rs
│   ├── run_initialisation.rs
│   ├── employee_processing.rs
│   ├── batch_processing.rs
│   ├── run_progress.rs
│   ├── partial_run.rs
│   ├── failed_employee.rs
│   ├── run_retry.rs
│   └── run_result.rs
│
├── review/
│   ├── mod.rs
│   ├── payroll_preview.rs
│   ├── variance_review.rs
│   ├── exception_review.rs
│   ├── employee_review.rs
│   ├── approval_request.rs
│   └── approval_evidence.rs
│
└── completion/
    ├── mod.rs
    ├── run_finalisation.rs
    ├── accounting_submission.rs
    ├── accounting_confirmation.rs
    ├── obligation_creation_binding.rs
    ├── payment_schedule_binding.rs
    ├── completion_validation.rs
    └── run_closure.rs
```

### 42\. Payroll lifecycle

Draft

Payroll period and employee scope established

Prepared

Authoritative inputs captured and validated

Calculated

Gross pay, deductions and contributions determined

Reviewed

Variances and exceptions investigated

Approved

Authorised approval bound to the exact run version

Accounting committed

Authoritative ledger receipts obtained

Payment pending

Recognised obligations awaiting settlement

Paid and reconciled

External payment evidence matched

Calculation, approval, accounting recognition and payment settlement must remain independent state dimensions.

A calculated payroll is not necessarily approved, and an approved payroll is not necessarily paid.

### PART XXV — CONTINUOUS PAYROLL

### 43\. Real-time employment financial visibility

```text
src/continuous/
├── mod.rs
├── continuous_payroll_context.rs
├── earned_compensation_view.rs
├── accrued_wage_view.rs
├── estimated_net_pay_view.rs
├── accrued_benefit_view.rs
├── accrued_leave_view.rs
├── employer_cost_view.rs
├── current_obligation_view.rs
├── incremental_calculation_binding.rs
├── effective_date_projection.rs
├── committed_snapshot_binding.rs
└── freshness_status.rs
```

Users shall be able to view employment costs and payroll information at any authorised point in time.

They shall not need to wait for month-end merely to see how much compensation has accrued.

However, estimated payroll, recognised accrued compensation, approved payroll and actual settlement must be clearly distinguished.

### PART XXVI — PAYROLL ADJUSTMENTS

### 44\. Corrections and retroactive processing

```text
src/adjustments/
├── mod.rs
├── adjustment_registry.rs
├── adjustment_reference.rs
├── original_payroll_binding.rs
├── adjustment_reason.rs
│
├── retroactive/
│   ├── mod.rs
│   ├── retroactive_salary.rs
│   ├── retroactive_allowance.rs
│   ├── retroactive_overtime.rs
│   ├── retroactive_tax_binding.rs
│   ├── retroactive_contribution.rs
│   └── historical_difference.rs
│
├── corrections/
│   ├── mod.rs
│   ├── underpayment.rs
│   ├── overpayment.rs
│   ├── missing_employee.rs
│   ├── incorrect_deduction.rs
│   ├── incorrect_contribution.rs
│   └── correction_validation.rs
│
└── reversals/
    ├── mod.rs
    ├── reversal_request.rs
    ├── reversal_authority_binding.rs
    ├── payroll_reversal.rs
    ├── accounting_reversal_binding.rs
    ├── replacement_payroll.rs
    └── reversal_reconciliation.rs
```

Previously committed payroll records must not be silently overwritten.

Corrections shall preserve the original run, adjustment reason, approval, financial difference and authoritative accounting references.

### PART XXVII — TERMINATION AND FINAL PAY

### 45\. Employment separation

```text
src/termination/
├── mod.rs
├── termination_reference.rs
├── termination_reason.rs
├── termination_effective_date.rs
├── termination_authority_binding.rs
│
├── final_pay/
│   ├── mod.rs
│   ├── outstanding_salary.rs
│   ├── outstanding_overtime.rs
│   ├── outstanding_bonus.rs
│   ├── unused_leave_binding.rs
│   ├── notice_pay.rs
│   ├── severance_pay_binding.rs
│   ├── gratuity_binding.rs
│   └── final_pay_result.rs
│
├── recoveries/
│   ├── mod.rs
│   ├── outstanding_advance_binding.rs
│   ├── outstanding_loan_binding.rs
│   ├── lawful_recovery_binding.rs
│   └── recovery_reconciliation.rs
│
└── completion/
    ├── mod.rs
    ├── final_pay_approval.rs
    ├── benefit_termination_binding.rs
    ├── statutory_notification_binding.rs
    ├── accounting_binding.rs
    ├── settlement_binding.rs
    └── termination_reconciliation.rs
```

Termination benefits must follow applicable employment law, contractual requirements and accounting standards.

No termination event shall automatically erase historical employment records or outstanding obligations.

### PART XXVIII — INTERNATIONAL PAYROLL

### 46\. Multi-country employment

```text
src/international/
├── mod.rs
├── international_payroll_context.rs
├── expatriate_assignment.rs
├── international_assignment_binding.rs
├── host_country_binding.rs
├── home_country_binding.rs
├── multiple_tax_jurisdictions.rs
├── split_payroll.rs
├── shadow_payroll.rs
├── tax_equalisation_binding.rs
├── tax_protection_binding.rs
├── foreign_allowance.rs
├── relocation_benefit.rs
├── international_social_security_binding.rs
├── double_taxation_binding.rs
└── international_reconciliation.rs
```

### 47\. Multi-currency payroll

```text
src/currency/
├── mod.rs
├── contract_currency.rs
├── payroll_currency.rs
├── payment_currency.rs
├── functional_currency_binding.rs
├── presentation_currency_binding.rs
├── exchange_rate_binding.rs
├── exchange_rate_evidence.rs
├── multi_currency_earnings.rs
├── multi_currency_deductions.rs
├── currency_conversion_binding.rs
├── exchange_difference_binding.rs
└── currency_reconciliation.rs
```

Original contractual amounts, calculated amounts and settlement amounts must remain independently traceable.

### PART XXIX — PAYROLL COST DISTRIBUTION

### 48\. Cost allocation

```text
src/cost_distribution/
├── mod.rs
├── payroll_cost_component.rs
├── allocation_context.rs
├── allocation_instruction.rs
├── allocation_basis_binding.rs
│
├── dimensions/
│   ├── mod.rs
│   ├── department_binding.rs
│   ├── branch_binding.rs
│   ├── cost_centre_binding.rs
│   ├── project_binding.rs
│   ├── programme_binding.rs
│   ├── grant_binding.rs
│   └── production_order_binding.rs
│
└── processing/
    ├── mod.rs
    ├── allocation_request.rs
    ├── time_based_allocation_binding.rs
    ├── percentage_allocation_binding.rs
    ├── allocation_result.rs
    ├── unallocated_cost.rs
    └── allocation_reconciliation.rs
```

Costing owns the authoritative cost-allocation algorithms and production-cost treatment.

Payroll supplies employment cost facts and consumes validated allocation results.

### Illustrative payroll cost distribution

Total employment costs: $100,000

### PART XXX — PAYROLL OBLIGATIONS

### 49\. Obligation lifecycle

```text
src/obligations/
├── mod.rs
├── obligation_reference.rs
├── obligation_classification.rs
├── obligation_context.rs
├── obligation_amount.rs
├── obligation_due_date.rs
├── employee_net_pay_obligation.rs
├── tax_withholding_obligation.rs
├── pension_obligation.rs
├── medical_contribution_obligation.rs
├── insurance_contribution_obligation.rs
├── statutory_levy_obligation.rs
├── third_party_deduction_obligation.rs
├── deferred_compensation_obligation.rs
├── payable_binding.rs
├── settlement_status_binding.rs
└── obligation_reconciliation.rs
```

Payroll owns the origin and composition of payroll obligations.

Payables and Ledger Core remain authoritative for applicable recognised payable balances and settlement effects.

### PART XXXI — PAYROLL PAYMENT INTEGRATION

### 50\. Salary settlement evidence

```text
src/payments/
├── mod.rs
├── payroll_payment_context.rs
├── employee_payment_instruction.rs
├── payment_destination_binding.rs
├── payment_schedule.rs
├── payment_batch_reference.rs
├── payment_instruction_export.rs
│
├── methods/
│   ├── mod.rs
│   ├── bank_payment_binding.rs
│   ├── cash_payment_binding.rs
│   ├── mobile_money_binding.rs
│   ├── cheque_payment_binding.rs
│   └── split_payment_binding.rs
│
└── reconciliation/
    ├── mod.rs
    ├── payment_evidence_binding.rs
    ├── partial_salary_payment.rs
    ├── unpaid_salary.rs
    ├── failed_salary_payment.rs
    ├── returned_salary_payment.rs
    ├── duplicate_payment_detection.rs
    └── payroll_payment_reconciliation.rs
```

Payroll may prepare authorised salary payment schedules or export payment instructions for external use.

Vimbai shall not independently execute the money transfers.

### PART XXXII — ACCOUNTING INTEGRATION

### 51\. Payroll accounting facts

```text
src/accounting/
├── mod.rs
├── accounting_context.rs
├── account_purpose_binding.rs
├── accounting_dimension_binding.rs
│
├── facts/
│   ├── mod.rs
│   ├── salary_expense_fact.rs
│   ├── wage_expense_fact.rs
│   ├── overtime_expense_fact.rs
│   ├── bonus_expense_fact.rs
│   ├── employer_contribution_fact.rs
│   ├── employee_deduction_fact.rs
│   ├── statutory_obligation_fact.rs
│   ├── leave_liability_fact.rs
│   ├── pension_obligation_fact.rs
│   ├── termination_benefit_fact.rs
│   ├── deferred_compensation_fact.rs
│   └── reimbursement_fact.rs
│
├── recognition/
│   ├── mod.rs
│   ├── recognition_request.rs
│   ├── accounting_policy_binding.rs
│   ├── journal_draft_binding.rs
│   ├── committed_receipt.rs
│   ├── rejected_receipt.rs
│   ├── uncertain_outcome.rs
│   └── reversal_binding.rs
│
└── verification/
    ├── mod.rs
    ├── ledger_reference_validation.rs
    ├── recognised_amount_validation.rs
    ├── payroll_control_reconciliation.rs
    └── accounting_reconciliation.rs
```

### 52\. Illustrative payroll accounting

Assume the following payroll:

| Component                     | Amount  |
| ----------------------------- | ------- |
| Gross cash earnings           | $10,000 |
| Employee income tax           | $1,200  |
| Employee pension deduction    | $500    |
| Other employee deductions     | $300    |
| Employer pension contribution | $800    |
| Net employee pay              | $8,000  |
| Total employer cost           | $10,800 |

Illustrative recognition entry:

| Account                       | Debit   | Credit  |
| ----------------------------- | ------- | ------- |
| Salary expense                | $10,000 |         |
| Employer pension expense      | $800    |         |
| Employee salaries payable     |         | $8,000  |
| Income tax payable            |         | $1,200  |
| Pension contributions payable |         | $1,300  |
| Other deductions payable      |         | $300    |
| Total                         | $10,800 | $10,800 |

When external salary payment is confirmed:

| Account                   | Debit  | Credit |
| ------------------------- | ------ | ------ |
| Employee salaries payable | $8,000 |        |
| Bank                      |        | $8,000 |

These are illustrative entries. Actual recognition and account resolution shall follow Accounting and Ledger Services policies.

Payroll must not fabricate journal identifiers or independently mutate ledger balances.

### PART XXXIII — ACCOUNTING STANDARDS

### 53\. Employee benefit standards

The architecture shall accommodate applicable standards, including:

| Standard                      | Relevant area                                                           |
| ----------------------------- | ----------------------------------------------------------------------- |
| IAS 19                        | Employee benefits                                                       |
| IFRS 2                        | Share-based payment                                                     |
| IAS 21                        | Foreign currency effects                                                |
| IAS 37                        | Applicable provisions and contingencies outside more specific standards |
| IFRS for SMEs Section 28      | Employee benefits                                                       |
| IPSAS 39                      | Public-sector employee benefits                                         |
| National accounting standards | Jurisdiction-specific treatment                                         |

Accounting owns the interpretation and application of these standards.

Payroll supplies the underlying employee benefit and compensation facts.

No claim of standards certification or statutory compliance shall be made without independent verification.

### PART XXXIV — EXACT MONETARY AND QUANTITY ARITHMETIC

### 54\. Precision requirements

| Value                 | Required representation                      |
| --------------------- | -------------------------------------------- |
| Salary                | Exact Money                                  |
| Wage                  | Exact Money                                  |
| Tax                   | Exact Money                                  |
| Contribution          | Exact Money                                  |
| Commission rate       | Exact decimal or rational rate               |
| Hours worked          | Exact time quantity                          |
| Leave days            | Exact leave quantity                         |
| Production units      | Exact quantity                               |
| Exchange rate         | Authoritative exact rate                     |
| Actuarial assumptions | Explicit numerical precision and methodology |

Payroll shall preserve Vimbai's six-decimal monetary wire-boundary policy while respecting currency-specific settlement rounding.

The existing two-decimal leave-balance storage must be migrated carefully to avoid introducing artificial historical entitlements.

Rounding must be explicit, deterministic, policy-controlled and reproducible.

Missing or invalid values must never silently become zero.

### PART XXXV — PAYSLIPS AND DOCUMENTS

### 55\. Payroll documents

```text
src/documents/
├── mod.rs
├── payslip_binding.rs
├── payroll_register_binding.rs
├── salary_statement_binding.rs
├── earnings_statement_binding.rs
├── employment_compensation_binding.rs
├── benefit_statement_binding.rs
├── leave_statement_binding.rs
├── pension_statement_binding.rs
├── tax_certificate_binding.rs
├── statutory_return_binding.rs
├── payment_schedule_binding.rs
├── deduction_statement_binding.rs
├── final_pay_statement_binding.rs
├── document_revision_binding.rs
└── document_verification_binding.rs
```

### 56\. Illustrative employee payslip

### VIMBAI

Example Employer Ltd.

PAYSLIP

November 2026

Employee

Example Employee

Employee number

EMP-001

Department

Administration

Currency

USD

Earnings

Basic salary

1,500.00

Overtime

200.00

Allowances

100.00

Gross earnings 1,800.00

Deductions

Income tax

220.00

Pension

90.00

Other deductions

40.00

Total deductions 350.00

Net salary

### $1,450.00

Employer contributions $120.00

Annual leave balance 9.5 days

Illustrative document only. Payroll supplies the authoritative data; the Documents component renders the payslip.

### PART XXXVI — MULTIMODAL AND OCR INTEGRATION

### 57\. Payroll evidence extraction

```text
src/extraction/
├── mod.rs
├── employment_contract_binding.rs
├── historical_payslip_binding.rs
├── timesheet_extraction_binding.rs
├── attendance_document_binding.rs
├── benefit_enrolment_binding.rs
├── pension_statement_binding.rs
├── tax_certificate_binding.rs
├── deduction_authority_binding.rs
├── extracted_field_mapping.rs
├── extraction_confidence_binding.rs
├── human_review_binding.rs
└── extraction_provenance.rs
```

Users shall be able to migrate historical payroll records from physical books, spreadsheets, scanned documents and other payroll systems.

Extracted data must undergo validation before becoming authoritative.

### PART XXXVII — PAYROLL RECONCILIATION

### 58\. Reconciliation subsystem

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_request.rs
├── reconciliation_snapshot.rs
├── reconciliation_result.rs
│
├── payroll/
│   ├── mod.rs
│   ├── employee_count_reconciliation.rs
│   ├── earnings_reconciliation.rs
│   ├── deduction_reconciliation.rs
│   ├── contribution_reconciliation.rs
│   ├── net_pay_reconciliation.rs
│   └── employer_cost_reconciliation.rs
│
├── obligations/
│   ├── mod.rs
│   ├── employee_payable_reconciliation.rs
│   ├── statutory_payable_reconciliation.rs
│   ├── pension_payable_reconciliation.rs
│   └── third_party_payable_reconciliation.rs
│
├── external/
│   ├── mod.rs
│   ├── bank_payment_reconciliation.rs
│   ├── mobile_payment_reconciliation.rs
│   ├── statutory_statement_reconciliation.rs
│   ├── pension_statement_reconciliation.rs
│   └── benefit_provider_reconciliation.rs
│
└── discrepancies/
    ├── mod.rs
    ├── missing_employee.rs
    ├── duplicate_employee_pay.rs
    ├── missing_earning.rs
    ├── incorrect_deduction.rs
    ├── incorrect_contribution.rs
    ├── unpaid_employee.rs
    ├── overpaid_employee.rs
    ├── ledger_difference.rs
    ├── discrepancy_resolution.rs
    └── reconciliation_evidence.rs
```

A payroll run shall not be declared reconciled merely because calculations completed successfully.

### PART XXXVIII — APPROVALS AND GOVERNANCE

### 59\. Payroll-specific approvals

```text
src/approvals/
├── mod.rs
├── approval_context.rs
├── approval_requirement_binding.rs
├── approval_request.rs
├── compensation_approval.rs
├── overtime_approval.rs
├── bonus_approval.rs
├── deduction_approval.rs
├── benefit_approval.rs
├── payroll_run_approval.rs
├── adjustment_approval.rs
├── termination_pay_approval.rs
├── approval_version_binding.rs
├── segregation_of_duties_binding.rs
├── approval_revocation.rs
└── approval_evidence.rs
```

An approval must apply to an exact payroll version.

Changing an approved salary, deduction or payroll input shall invalidate the affected approval when required by policy.

General approval workflow execution remains outside Payroll.

### PART XXXIX — SECURITY AND PRIVACY

### 60\. Security integration

```text
src/security/
├── mod.rs
├── actor_context_binding.rs
├── book_scope_binding.rs
├── organisation_scope_binding.rs
├── employee_scope_binding.rs
├── payroll_access_binding.rs
├── salary_access_binding.rs
├── benefit_access_binding.rs
├── leave_access_binding.rs
├── deduction_authority_binding.rs
├── payroll_approval_binding.rs
├── payment_instruction_authority.rs
├── segregation_of_duties.rs
├── sensitive_data_guard.rs
├── export_authorisation.rs
└── security_evidence.rs
```

### 61\. Employee privacy

```text
src/privacy/
├── mod.rs
├── payroll_data_classification.rs
├── salary_confidentiality.rs
├── employee_self_service_scope.rs
├── manager_visibility_scope.rs
├── beneficiary_privacy.rs
├── medical_information_minimisation.rs
├── payment_destination_masking.rs
├── field_disclosure_binding.rs
├── retention_policy_binding.rs
├── redaction_binding.rs
└── privacy_evidence.rs
```

Payroll information is highly sensitive.

An employee must not gain access to another employee's salary merely because both belong to the same organisation.

Medical benefit administration should not unnecessarily expose diagnoses or clinical information.

### PART XL — PAYROLL FRAUD INDICATORS

### 62\. Domain-specific evidence

```text
src/fraud_evidence/
├── mod.rs
├── ghost_employee_signal.rs
├── duplicate_employee_signal.rs
├── duplicate_payroll_signal.rs
├── unexplained_salary_change.rs
├── unauthorised_bonus_signal.rs
├── excessive_overtime_signal.rs
├── altered_timesheet_signal.rs
├── unauthorised_deduction_signal.rs
├── duplicate_payment_destination.rs
├── unexpected_bank_detail_change.rs
├── unexplained_payroll_variance.rs
├── terminated_employee_payment.rs
├── conflicting_leave_record.rs
├── contribution_discrepancy.rs
├── risk_escalation_binding.rs
└── incident_binding.rs
```

These are indicators requiring investigation, not automatic findings of wrongdoing.

Risk, Security, Compliance and Audit retain their respective authoritative responsibilities.

### PART XLI — OFFLINE-FIRST PAYROLL

### 63\. Offline capabilities

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_payroll_profile.rs
├── local_compensation_record.rs
├── local_timesheet.rs
├── local_leave_record.rs
├── local_benefit_record.rs
├── cached_policy_binding.rs
├── cached_authority_binding.rs
├── offline_payroll_preview.rs
├── offline_payroll_calculation.rs
├── provisional_payroll.rs
├── deferred_approval.rs
├── deferred_verification.rs
├── deferred_accounting_binding.rs
├── synchronisation_binding.rs
└── offline_reconciliation.rs
```

| Operation                         | Offline support                           |
| --------------------------------- | ----------------------------------------- |
| Record employee compensation      | Yes                                       |
| Record attendance and timesheets  | Yes                                       |
| Record leave movements            | Yes                                       |
| Calculate payroll                 | Yes, with valid local inputs and policies |
| Generate payslips                 | Yes                                       |
| Approve payroll                   | Where valid local authority exists        |
| Recognise payroll in local ledger | Where local authority permits             |
| Verify current external tax rules | Requires sufficient current evidence      |
| Confirm external salary payments  | Requires valid payment evidence           |
| Transfer money                    | Outside Payroll responsibility            |

An offline employer shall not need a cloud subscription merely to calculate and record salaries.

### PART XLII — DISTRIBUTED AND FEDERATED PAYROLL

### 64\. Distributed domain contracts

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
├── payroll_authority_scope.rs
├── organisation_partition.rs
├── branch_authority_binding.rs
├── delegated_payroll_processing.rs
├── authority_epoch_binding.rs
├── distributed_run_identity.rs
├── distributed_employee_reference.rs
├── distributed_policy_version.rs
├── concurrent_payroll_run.rs
├── conflicting_compensation.rs
├── conflicting_leave_movement.rs
├── conflicting_deduction.rs
├── partition_context.rs
├── authoritative_run_confirmation.rs
├── cross_entity_reconciliation.rs
└── federation_binding.rs
```

A multinational organisation may operate separate payroll authorities for different subsidiaries, branches and jurisdictions.

Failure in one payroll authority must not compromise unrelated organisations.

Distributed networking, consensus and replication shall remain with Runtime and Synchronisation.

### PART XLIII — CONCURRENCY AND IDEMPOTENCY

### 65\. Concurrency contracts

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── employee_period_guard.rs
├── compensation_version_guard.rs
├── payroll_run_guard.rs
├── earning_identity_guard.rs
├── deduction_capacity_guard.rs
├── benefit_enrolment_guard.rs
├── leave_balance_guard.rs
├── leave_reservation_guard.rs
├── approval_version_guard.rs
├── obligation_identity_guard.rs
├── settlement_identity_guard.rs
├── adjustment_identity_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

### 66\. Concurrent leave example

Available employee leave

### 10 days

Request A

### 7 days

Request B

### 6 days

Atomic entitlement validation

A accepted first

7 days reserved

B conflicts

Only 3 days remain

Illustrative policy prohibiting negative leave balances.

### 67\. Idempotency requirements

| Operation                         | Required behaviour            |
| --------------------------------- | ----------------------------- |
| Repeated payroll run command      | Return existing outcome       |
| Same identity with changed inputs | Explicit conflict             |
| Repeated earning import           | No duplicate earnings         |
| Repeated benefit enrolment        | No duplicate active enrolment |
| Repeated leave accrual            | No duplicate entitlement      |
| Repeated deduction instruction    | No duplicate deduction        |
| Repeated accounting request       | No duplicate posting          |
| Repeated payment confirmation     | No duplicate settlement       |
| Repeated statutory remittance     | No duplicate financial effect |

### PART XLIV — RESILIENCE AND RECOVERY

### 68\. Recovery subsystem

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_payroll_preparation.rs
├── interrupted_payroll_calculation.rs
├── interrupted_batch_processing.rs
├── interrupted_benefit_enrolment.rs
├── interrupted_leave_movement.rs
├── interrupted_approval.rs
├── interrupted_accounting.rs
├── interrupted_obligation_creation.rs
├── interrupted_payment_reconciliation.rs
├── interrupted_statutory_remittance.rs
├── uncertain_accounting_outcome.rs
├── uncertain_payment_outcome.rs
├── projection_recovery_binding.rs
├── recovery_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

| Failure                      | Required outcome                         |
| ---------------------------- | ---------------------------------------- |
| Power interruption           | Recover durable payroll state            |
| Calculation failure          | Preserve explicit employee-level failure |
| Partial payroll run          | Report completed and incomplete items    |
| Taxation unavailable         | Preserve pending calculation requirement |
| Invalid statutory policy     | Prevent unsupported finalisation         |
| Accounting timeout           | Preserve uncertain outcome               |
| Duplicate retry              | No duplicate financial effects           |
| Payment provider unavailable | Salary obligation remains outstanding    |
| Database failure             | No false success                         |
| Network partition            | Protect authoritative payroll state      |
| Organisation failure         | Contain affected failure domain          |

### PART XLV — EMPLOYEE SELF-SERVICE

### 69\. Payroll self-service contracts

```text
src/self_service/
├── mod.rs
├── employee_context.rs
├── employee_payroll_view.rs
├── payslip_query.rs
├── earnings_history.rs
├── deduction_history.rs
├── benefit_membership_view.rs
├── leave_balance_view.rs
├── leave_request_binding.rs
├── compensation_statement.rs
├── tax_certificate_query.rs
├── payment_status_view.rs
├── payroll_dispute_request.rs
└── authorised_profile_update.rs
```

The crate provides authorised domain contracts and projections.

User interfaces shall remain within Vimbai's application and presentation layers.

### My employment

Example

Latest net salary

### $1,450.00

Payment reconciled

Payslips

Salary history

Leave

9.5 days available

Benefits

Medical and pension

Deductions

Contribution history

Attendance

Approved work hours

Tax documents

Annual statements

### PART XLVI — REPORTING

### 70\. Payroll reporting

```text
src/reporting/
├── mod.rs
├── reporting_context.rs
├── reporting_snapshot.rs
├── reporting_period.rs
│
├── payroll/
│   ├── mod.rs
│   ├── payroll_register.rs
│   ├── employee_earnings_report.rs
│   ├── gross_to_net_report.rs
│   ├── payroll_summary.rs
│   ├── deduction_report.rs
│   ├── contribution_report.rs
│   └── employer_cost_report.rs
│
├── benefits/
│   ├── mod.rs
│   ├── benefit_plan_report.rs
│   ├── enrolment_report.rs
│   ├── pension_contribution_report.rs
│   ├── leave_balance_report.rs
│   ├── leave_usage_report.rs
│   └── leave_liability_binding.rs
│
├── statutory/
│   ├── mod.rs
│   ├── withholding_report.rs
│   ├── social_security_report.rs
│   ├── statutory_contribution_report.rs
│   ├── remittance_report.rs
│   └── statutory_return_binding.rs
│
├── organisational/
│   ├── mod.rs
│   ├── departmental_payroll.rs
│   ├── branch_payroll.rs
│   ├── project_payroll.rs
│   ├── jurisdiction_payroll.rs
│   └── consolidated_payroll_binding.rs
│
└── freshness/
    ├── mod.rs
    ├── committed_version.rs
    ├── projection_progress.rs
    ├── consistency_status.rs
    └── report_provenance.rs
```

### 71\. Illustrative employer dashboard

### Payroll overview

Illustrative data

Active employees

### 1,250

Gross payroll

### $850,000

Employee deductions

### $150,000

Net payroll

### $700,000

Employer contributions

### $85,000

Total employer cost

### $935,000

### Employment cost trend

### Payroll composition

Reports shall be available at any authorised minute, hour, day, month or year, with explicit freshness and accounting status.

### PART XLVII — PAYROLL ANALYTICS AND INTELLIGENCE

### 72\. Domain-specific analytics

```text
src/analytics/
├── mod.rs
├── payroll_cost_trend.rs
├── compensation_distribution.rs
├── salary_variance.rs
├── overtime_cost_analysis.rs
├── benefit_cost_analysis.rs
├── contribution_analysis.rs
├── leave_utilisation.rs
├── absence_cost_binding.rs
├── payroll_growth.rs
├── departmental_cost_analysis.rs
├── compensation_budget_binding.rs
├── historical_comparison.rs
└── analytics_evidence.rs
```

### 73\. Intelligence signals

```text
src/signals/
├── mod.rs
├── unusual_salary_change.rs
├── rising_overtime_cost.rs
├── missing_payroll_input.rs
├── approaching_statutory_deadline.rs
├── overdue_salary_obligation.rs
├── benefit_eligibility_change.rs
├── expiring_leave_entitlement.rs
├── payroll_budget_variance.rs
├── contribution_discrepancy.rs
├── employee_underpayment_signal.rs
├── payroll_reconciliation_signal.rs
└── intelligence_binding.rs
```

Payroll provides explainable domain signals.

Vimbai Intelligence owns general reasoning, recommendation orchestration and cross-domain analysis.

### PART XLVIII — COMPLIANCE AND AUDIT

### 74\. Compliance integration

```text
src/compliance/
├── mod.rs
├── employment_law_binding.rs
├── minimum_wage_requirement.rs
├── working_time_requirement.rs
├── overtime_requirement.rs
├── statutory_leave_requirement.rs
├── lawful_deduction_requirement.rs
├── protected_earnings_requirement.rs
├── statutory_contribution_requirement.rs
├── payroll_reporting_requirement.rs
├── equal_pay_requirement_binding.rs
├── termination_requirement.rs
├── record_retention_binding.rs
└── compliance_evidence.rs
```

### 75\. Audit evidence

```text
src/audit/
├── mod.rs
├── employment_evidence.rs
├── compensation_change_evidence.rs
├── timesheet_evidence.rs
├── earning_evidence.rs
├── deduction_evidence.rs
├── benefit_evidence.rs
├── leave_movement_evidence.rs
├── calculation_evidence.rs
├── approval_evidence.rs
├── payroll_run_evidence.rs
├── accounting_evidence.rs
├── settlement_evidence.rs
├── statutory_evidence.rs
├── adjustment_evidence.rs
├── historical_provenance.rs
└── audit_binding.rs
```

Payroll shall expose independently verifiable evidence without duplicating the Audit crate.

### PART XLIX — POLICY MANAGEMENT

### 76\. Payroll policies

```text
src/policies/
├── mod.rs
├── payroll_policy.rs
├── policy_registry.rs
├── policy_resolution.rs
├── policy_version.rs
├── policy_effective_date.rs
├── policy_validation.rs
│
├── compensation/
│   ├── mod.rs
│   ├── compensation_policy.rs
│   ├── overtime_policy.rs
│   ├── bonus_policy.rs
│   └── allowance_policy.rs
│
├── deductions/
│   ├── mod.rs
│   ├── deduction_policy.rs
│   ├── deduction_priority.rs
│   ├── protected_earnings_policy.rs
│   └── recovery_policy.rs
│
├── benefits/
│   ├── mod.rs
│   ├── eligibility_policy.rs
│   ├── contribution_policy.rs
│   └── enrolment_policy.rs
│
├── leave/
│   ├── mod.rs
│   ├── accrual_policy.rs
│   ├── usage_policy.rs
│   ├── carry_forward_policy.rs
│   └── encashment_policy.rs
│
└── processing/
    ├── mod.rs
    ├── payroll_run_policy.rs
    ├── approval_policy_binding.rs
    ├── rounding_policy_binding.rs
    ├── correction_policy.rs
    └── reconciliation_policy.rs
```

Payroll policies must be versioned, validated and effective-dated.

No arbitrary hardcoded limits shall exist for employee numbers, salary amounts, payroll periods, benefit plans, leave types or supported jurisdictions.

Operational resource limits must remain configurable and deployment-aware.

### PART L — DOMAIN EVENTS

### 77\. Payroll events

```text
src/events/
├── mod.rs
├── payroll_event.rs
├── employee_payroll_registered.rs
├── compensation_established.rs
├── compensation_changed.rs
├── timesheet_approved.rs
├── earning_recorded.rs
├── deduction_authorised.rs
├── benefit_plan_created.rs
├── employee_enrolled.rs
├── enrolment_terminated.rs
├── leave_accrued.rs
├── leave_reserved.rs
├── leave_consumed.rs
├── leave_adjusted.rs
├── payroll_run_created.rs
├── payroll_calculated.rs
├── payroll_approved.rs
├── payroll_committed.rs
├── payroll_adjusted.rs
├── payroll_reversed.rs
├── obligation_recognised.rs
├── salary_payment_confirmed.rs
├── statutory_remittance_confirmed.rs
├── payroll_reconciled.rs
├── discrepancy_detected.rs
└── publication_binding.rs
```

Event delivery infrastructure shall remain outside Payroll.

Sensitive salary details must not be unnecessarily exposed through event payloads.

### PART LI — QUERIES

### 78\. Query subsystem

```text
src/queries/
├── mod.rs
├── employee_payroll_lookup.rs
├── employment_lookup.rs
├── compensation_lookup.rs
├── compensation_history.rs
├── payroll_run_lookup.rs
├── employee_pay_lookup.rs
├── earnings_lookup.rs
├── deduction_lookup.rs
├── benefit_plan_lookup.rs
├── enrolment_lookup.rs
├── leave_balance_lookup.rs
├── leave_history_lookup.rs
├── statutory_obligation_lookup.rs
├── outstanding_salary_query.rs
├── historical_payroll_query.rs
├── departmental_payroll_query.rs
├── committed_snapshot.rs
├── pagination_binding.rs
├── streaming_query.rs
└── aggregate_query.rs
```

All authoritative aggregate queries must cover the complete applicable dataset.

The existing fixed 1,000-record retrieval limits shall not remain part of financial correctness.

### PART LII — IMPORT AND EXPORT

### 79\. Payroll migration from other systems

```text
src/import/
├── mod.rs
├── import_request.rs
├── source_mapping.rs
├── employee_mapping.rs
├── employment_mapping.rs
├── compensation_mapping.rs
├── earnings_mapping.rs
├── deduction_mapping.rs
├── benefit_plan_mapping.rs
├── enrolment_mapping.rs
├── leave_balance_mapping.rs
├── historical_payroll_mapping.rs
├── pension_mapping.rs
├── statutory_obligation_mapping.rs
├── duplicate_detection.rs
├── import_preview.rs
├── import_validation.rs
└── import_reconciliation.rs
```

### 80\. Payroll export

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── payroll_register_export.rs
├── payslip_export_binding.rs
├── statutory_return_export_binding.rs
├── pension_schedule_export.rs
├── payment_schedule_export.rs
├── leave_report_export.rs
├── benefit_report_export.rs
├── accounting_export_binding.rs
├── redaction_binding.rs
└── export_receipt.rs
```

Generic PDF, CSV, spreadsheet and encrypted Book serialization shall remain outside Payroll.

### PART LIII — LEGACY MIGRATION

### 81\. Migration subsystem

```text
src/migration/
├── mod.rs
├── legacy_benefit_plan.rs
├── legacy_plan_type.rs
├── legacy_contribution_rate.rs
├── legacy_eligibility_months.rs
├── legacy_enrolment.rs
├── legacy_employee_reference.rs
├── legacy_beneficiary.rs
├── legacy_leave_accrual.rs
├── legacy_leave_type.rs
├── legacy_leave_quantity.rs
├── legacy_leave_balance.rs
├── legacy_timestamp.rs
├── legacy_numeric_fallback.rs
├── duplicate_enrolment_resolution.rs
├── historical_balance_reconstruction.rs
├── migration_validation.rs
└── migration_receipt.rs
```

### 82\. Compatibility subsystem

```text
src/compatibility/
├── mod.rs
├── legacy_benefits_exports.rs
├── legacy_plan_commands.rs
├── legacy_plan_responses.rs
├── legacy_enrolment_commands.rs
├── legacy_enrolment_responses.rs
├── legacy_leave_commands.rs
├── legacy_leave_responses.rs
├── legacy_service_routes.rs
├── legacy_calculation_binding.rs
├── contract_versions.rs
├── deprecation.rs
└── compatibility_validation.rs
```

### 83\. Existing function migration mapping

| Existing function           | Proposed destination                      |
| --------------------------- | ----------------------------------------- |
| offer_benefit_plan()        | benefits/plans/plan_registration.rs       |
| benefit_plans_offered()     | queries/benefit_plan_lookup.rs            |
| enroll_employee()           | benefits/enrolment/employee_enrolment.rs  |
| list_employee_enrollments() | queries/enrolment_lookup.rs               |
| accrue_leave()              | leave/accrual/ and leave/usage/           |
| list_employee_leave()       | queries/leave_history_lookup.rs           |
| plan_answer()               | Legacy response compatibility             |
| enrollment_answer()         | Legacy response compatibility             |
| accrual_answer()            | Legacy response compatibility             |
| as_number()                 | Replace with validated serialization      |
| days()                      | Replace with exact leave quantity parsing |

### 84\. Migration requirements

The existing `BenefitPlan`, `BenefitEnrollment` and `LeaveAccrual` records shall not be deleted or silently reinterpreted.

Historical leave balances shall be reconstructed from available movements and compared with stored balances.

Where previous two-decimal rounding or invalid data prevents exact reconstruction, the discrepancy shall be explicitly recorded and resolved through an authorised migration process.

### PART LIV — SCALABILITY AND WORKLOAD MANAGEMENT

### 85\. Workload contracts

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── employee_import_workload.rs
├── timesheet_import_workload.rs
├── payroll_preparation_workload.rs
├── payroll_calculation_workload.rs
├── payroll_review_workload.rs
├── payroll_commit_workload.rs
├── benefit_enrolment_workload.rs
├── leave_accrual_workload.rs
├── statutory_reporting_workload.rs
├── payslip_generation_binding.rs
├── reconciliation_workload.rs
├── projection_rebuild_workload.rs
├── partitioning_contract.rs
├── streaming_contract.rs
├── cancellation_contract.rs
└── resource_requirements.rs
```

### 86\. Intended scale

Individual employer

One employee on an offline mobile device

Small business

Multiple employees and basic benefits

Enterprise

Thousands of employees and multiple departments

Large organisation

Partitioned payroll processing and concurrent workloads

Government

Large public-sector workforces and statutory schemes

Global infrastructure

Independent multinational and federated payroll authorities

Required scalability characteristics include indexed retrieval, incremental calculations, bounded memory, streaming imports, partition-aware processing, backpressure and workload cancellation.

The Payroll crate must not implement a separate runtime or scheduler.

### PART LV — MACHINE-READABLE CONTRACTS

### 87\. Contract directory

```text
payroll/contracts/
├── employment.schema.json
├── employee-payroll-profile.schema.json
├── employer-payroll-profile.schema.json
├── compensation-agreement.schema.json
├── salary-grade.schema.json
├── payroll-period.schema.json
├── payroll-schedule.schema.json
├── timesheet.schema.json
├── earning.schema.json
├── deduction.schema.json
├── contribution.schema.json
├── benefit-plan.schema.json
├── benefit-enrolment.schema.json
├── benefit-eligibility.schema.json
├── leave-definition.schema.json
├── leave-entitlement.schema.json
├── leave-movement.schema.json
├── leave-balance.schema.json
├── pension-membership.schema.json
├── statutory-obligation.schema.json
├── payroll-run.schema.json
├── payroll-calculation.schema.json
├── employee-pay-result.schema.json
├── payroll-approval.schema.json
├── payroll-adjustment.schema.json
├── payroll-reversal.schema.json
├── payroll-obligation.schema.json
├── termination-pay.schema.json
├── payroll-payment.schema.json
├── accounting-fact.schema.json
├── committed-receipt.schema.json
├── payslip-data.schema.json
├── reconciliation-result.schema.json
├── operation-outcome.schema.json
└── payroll-event.schema.json
```

Each contract shall define types, versioning, scope, validation, monetary precision, authority, failure semantics and compatibility.

### PART LVI — BOOK PROFILES

### 88\. Profile directory

```text
payroll/profiles/
├── profile.schema.json
├── household/
│   └── domestic-employment.json
├── sole_trader/
│   └── default.json
├── partnership/
│   └── default.json
├── community/
│   └── default.json
├── company/
│   └── default.json
├── cooperative/
│   └── default.json
├── npo/
│   └── default.json
├── government/
│   └── default.json
├── international/
│   └── default.json
└── custom/
```

Book profiles define applicable capabilities and policies.

Adding a new Book type must not require rewriting Payroll.

Commercial feature availability shall be determined through Monetization and application capability contracts, not independently implemented subscription logic.

### PART LVII — TESTING AND VERIFICATION

### 89\. Test directory

```text
payroll/tests/
├── conformance/
├── integration/
├── employment/
├── profiles/
├── compensation/
├── calendar/
├── time/
├── earnings/
├── deductions/
├── contributions/
├── benefits/
│   ├── plans/
│   ├── eligibility/
│   ├── enrolment/
│   └── valuation/
├── leave/
│   ├── entitlements/
│   ├── accrual/
│   ├── usage/
│   ├── balances/
│   └── encashment/
├── pensions/
├── incentives/
├── advances/
├── employee_loans/
├── reimbursements/
├── statutory/
├── jurisdictions/
├── calculation/
├── figures/
├── runs/
├── continuous/
├── adjustments/
├── termination/
├── international/
├── currency/
├── cost_distribution/
├── obligations/
├── payments/
├── accounting/
├── reconciliation/
├── approvals/
├── security/
├── privacy/
├── offline/
├── distributed/
├── concurrency/
├── recovery/
├── property/
├── fault_injection/
├── migration/
├── compatibility/
└── scale/
```

### 90\. Benchmark directory

```text
payroll/benches/
├── employee_lookup.rs
├── compensation_lookup.rs
├── benefit_enrolment.rs
├── leave_balance_calculation.rs
├── concurrent_leave_movements.rs
├── payroll_preparation.rs
├── employee_calculation.rs
├── batch_payroll_calculation.rs
├── payroll_reconciliation.rs
├── historical_payroll_query.rs
├── statutory_obligation_generation.rs
├── bulk_employee_import.rs
├── bulk_timesheet_import.rs
└── projection_rebuild.rs
```

### 91\. Mandatory acceptance criteria

| Scenario                         | Required outcome                       |
| -------------------------------- | -------------------------------------- |
| Invalid compensation amount      | Explicit rejection                     |
| Unknown earning classification   | Validated extension or rejection       |
| Duplicate employee payroll       | No duplicate financial effect          |
| Missing tax policy               | Explicit incomplete calculation        |
| Invalid contribution rate        | Rejected                               |
| Ineligible benefit enrolment     | Prevented                              |
| Concurrent duplicate enrolment   | Atomic uniqueness                      |
| Leave usage without accrual      | Supported where authorised             |
| Concurrent leave consumption     | No unauthorised over-consumption       |
| Backdated leave movement         | Deterministic reconstruction           |
| Invalid historical leave balance | Explicit discrepancy                   |
| Negative net pay                 | Applicable policy and legal validation |
| Unauthorised deduction           | Prevented                              |
| Changed approved payroll         | Approval revalidation                  |
| Retroactive salary revision      | Correct historical difference          |
| Payroll reversal                 | Original history preserved             |
| Missing ledger receipt           | No false accounting confirmation       |
| Partial salary payment           | Outstanding obligation preserved       |
| Duplicate payment evidence       | No duplicate settlement                |
| Terminated employee payment      | Explicit eligibility review            |
| Multi-currency payroll           | Original currencies preserved          |
| Cross-Book access                | Prevented unless authorised            |
| Employee privacy                 | Field-level protection                 |
| Power failure                    | Recoverable                            |
| Large employee register          | No silent truncation                   |
| Provider outage                  | Failure isolation                      |
| Unsafe Rust                      | Prohibited                             |
| Direct money transfer            | Outside crate responsibility           |

### PART LVIII — FUNDAMENTAL GUARANTEES

### 92\. Required engineering characteristics

| Guarantee       | Payroll interpretation                                              |
| --------------- | ------------------------------------------------------------------- |
| Atomicity       | Related payroll changes commit consistently                         |
| Consistency     | Earnings, deductions and obligations reconcile                      |
| Isolation       | Employees, organisations and concurrent operations remain protected |
| Durability      | Committed payroll survives failures                                 |
| Immutability    | Historical payroll evidence is preserved                            |
| Determinism     | Identical versioned inputs produce equivalent results               |
| Idempotency     | Repeated operations do not duplicate financial effects              |
| Traceability    | Every amount traces to its origin and applicable policy             |
| Recoverability  | Interrupted payroll operations safely resume or reconcile           |
| Confidentiality | Salary and employee information remain protected                    |
| Accountability  | Payroll approvals and corrections are verifiable                    |
| Reproducibility | Historical payroll can be independently reconstructed               |

These guarantees must be verified end to end with the authoritative infrastructure components.

### PART LIX — DOCUMENTATION

### 93\. Documentation structure

```text
payroll/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── employment-model.md
│   ├── compensation-model.md
│   ├── earnings-model.md
│   ├── deductions-model.md
│   ├── contributions-model.md
│   ├── benefits-model.md
│   ├── leave-model.md
│   ├── pension-model.md
│   ├── payroll-calculation.md
│   ├── payroll-run-lifecycle.md
│   ├── continuous-payroll.md
│   ├── statutory-payroll.md
│   ├── international-payroll.md
│   ├── accounting-integration.md
│   ├── monetary-invariants.md
│   ├── security-model.md
│   ├── privacy-model.md
│   ├── concurrency-model.md
│   ├── offline-model.md
│   └── distributed-model.md
├── subsystems/
├── files/
├── contracts/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 94\. Independent per-file design contracts

Every implementation file shall have a corresponding design contract containing:

```text
PURPOSE
STATUS
SCOPE
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
PUBLIC_CONTRACT
INPUTS
OUTPUTS
STATE_MODEL
DOMAIN_INVARIANTS
MONETARY_INVARIANTS
QUANTITY_INVARIANTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONCURRENCY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

No empty placeholder implementations shall be accepted.

The final format must comply with Vimbai's applicable repository governance.

### PART LX — CONSOLIDATED TARGET STRUCTURE

### 95\. Complete proposed Payroll crate

```text
rust/crates/domains/payroll/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── PAYROLL-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── standards/
├── profiles/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── employment/
│   ├── profiles/
│   ├── compensation/
│   ├── calendar/
│   ├── time/
│   ├── earnings/
│   ├── deductions/
│   ├── contributions/
│   ├── benefits/
│   ├── leave/
│   ├── pensions/
│   ├── incentives/
│   ├── advances/
│   ├── employee_loans/
│   ├── reimbursements/
│   ├── statutory/
│   ├── jurisdictions/
│   ├── calculation/
│   ├── figures/
│   ├── runs/
│   ├── continuous/
│   ├── adjustments/
│   ├── termination/
│   ├── international/
│   ├── currency/
│   ├── cost_distribution/
│   ├── obligations/
│   ├── payments/
│   ├── accounting/
│   ├── documents/
│   ├── extraction/
│   ├── reconciliation/
│   ├── approvals/
│   ├── security/
│   ├── privacy/
│   ├── fraud_evidence/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── self_service/
│   ├── reporting/
│   ├── analytics/
│   ├── signals/
│   ├── compliance/
│   ├── audit/
│   ├── policies/
│   ├── events/
│   ├── queries/
│   ├── import/
│   ├── export/
│   ├── migration/
│   ├── compatibility/
│   └── workloads/
│
├── tests/
├── benches/
└── examples/
```

The proposed structure contains 57 top-level source subsystems.

These are logical responsibility boundaries. Files with overlapping responsibilities must be consolidated or reduced to bindings during detailed design reconciliation rather than introducing duplicate implementations.

### PART LXI — IMPLEMENTATION ROADMAP

### 96\. Dependency-first implementation sequence

* Repository reconciliation — Inspect all payroll consumers, routes, persistence contracts and governing design documents.

* Calculation reconciliation — Strengthen existing payroll and pension calculations without duplicating them.

* Foundation — Establish typed identifiers, monetary quantities, employment references and operation contracts.

* Legacy benefits — Correct eligibility, contribution validation and enrolment concurrency.

* Leave management — Replace unsafe running-balance assumptions with validated entitlement movements.

* Employment compensation — Establish versioned employment and remuneration agreements.

* Earnings and deductions — Implement extensible compensation components and authorised deduction rules.

* Statutory integration — Bind authoritative tax, pension and social security policies.

* Payroll runs — Implement preparation, calculation, review, approval and finalisation.

* Accounting integration — Establish authoritative financial recognition and ledger receipts.

* Obligations and payments — Implement payroll liability relationships and external settlement reconciliation.

* Adjustments and termination — Implement retroactive processing, final pay and corrections.

* International payroll — Implement jurisdictional and multi-currency compensation contracts.

* Continuous reporting — Implement real-time, historical and incremental payroll views.

* Security and resilience — Verify confidentiality, concurrency, offline operations and recovery.

* Production assurance — Complete migration, conformance tests, benchmarks and independent file contracts.

* D4 assessment — Freeze only after all implementation-readiness requirements are satisfied.

### PART LXII — ULTIMATE CHARACTERISTICS

### 97\. Target capabilities

Universal payroll

Salaries and wages

Hourly compensation

Piecework compensation

Overtime

Commissions

Bonuses

Allowances

Statutory deductions

Voluntary deductions

Employer contributions

Employee benefits

Medical benefits

Pensions

Actuarial integration

Leave administration

Employee advances

Loan recovery

Expense reimbursements

Termination benefits

Share-based compensation

International payroll

Multi-currency

Multi-jurisdiction

Multi-organisation

Continuous payroll

Payroll reconciliation

Exact arithmetic

Historical reproducibility

Offline-first

Self-hostable

Federated

Distributed

Concurrent

Resilient

Recoverable

Idempotent

Deterministic

Privacy-first

Zero-trust integration

Auditable

Extensible

Resource-aware

OCR integration

Multimodal integration

Safe Rust

Non-custodial

No direct money transfers

These are proposed target capabilities, not verified existing implementations.

### PART LXIII — FINAL ARCHITECTURAL BOUNDARIES

### 98\. Responsibility summary

| Question                                     | Responsible component                   |
| -------------------------------------------- | --------------------------------------- |
| Who is the employee?                         | Identity                                |
| What compensation is agreed?                 | Payroll                                 |
| What has the employee earned?                | Payroll                                 |
| What leave is available?                     | Payroll                                 |
| Which benefits apply?                        | Payroll                                 |
| How are amounts mathematically calculated?   | Calculations                            |
| What tax rules apply?                        | Taxation                                |
| What pension assumptions apply?              | Authoritative actuarial calculations    |
| What financial obligations arise?            | Payroll and Payables                    |
| How should costs be allocated?               | Costing                                 |
| How should compensation be recognised?       | Accounting                              |
| What is the authoritative financial balance? | Ledger Core                             |
| Has the employee actually been paid?         | Payments evidence reconciled by Payroll |
| How are payslips rendered?                   | Documents                               |
| How are records protected?                   | Security                                |
| How are workloads executed?                  | Runtime                                 |
| Who transfers the salary?                    | External financial institutions         |

Payroll owns compensation administration and payroll lifecycle. Calculations owns mathematics. Taxation owns tax rules. Accounting owns recognition. Payments owns settlement evidence. Ledger Core owns financial transaction integrity.

### PART LXIV — FINAL REPOSITORY ASSESSMENT

### 99\. Verification status

| Requirement                           | Status        |
| ------------------------------------- | ------------- |
| Existing Payroll directory            | Verified      |
| Existing package manifest             | Verified      |
| Complete lib.rs                       | Inspected     |
| Complete benefits.rs                  | Inspected     |
| Existing unit test source             | Inspected     |
| Existing calculation crate            | Verified      |
| Payroll calculation public interfaces | Inspected     |
| Pension calculation public interfaces | Inspected     |
| Existing weaknesses                   | Identified    |
| Expanded architecture                 | Specified     |
| Non-duplication boundaries            | Proposed      |
| Complete cross-crate reconciliation   | Outstanding   |
| Independent per-file design contracts | Outstanding   |
| Implementation                        | Not performed |
| Compilation and testing               | Not performed |
| D4 readiness freeze                   | Outstanding   |

### 100\. Inspection limitations and final recommendation

I inspected the complete existing Payroll domain source and verified the separate `calculations/equity_payroll` crate at commit `e91faae45fd306a5a144123cf024498ad7f4418f`.

I have not completed an exhaustive semantic audit of every calculation implementation, every neighbouring crate, API consumer, database contract or repository governance document.

The additional directories and files are proposed architecture. No repository files have been modified, and no tests have been executed.

I recommend retaining both existing crates:

```text
rust/crates/
├── calculations/
│   └── equity_payroll/
│       └── Reusable payroll and pension mathematics
│
└── domains/
    └── payroll/
        └── Comprehensive payroll administration
```

This preserves existing functionality, prevents unnecessary duplication and establishes a clear path toward a universal payroll infrastructure capable of serving individual employers, businesses, governments and international organisations without compromising Vimbai's offline-first, sovereign and non-custodial architecture.
