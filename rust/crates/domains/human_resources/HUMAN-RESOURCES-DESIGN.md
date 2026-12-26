**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Human Resources and Workforce Management Infrastructure

### HUMAN-RESOURCES-DESIGN.md

| Specification                   | Definition                                                                              |
| ------------------------------- | --------------------------------------------------------------------------------------- |
| Repository                      | Benwellonedge28/Vimbai                                                                  |
| Target directory                | rust/crates/domains/human_resources/                                                    |
| Proposed package                | vimbai_service_human_resources                                                          |
| Architectural layer             | Business domain                                                                         |
| Implementation language         | Safe Rust                                                                               |
| Target readiness                | D4                                                                                      |
| Architecture                    | Modular, deterministic, concurrent, resilient and extensible                            |
| Deployment                      | Offline-first, local, self-hosted, distributed and federated                            |
| Primary authority               | Employment relationships and human resources administration                             |
| Financial calculation authority | Payroll and applicable financial domains                                                |
| Financial recognition authority | Accounting                                                                              |
| Financial posting authority     | Ledger Core                                                                             |
| Applicability                   | Small employers, enterprises, institutions, governments and international organisations |
| Document status                 | Proposed engineering architecture                                                       |

### Part I — Repository inspection and reconciliation

### 1\. Actual repository baseline

I accessed the Vimbai repository through the Mukandara Repository Manager and inspected all four pages of the business domain directory inventory, containing 343 entries.

The inspected commit is:

```text
e61bdd364f7fd2cd8b87e06294f0c0b5b8f14b02
```

[View the pinned Vimbai repository](https://github.com/Benwellonedge28/Vimbai/tree/e61bdd364f7fd2cd8b87e06294f0c0b5b8f14b02/rust/crates/domains)

### 1.1 Existing Human Resources directory

At this commit, the following directory does not exist:

```text
rust/crates/domains/human_resources/
```

However, related functionality and architectural specifications already exist elsewhere.

### 1.2 Existing neighbouring components

| Repository component                | Verified presence   |
| ----------------------------------- | ------------------- |
| accounting/src/payroll.rs           | Rust implementation |
| accounting/src/departments.rs       | Rust implementation |
| payroll/src/benefits.rs             | Rust implementation |
| payroll/src/lib.rs                  | Rust implementation |
| payroll/PAYROLL-DESIGN.md           | Design document     |
| departmental/DEPARTMENTAL-DESIGN.md | Design document     |
| identity/src/kyc.rs                 | Rust implementation |
| identity/IDENTITY-DESIGN.md         | Design document     |
| contracts/CONTRACTS-DESIGN.md       | Design document     |
| pensions/PENSIONS-DESIGN.md         | Design document     |
| insurance/INSURANCE-DESIGN.md       | Design document     |
| projects/PROJECTS-DESIGN.md         | Design document     |
| workflow/src/orchestration.rs       | Rust implementation |
| compliance/src/privacy.rs           | Rust implementation |
| security/src/zero_trust.rs          | Rust implementation |

An important change since the previous departmental design discussion is that `domains/departmental/DEPARTMENTAL-DESIGN.md` now exists in the repository.

Human Resources must therefore be designed in coordination with the Departmental architecture, not as another departmental management engine.

### 2\. Verified existing Human Resources-related functionality

### 2.1 Payroll benefits administration

The existing implementation in:

```text
rust/crates/domains/payroll/src/benefits.rs
```

contains 16,278 characters of source and already implements benefits administration and leave accrual functionality.

The inspected source establishes the following behaviours:

* Benefit plan registration.

* Book-scoped benefit plan retrieval.

* Employee benefit enrolment.

* Duplicate enrolment prevention.

* Leave accrual recording.

* Running leave balances.

* Leave consumption recording.

* Exact decimal arithmetic for leave calculations.

The existing persistent record definitions are:

```rust
pub const PLAN: RecordKind =
    RecordKind::new("BenefitPlan", "OWNS_BENEFIT_PLAN");

pub const ENROLLMENT: RecordKind =
    RecordKind::new("BenefitEnrollment", "OWNS_ENROLLMENT");

pub const ACCRUAL: RecordKind =
    RecordKind::new("LeaveAccrual", "OWNS_LEAVE_ACCRUAL");
```

The implementation currently recognises five benefit plan types:

```text
pension
medical
dental
life_insurance
leave
```

And four leave types:

```text
annual
sick
maternity
compassionate
```

[Existing benefits implementation](https://github.com/Benwellonedge28/Vimbai/blob/e61bdd364f7fd2cd8b87e06294f0c0b5b8f14b02/rust/crates/domains/payroll/src/benefits.rs)

### 2.2 Existing limitations requiring reconciliation

| Existing implementation                                          | Proposed architectural correction                                                               |
| ---------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Five fixed benefit types                                         | Extensible, versioned benefit classifications                                                   |
| Four fixed leave types                                           | Jurisdiction-aware, configurable leave classifications                                          |
| Leave quantities represented through Money                       | Exact duration and entitlement quantity types                                                   |
| Decimal output rounded to two places                             | Preserve authoritative precision                                                                |
| Decimal parsing failures can produce zero in response conversion | Explicit invalid-data handling                                                                  |
| Duplicate plan enrolment refused                                 | Preserve uniqueness while supporting historical enrolment intervals and legitimate re-enrolment |
| Running leave balances                                           | Preserve movements and introduce independently verifiable entitlement reconciliation            |

The existing functionality must not simply be copied into Human Resources.

### 2.3 Existing Payroll design creates an ownership overlap

The repository's `PAYROLL-DESIGN.md` explicitly includes employee benefits, leave, compensation and employment-related financial obligations within its proposed scope.

Introducing Human Resources requires a controlled architectural reconciliation.

I propose the following separation:

* Human Resources owns operational employment relationships, attendance, leave requests, leave entitlement quantities and employee benefit eligibility.

* Payroll owns remuneration calculations, monetary benefit calculations, deductions and payroll processing.

* Accounting owns financial recognition.

* Ledger Core owns authoritative financial posting.

This is a proposed amendment to the existing ownership boundaries, not an already approved repository decision.

### 2.4 Existing payroll accounting implementation

The inspected opening section of:

```text
rust/crates/domains/accounting/src/payroll.rs
```

explicitly establishes that the payroll journal consumes already calculated payroll amounts rather than calculating remuneration itself.

It records gross wages, employer contributions, net wages owed and applicable withheld amounts.

This separation must remain intact.

Human Resources shall provide authoritative employment and workforce evidence. It must not calculate or post another payroll journal.

[Existing payroll accounting implementation](https://github.com/Benwellonedge28/Vimbai/blob/e61bdd364f7fd2cd8b87e06294f0c0b5b8f14b02/rust/crates/domains/accounting/src/payroll.rs)

### 3\. Proposed authoritative ownership

| Capability                                   | Authoritative owner                                  |
| -------------------------------------------- | ---------------------------------------------------- |
| Employment relationship                      | Human Resources                                      |
| Employee master employment record            | Human Resources                                      |
| Authentication identity                      | Identity                                             |
| Authentication and authorisation             | Security, RBAC and ABAC                              |
| Organisational departments                   | Departmental                                         |
| Department hierarchy                         | Departmental                                         |
| Job definitions and employment positions     | Human Resources                                      |
| Departmental responsibility assignments      | Departmental                                         |
| Recruitment                                  | Human Resources                                      |
| Employment contract administration           | Human Resources                                      |
| General contract representation              | Contracts                                            |
| Working time and attendance                  | Human Resources                                      |
| Operational leave entitlement                | Human Resources, subject to ownership reconciliation |
| Benefit eligibility and employment enrolment | Human Resources, subject to ownership reconciliation |
| Gross and net remuneration                   | Payroll                                              |
| Monetary benefit calculations                | Payroll                                              |
| Pension obligations and administration       | Pensions                                             |
| Insurance contracts and obligations          | Insurance                                            |
| Statutory tax calculations                   | Taxation and Payroll                                 |
| Labour cost allocation                       | Costing                                              |
| Workforce budget                             | Budgeting                                            |
| Employee benefit recognition                 | Accounting                                           |
| Financial journal commitment                 | Ledger Core                                          |
| General analytical models                    | Analytics and Common                                 |
| Approval execution                           | Workflow                                             |
| Scheduled execution                          | Automation                                           |
| Independent audit                            | Audit                                                |

The purpose of this division is to establish one authoritative writer for every business fact.

### Part II — Human Resources architecture

### 4\. Institutional purpose

Vimbai Human Resources shall provide universal human capital management infrastructure covering the complete relationship between an organisation and the people who perform work for it.

It shall support the entire employment lifecycle, from workforce planning and recruitment through employment, development, remuneration coordination, retirement and separation.

Human Resources shall be more than an employee register. It shall provide a comprehensive Human Resources Information System (HRIS), Human Resources Management System (HRMS), Human Capital Management (HCM) and Workforce Management (WFM) domain.

Its architecture shall support:

* Permanent, temporary, seasonal and casual employees.

* Full-time and part-time employees.

* Apprentices, interns and trainees.

* Independent contractors and consultants.

* Domestic workers.

* Volunteers.

* Directors and executives.

* Expatriates and internationally mobile employees.

* Remote and hybrid workers.

* Agency workers.

* Agricultural and industrial workers.

* Public servants.

* Employees working across multiple departments, locations and jurisdictions.

Employment classification must be determined by applicable facts and legal requirements rather than merely the title assigned to a worker.

### 5\. Universal applicability

| Organisation     | Human Resources applications                                   |
| ---------------- | -------------------------------------------------------------- |
| Household        | Domestic worker administration                                 |
| Sole trader      | Employee records, attendance and employment obligations        |
| Small enterprise | Recruitment, employment, leave and performance                 |
| Manufacturing    | Shift workers, competencies, industrial relations and safety   |
| Transport        | Driver qualifications, working hours and fatigue requirements  |
| Agriculture      | Seasonal workers, piecework and temporary employment           |
| Mining           | Occupational safety, certifications and workforce deployment   |
| Retail           | Shift scheduling, attendance and workforce planning            |
| Healthcare       | Professional credentials, clinical staffing and duty rosters   |
| Education        | Academic appointments, qualifications and workload             |
| Banking          | Personnel administration and regulated-role eligibility        |
| Insurance        | Professional competencies and workforce exposure               |
| Government       | Public service appointments, grades and employment regulations |
| Non-profit       | Employees, volunteers and programme assignments                |
| Multinational    | International assignments and multi-jurisdiction employment    |

The same underlying employment engine shall support these organisations without requiring independent Human Resources implementations for each sector.

### 6\. Human Resources lifecycle

Workforce planning

Determine positions and staffing requirements

Recruitment

Find and assess suitable candidates

Appointment

Establish an authorised employment relationship

Onboarding

Complete employment requirements and assignments

Active employment

Attendance, leave, benefits, development and performance

Career progression

Promotion, transfer, succession and development

Separation

Resignation, retirement, dismissal or contract completion

Post-employment

Historical records and outstanding obligations

Every stage shall preserve applicable authority, evidence, historical revisions and legal obligations.

### Part III — Complete proposed directory architecture

### 7\. Master directory structure

```text
rust/crates/domains/human_resources/
├── Cargo.toml
├── README.md
├── HUMAN-RESOURCES-DESIGN.md
├── HUMAN-RESOURCES-CONTRACT.md
├── HUMAN-RESOURCES-INVARIANTS.md
├── HUMAN-RESOURCES-SECURITY.md
├── HUMAN-RESOURCES-INTEGRATION.md
├── HUMAN-RESOURCES-MIGRATION.md
├── HUMAN-RESOURCES-VERIFICATION.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── policies/
│   ├── classifications/
│   ├── profiles/
│   ├── workforce/
│   ├── personnel/
│   ├── employment/
│   ├── employment_contracts/
│   ├── employment_terms/
│   ├── employment_lifecycle/
│   ├── job_architecture/
│   ├── positions/
│   ├── grades/
│   ├── workforce_planning/
│   ├── recruitment/
│   ├── candidates/
│   ├── selection/
│   ├── appointments/
│   ├── onboarding/
│   ├── probation/
│   ├── assignments/
│   ├── mobility/
│   ├── international_employment/
│   ├── working_time/
│   ├── attendance/
│   ├── timesheets/
│   ├── shifts/
│   ├── rostering/
│   ├── overtime/
│   ├── absence/
│   ├── leave/
│   ├── holidays/
│   ├── remote_work/
│   ├── compensation/
│   ├── benefits/
│   ├── allowances/
│   ├── incentives/
│   ├── employee_expenses/
│   ├── payroll_coordination/
│   ├── pension_coordination/
│   ├── insurance_coordination/
│   ├── skills/
│   ├── competencies/
│   ├── qualifications/
│   ├── certifications/
│   ├── learning/
│   ├── training/
│   ├── talent/
│   ├── performance/
│   ├── career_development/
│   ├── succession/
│   ├── employee_relations/
│   ├── industrial_relations/
│   ├── collective_agreements/
│   ├── grievances/
│   ├── disciplinary/
│   ├── investigations/
│   ├── workplace_safety/
│   ├── occupational_health/
│   ├── wellbeing/
│   ├── accommodations/
│   ├── equality/
│   ├── employee_engagement/
│   ├── recognition/
│   ├── contractors/
│   ├── volunteers/
│   ├── apprenticeships/
│   ├── separation/
│   ├── retirement/
│   ├── post_employment/
│   ├── employee_services/
│   ├── personnel_documents/
│   ├── workforce_economics/
│   ├── workforce_budgeting/
│   ├── labour_costing/
│   ├── actuarial_integration/
│   ├── workforce_risk/
│   ├── workforce_analytics/
│   ├── workforce_intelligence/
│   ├── sustainability/
│   ├── sector_profiles/
│   ├── jurisdiction_profiles/
│   ├── controls/
│   ├── approvals/
│   ├── evidence/
│   ├── integration/
│   ├── reconciliation/
│   ├── persistence/
│   ├── queries/
│   ├── projections/
│   ├── metrics/
│   ├── events/
│   ├── offline/
│   ├── synchronisation/
│   ├── concurrency/
│   ├── distributed/
│   ├── federation/
│   ├── resilience/
│   ├── recovery/
│   ├── security/
│   ├── privacy/
│   ├── compliance/
│   ├── interoperability/
│   ├── compatibility/
│   ├── migration/
│   ├── performance_engineering/
│   └── verification/
│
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

This is the proposed mature architecture. Directories shall be introduced as substantive functionality is implemented, not populated with empty modules merely to reproduce this structure.

Every Rust module directory below shall contain its applicable `mod.rs` or equivalent module declaration.

### Part IV — Domain foundations

### 8\. Foundation

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── revisions.rs
├── errors.rs
├── results.rs
├── invariants.rs
├── validity_intervals.rs
├── effective_dates.rs
├── employment_quantities.rs
├── provenance.rs
├── authority_receipts.rs
└── validation.rs
```

Common shall remain authoritative for reusable identifiers, monetary types, calendars, measurement units and mathematical representations.

Human Resources shall introduce employment-specific semantics without duplicating these foundations.

Working time, leave days, headcount and full-time-equivalent quantities must not be represented as monetary amounts.

### 9\. Context

```text
src/context/
├── mod.rs
├── book_context.rs
├── organisation_context.rs
├── employer_context.rs
├── employment_context.rs
├── worker_context.rs
├── department_reference.rs
├── jurisdiction_context.rs
├── workplace_context.rs
├── actor_context.rs
├── authority_evidence.rs
├── effective_context.rs
└── validation.rs
```

Every operation shall occur within an authorised organisational and Book context.

An employee may work across several Books or organisations, but that relationship shall not grant unrestricted access to their records.

### 10\. Human Resources policies

```text
src/policies/
├── mod.rs
├── policy_definition.rs
├── policy_registry.rs
├── policy_revision.rs
├── policy_resolution.rs
├── policy_precedence.rs
├── policy_applicability.rs
├── employment_policy.rs
├── recruitment_policy.rs
├── working_time_policy.rs
├── attendance_policy.rs
├── leave_policy.rs
├── compensation_policy.rs
├── benefits_policy.rs
├── performance_policy.rs
├── training_policy.rs
├── disciplinary_policy.rs
├── separation_policy.rs
├── privacy_policy.rs
└── validation.rs
```

Policies shall be configurable, effective-dated and traceable.

Policy resolution must consider applicable mandatory law, collective agreements, employment contracts and organisational policies. Their precedence must be determined by jurisdiction-specific rules, not an assumed universal hierarchy.

### 11\. Classifications

```text
src/classifications/
├── mod.rs
├── worker_classification.rs
├── employment_classification.rs
├── occupation_classification.rs
├── job_classification.rs
├── qualification_classification.rs
├── skill_classification.rs
├── leave_classification.rs
├── absence_classification.rs
├── benefit_classification.rs
├── workplace_classification.rs
├── separation_classification.rs
└── validation.rs
```

Common Classification shall provide reusable classification infrastructure.

Adding a new occupation, benefit, leave category or employment arrangement shall not require rewriting the Human Resources engine.

### 12\. Organisation profiles

```text
src/profiles/
├── mod.rs
├── profile_definition.rs
├── profile_registry.rs
├── applicability.rs
├── household_employer/
│   └── requirements.rs
├── small_employer/
│   └── requirements.rs
├── enterprise/
│   └── requirements.rs
├── multinational/
│   └── requirements.rs
├── public_sector/
│   └── requirements.rs
├── nonprofit/
│   └── requirements.rs
└── validation.rs
```

Profiles shall progressively expose applicable capabilities.

A household employing one domestic worker must not be required to configure an enterprise recruitment, talent and succession infrastructure.

### Part V — Workforce and personnel administration

### 13\. Workforce registry

```text
src/workforce/
├── mod.rs
├── worker.rs
├── worker_identity.rs
├── worker_reference.rs
├── worker_classification.rs
├── workforce_registry.rs
├── worker_registration.rs
├── worker_status.rs
├── workforce_population.rs
├── workforce_history.rs
├── duplicate_detection.rs
└── verification.rs
```

The workforce registry shall distinguish a person, a worker, an employment relationship and a user account.

A person may have several legitimate employment relationships without requiring several unrelated personal identities.

### 14\. Personnel records

```text
src/personnel/
├── mod.rs
├── personnel_record.rs
├── personnel_identifier.rs
├── personnel_revision.rs
├── personal_information/
│   ├── identity_reference.rs
│   ├── preferred_name.rs
│   ├── contact_reference.rs
│   └── address_reference.rs
├── employment_information/
│   ├── employee_number.rs
│   ├── employment_reference.rs
│   ├── employment_history.rs
│   └── service_history.rs
├── emergency_contacts/
│   ├── contact_record.rs
│   └── contact_authorisation.rs
├── dependants/
│   ├── dependant_reference.rs
│   ├── relationship_evidence.rs
│   └── eligibility_reference.rs
├── record_correction.rs
├── record_history.rs
└── verification.rs
```

Human Resources owns employment-specific personnel records.

Identity shall remain authoritative for authentication identity and applicable identity verification.

Personal information shall be collected only where necessary for legitimate employment administration.

### Part VI — Employment relationships

### 15\. Employment aggregate

```text
src/employment/
├── mod.rs
├── employment.rs
├── employment_identity.rs
├── employment_revision.rs
├── employer_reference.rs
├── employee_reference.rs
├── employment_type.rs
├── employment_status.rs
├── commencement.rs
├── continuous_service.rs
├── employment_location.rs
├── employment_jurisdiction.rs
├── concurrent_employment.rs
├── employment_extension.rs
├── employment_suspension.rs
├── employment_reactivation.rs
├── employment_history.rs
└── verification.rs
```

The employment relationship shall constitute the primary authoritative employment aggregate.

It must remain independent of the employee's current department, position, compensation arrangement and system login.

### 16\. Employment contracts

```text
src/employment_contracts/
├── mod.rs
├── contract_reference.rs
├── employment_contract_profile.rs
├── contract_requirement.rs
├── contract_offer.rs
├── contract_acceptance.rs
├── contract_commencement.rs
├── contract_amendment.rs
├── contract_renewal.rs
├── fixed_term/
│   ├── term_definition.rs
│   ├── expiry_requirement.rs
│   └── renewal_reference.rs
├── permanent/
│   └── employment_terms_reference.rs
├── temporary/
│   └── temporary_engagement.rs
├── collective/
│   └── collective_agreement_reference.rs
├── termination_reference.rs
└── verification.rs
```

Contracts shall own reusable contractual representations.

Human Resources shall own employment-specific contract administration, applicable employment terms and operational obligations.

### 17\. Employment terms

```text
src/employment_terms/
├── mod.rs
├── terms_definition.rs
├── terms_revision.rs
├── working_hours.rs
├── workplace_terms.rs
├── remuneration_reference.rs
├── leave_entitlement_reference.rs
├── benefits_eligibility_reference.rs
├── probation_terms.rs
├── notice_requirements.rs
├── confidentiality_reference.rs
├── collective_terms_reference.rs
├── statutory_terms_reference.rs
└── validation.rs
```

Employment terms shall preserve their applicable effective dates.

A retrospective change shall not silently overwrite the terms under which previous work was performed.

### 18\. Employment lifecycle

```text
src/employment_lifecycle/
├── mod.rs
├── lifecycle_state.rs
├── lifecycle_transition.rs
├── transition_guard.rs
├── pre_employment.rs
├── active_employment.rs
├── suspended_employment.rs
├── leave_of_absence.rs
├── notice_period.rs
├── terminated_employment.rs
├── retired_employment.rs
├── reemployment.rs
└── verification.rs
```

Employment suspension, leave, resignation and termination must remain distinct states with different operational and legal consequences.

### Part VII — Job architecture and workforce planning

### 19\. Job architecture

```text
src/job_architecture/
├── mod.rs
├── job_definition.rs
├── job_identity.rs
├── job_revision.rs
├── job_family.rs
├── job_function.rs
├── occupation_reference.rs
├── job_description.rs
├── job_responsibilities.rs
├── qualification_requirements.rs
├── competency_requirements.rs
├── working_conditions.rs
├── job_evaluation_reference.rs
├── job_equivalence.rs
└── verification.rs
```

A job describes a category of work. A position represents an authorised instance of that job within an organisation.

These concepts shall not be conflated.

### 20\. Positions

```text
src/positions/
├── mod.rs
├── position.rs
├── position_identity.rs
├── position_revision.rs
├── position_establishment.rs
├── position_authorisation.rs
├── department_reference.rs
├── reporting_relationship_reference.rs
├── position_capacity.rs
├── position_occupancy.rs
├── shared_position.rs
├── vacant_position.rs
├── acting_position.rs
├── position_freeze.rs
├── position_retirement.rs
└── verification.rs
```

Departmental shall remain authoritative for departmental hierarchy and responsibility relationships.

Human Resources shall own authorised employment positions and their occupancy.

### 21\. Grades and employment levels

```text
src/grades/
├── mod.rs
├── grade_definition.rs
├── grade_structure.rs
├── grade_revision.rs
├── job_grade_assignment.rs
├── employee_grade_assignment.rs
├── progression_requirement.rs
├── salary_band_reference.rs
├── grade_equivalence.rs
├── public_service_grade_reference.rs
└── verification.rs
```

Grades shall support configurable employment structures, including professional, technical, managerial and public-service classifications.

### 22\. Workforce planning

```text
src/workforce_planning/
├── mod.rs
├── workforce_plan.rs
├── workforce_plan_revision.rs
├── planning_horizon.rs
├── demand/
│   ├── staffing_demand.rs
│   ├── seasonal_demand.rs
│   ├── operational_demand.rs
│   └── future_position_requirement.rs
├── supply/
│   ├── available_workforce.rs
│   ├── workforce_capacity.rs
│   ├── skill_availability.rs
│   └── projected_workforce_reference.rs
├── gaps/
│   ├── headcount_gap.rs
│   ├── skill_gap.rs
│   ├── succession_gap.rs
│   └── capacity_gap.rs
├── scenarios/
│   ├── expansion_scenario.rs
│   ├── contraction_scenario.rs
│   ├── automation_scenario.rs
│   └── scenario_result_reference.rs
├── recruitment_requirement.rs
├── workforce_budget_reference.rs
└── verification.rs
```

Workforce planning shall distinguish authorised positions, occupied positions, headcount, contracted hours and full-time-equivalent capacity.

### Workforce planning illustration

Illustrative organisational staffing requirements

Authorised positions

### 250

Occupied positions

### 220

Vacant positions

### 30

Position occupancy

### 88%

Production

120/140

Finance

25/30

Sales

40/45

Administration

35/35

### Part VIII — Recruitment and appointment

### 23\. Recruitment management

```text
src/recruitment/
├── mod.rs
├── recruitment_request.rs
├── recruitment_identity.rs
├── recruitment_plan.rs
├── vacancy_reference.rs
├── hiring_requirement.rs
├── recruitment_budget_reference.rs
├── recruitment_approval.rs
├── internal_recruitment/
│   ├── internal_opportunity.rs
│   └── internal_application.rs
├── external_recruitment/
│   ├── vacancy_publication.rs
│   ├── recruitment_channel.rs
│   └── agency_reference.rs
├── recruitment_campaign.rs
├── recruitment_status.rs
├── recruitment_closure.rs
└── verification.rs
```

Recruitment shall require an authorised staffing requirement or documented exception.

External publication and communication shall use approved platform integrations.

### 24\. Candidate administration

```text
src/candidates/
├── mod.rs
├── candidate.rs
├── candidate_identity.rs
├── candidate_profile.rs
├── candidate_application.rs
├── candidate_documents.rs
├── employment_history_reference.rs
├── qualification_evidence.rs
├── candidate_preferences.rs
├── candidate_availability.rs
├── candidate_consent.rs
├── candidate_retention.rs
├── application_withdrawal.rs
└── verification.rs
```

Candidate information shall remain separate from active employee records until an authorised appointment is established.

### 25\. Candidate selection

```text
src/selection/
├── mod.rs
├── selection_process.rs
├── selection_criteria.rs
├── screening/
│   ├── eligibility_screening.rs
│   ├── qualification_screening.rs
│   └── requirement_matching.rs
├── assessments/
│   ├── assessment_definition.rs
│   ├── assessment_result.rs
│   └── assessment_evidence.rs
├── interviews/
│   ├── interview_requirement.rs
│   ├── interview_panel.rs
│   ├── interview_evaluation.rs
│   └── interview_record.rs
├── references/
│   ├── reference_request.rs
│   └── reference_evidence.rs
├── background_checks/
│   ├── lawful_check_requirement.rs
│   └── verification_reference.rs
├── selection_recommendation.rs
├── selection_decision.rs
├── decision_explanation.rs
└── verification.rs
```

Selection shall use job-relevant criteria and documented human oversight.

The system must not autonomously reject candidates using inferred sensitive characteristics or unexplained predictive scores.

### 26\. Appointments

```text
src/appointments/
├── mod.rs
├── appointment_request.rs
├── appointment_authorisation.rs
├── appointment_offer.rs
├── offer_terms.rs
├── offer_revision.rs
├── offer_acceptance.rs
├── offer_decline.rs
├── conditional_appointment.rs
├── appointment_confirmation.rs
├── appointment_withdrawal.rs
├── employment_creation_receipt.rs
└── verification.rs
```

Appointment shall establish the employment relationship only after applicable approval and acceptance requirements are satisfied.

### Part IX — Onboarding and probation

### 27\. Onboarding

```text
src/onboarding/
├── mod.rs
├── onboarding_plan.rs
├── onboarding_requirement.rs
├── documentation_requirements.rs
├── identity_verification_reference.rs
├── employment_contract_reference.rs
├── department_assignment_reference.rs
├── position_assignment.rs
├── equipment_request.rs
├── access_request.rs
├── induction/
│   ├── organisational_induction.rs
│   ├── workplace_induction.rs
│   └── safety_induction.rs
├── training_requirements.rs
├── payroll_registration_reference.rs
├── benefit_enrolment_requirement.rs
├── onboarding_completion.rs
└── verification.rs
```

Workflow shall execute onboarding tasks.

Assets shall manage equipment custody, Security shall manage access authority and Payroll shall manage payroll registration.

### 28\. Probation

```text
src/probation/
├── mod.rs
├── probation_definition.rs
├── probation_period.rs
├── probation_objectives.rs
├── probation_review.rs
├── probation_evidence.rs
├── probation_extension.rs
├── probation_confirmation.rs
├── probation_failure_review.rs
├── probation_decision.rs
└── verification.rs
```

Probation requirements shall depend on applicable employment law and agreed terms.

Failure to complete a probation review must not automatically terminate employment.

### Part X — Workforce assignments and mobility

### 29\. Employment assignments

```text
src/assignments/
├── mod.rs
├── employment_assignment.rs
├── assignment_revision.rs
├── position_assignment.rs
├── workplace_assignment.rs
├── department_assignment_reference.rs
├── project_assignment_reference.rs
├── primary_assignment.rs
├── secondary_assignment.rs
├── temporary_assignment.rs
├── fractional_assignment.rs
├── acting_assignment.rs
├── assignment_history.rs
└── verification.rs
```

The same employee may legitimately perform work across multiple departments, projects or locations.

Assignment quantities and effective intervals shall prevent inappropriate double-counting of workforce capacity.

### 30\. Workforce mobility

```text
src/mobility/
├── mod.rs
├── mobility_request.rs
├── internal_transfer.rs
├── promotion.rs
├── demotion.rs
├── secondment.rs
├── temporary_reassignment.rs
├── relocation.rs
├── assignment_handover.rs
├── mobility_approval.rs
├── mobility_effective_date.rs
├── payroll_change_reference.rs
└── verification.rs
```

A promotion or transfer shall preserve the employee's employment history.

### 31\. International employment

```text
src/international_employment/
├── mod.rs
├── international_assignment.rs
├── home_country_reference.rs
├── host_country_reference.rs
├── legal_employer_reference.rs
├── work_authorisation/
│   ├── permit_reference.rs
│   ├── permit_validity.rs
│   └── renewal_requirement.rs
├── expatriate/
│   ├── assignment_terms.rs
│   ├── relocation_reference.rs
│   └── repatriation_requirement.rs
├── cross_border/
│   ├── employment_jurisdiction.rs
│   ├── social_security_reference.rs
│   ├── tax_residency_reference.rs
│   └── payroll_coordination.rs
├── international_benefits_reference.rs
└── verification.rs
```

Human Resources shall coordinate international employment requirements without duplicating immigration, taxation or financial calculation engines.

### Part XI — Working time and attendance

### 32\. Working time

```text
src/working_time/
├── mod.rs
├── working_time_definition.rs
├── contracted_hours.rs
├── actual_working_hours.rs
├── working_time_interval.rs
├── working_time_calendar.rs
├── working_day.rs
├── rest_period.rs
├── meal_break.rs
├── paid_break.rs
├── unpaid_break.rs
├── night_work.rs
├── on_call_time.rs
├── standby_time.rs
├── travel_time.rs
├── working_time_limits.rs
├── working_time_exception.rs
└── verification.rs
```

Working time shall use exact duration representations and explicit time-zone context.

The system shall correctly handle overnight shifts, daylight-saving transitions, different workweeks and variable working schedules.

### 33\. Attendance

```text
src/attendance/
├── mod.rs
├── attendance_record.rs
├── attendance_event.rs
├── attendance_identity.rs
├── attendance_revision.rs
├── capture/
│   ├── manual_capture.rs
│   ├── terminal_reference.rs
│   ├── mobile_capture.rs
│   ├── offline_capture.rs
│   └── external_capture_reference.rs
├── clock_in.rs
├── clock_out.rs
├── break_start.rs
├── break_end.rs
├── late_arrival.rs
├── early_departure.rs
├── missed_clock_event.rs
├── duplicate_event.rs
├── attendance_correction.rs
├── attendance_approval.rs
├── attendance_reconciliation.rs
└── verification.rs
```

Attendance observations shall remain distinguishable from approved working time.

Biometric or location-based attendance must not be mandatory where less intrusive alternatives satisfy legitimate operational requirements.

Raw biometric templates should not be stored in Human Resources.

### 34\. Timesheets

```text
src/timesheets/
├── mod.rs
├── timesheet.rs
├── timesheet_identity.rs
├── timesheet_revision.rs
├── timesheet_entry.rs
├── working_time_reference.rs
├── project_time_reference.rs
├── departmental_time_reference.rs
├── billable_time_reference.rs
├── nonbillable_time.rs
├── timesheet_submission.rs
├── timesheet_approval.rs
├── timesheet_rejection.rs
├── timesheet_correction.rs
├── timesheet_lock.rs
├── payroll_evidence.rs
├── costing_evidence.rs
└── verification.rs
```

Approved timesheets shall provide authoritative working-time evidence to Payroll and Costing.

They must not independently create remuneration or accounting entries.

### 35\. Shifts

```text
src/shifts/
├── mod.rs
├── shift_definition.rs
├── shift_revision.rs
├── shift_pattern.rs
├── fixed_shift.rs
├── rotating_shift.rs
├── split_shift.rs
├── overnight_shift.rs
├── flexible_shift.rs
├── shift_assignment.rs
├── shift_exchange.rs
├── shift_exception.rs
└── verification.rs
```

### 36\. Rostering

```text
src/rostering/
├── mod.rs
├── roster.rs
├── roster_revision.rs
├── roster_period.rs
├── staffing_requirement.rs
├── employee_availability.rs
├── skill_requirement.rs
├── certification_requirement.rs
├── roster_constraints/
│   ├── working_time_constraints.rs
│   ├── rest_constraints.rs
│   ├── assignment_constraints.rs
│   ├── coverage_constraints.rs
│   └── availability_constraints.rs
├── roster_generation.rs
├── roster_validation.rs
├── roster_publication.rs
├── roster_change.rs
├── emergency_roster.rs
├── coverage_gap.rs
└── verification.rs
```

Human Resources shall define workforce scheduling constraints.

Reusable optimisation algorithms and runtime scheduling infrastructure shall remain in their appropriate shared components.

### Illustrative workforce roster

### Weekly duty roster

Example shifts, not actual employee data

| Worker   | M   | T   | W   | T   | F   | S   | S   |
| -------- | --- | --- | --- | --- | --- | --- | --- |
| Worker A | D   | D   | D   | D   | D   | –   | –   |
| Worker B | N   | N   | –   | –   | N   | N   | –   |
| Worker C | –   | D   | D   | D   | –   | D   | D   |
| Worker D | D   | –   | N   | N   | –   | –   | D   |

D — Day shiftN — Night shift– — Off duty

Actual rosters must pass applicable working-time, qualification, coverage and rest-period validation.

### 37\. Overtime

```text
src/overtime/
├── mod.rs
├── overtime_requirement.rs
├── overtime_request.rs
├── overtime_approval.rs
├── overtime_eligibility.rs
├── overtime_worked.rs
├── overtime_quantity.rs
├── overtime_classification.rs
├── compensatory_time_reference.rs
├── overtime_limit_validation.rs
├── payroll_evidence.rs
└── verification.rs
```

Human Resources shall determine approved overtime quantities and classifications.

Payroll shall calculate applicable overtime remuneration.

### Part XII — Absence and leave management

### 38\. Absence administration

```text
src/absence/
├── mod.rs
├── absence_record.rs
├── absence_classification.rs
├── planned_absence.rs
├── unplanned_absence.rs
├── authorised_absence.rs
├── unauthorised_absence.rs
├── absence_notification.rs
├── absence_evidence.rs
├── return_to_work.rs
├── absence_correction.rs
├── attendance_reconciliation.rs
└── verification.rs
```

An unexplained absence shall not automatically become misconduct or an unpaid deduction.

Applicable evidence, employment policy and review requirements must be considered.

### 39\. Comprehensive leave infrastructure

```text
src/leave/
├── mod.rs
├── foundation/
│   ├── leave_identity.rs
│   ├── leave_quantity.rs
│   ├── leave_period.rs
│   └── leave_classification.rs
├── policies/
│   ├── leave_policy.rs
│   ├── eligibility.rs
│   ├── entitlement_rules.rs
│   ├── accrual_rules.rs
│   ├── carry_forward_rules.rs
│   ├── expiry_rules.rs
│   └── negative_balance_policy.rs
├── entitlements/
│   ├── entitlement.rs
│   ├── entitlement_revision.rs
│   ├── statutory_entitlement.rs
│   ├── contractual_entitlement.rs
│   └── entitlement_adjustment.rs
├── accruals/
│   ├── accrual_record.rs
│   ├── accrual_period.rs
│   ├── service_based_accrual.rs
│   ├── hours_based_accrual.rs
│   ├── proportional_accrual.rs
│   └── accrual_correction.rs
├── balances/
│   ├── opening_entitlement.rs
│   ├── entitlement_movement.rs
│   ├── reserved_entitlement.rs
│   ├── available_entitlement.rs
│   ├── historical_balance.rs
│   └── balance_reconciliation.rs
├── requests/
│   ├── leave_request.rs
│   ├── leave_submission.rs
│   ├── leave_approval.rs
│   ├── leave_rejection.rs
│   ├── leave_cancellation.rs
│   └── leave_amendment.rs
├── categories/
│   ├── annual_leave.rs
│   ├── sick_leave.rs
│   ├── parental_leave.rs
│   ├── maternity_leave.rs
│   ├── paternity_leave.rs
│   ├── adoption_leave.rs
│   ├── compassionate_leave.rs
│   ├── bereavement_leave.rs
│   ├── study_leave.rs
│   ├── unpaid_leave.rs
│   ├── sabbatical_leave.rs
│   ├── compensatory_leave.rs
│   └── custom_leave.rs
├── adjustments/
│   ├── entitlement_transfer.rs
│   ├── carry_forward.rs
│   ├── entitlement_expiry.rs
│   ├── encashment_requirement.rs
│   └── authorised_correction.rs
├── leave_calendar.rs
├── coverage_validation.rs
├── payroll_evidence.rs
├── accounting_evidence.rs
└── verification.rs
```

These categories are illustrative profiles, not a closed enumeration.

The existing Payroll leave accrual implementation shall be reconciled into this architecture if the proposed ownership change is approved.

### 40\. Leave entitlement correctness

The authoritative leave quantity shall satisfy:

B_t=B_0+A+C+J-T-E-X

Where:

| Symbol | Definition                                                   |
| ------ | ------------------------------------------------------------ |
|        | Closing leave entitlement                                    |
|        | Opening entitlement                                          |
|        | Earned accrual                                               |
|        | Applicable carry-forward additions                           |
|        | Signed authorised adjustments                                |
|        | Leave taken                                                  |
|        | Expired entitlement                                          |
|        | Other authorised reductions, including encashment quantities |

Carry-forward must not be counted twice where already included in the opening entitlement.

### Leave entitlement illustration

Opening days

Accrued days

Days taken

Reserved future leave

Remaining entitlement

### 17.00 days

Available after reservations

### 14.00 days

Simplified illustration excluding expiry, carry-forward adjustments and other policy conditions. Production calculations shall use exact quantities.

Human Resources shall own leave quantities. Payroll shall calculate applicable monetary encashment and paid-leave remuneration. Accounting shall recognise applicable employee benefit liabilities.

### 41\. Holidays

```text
src/holidays/
├── mod.rs
├── holiday_calendar_reference.rs
├── jurisdiction_holiday_reference.rs
├── organisational_holiday.rs
├── employee_calendar_assignment.rs
├── holiday_work_evidence.rs
├── substitute_holiday_reference.rs
├── holiday_entitlement.rs
└── verification.rs
```

Common Calendar shall remain authoritative for reusable calendars and date calculations.

### 42\. Remote and hybrid work

```text
src/remote_work/
├── mod.rs
├── remote_work_arrangement.rs
├── remote_work_policy.rs
├── hybrid_schedule.rs
├── remote_work_request.rs
├── workplace_eligibility.rs
├── equipment_requirement.rs
├── remote_work_expense_reference.rs
├── cross_border_work_reference.rs
├── arrangement_review.rs
└── verification.rs
```

Remote work administration shall not introduce invasive employee surveillance.

### Part XIII — Compensation and benefits

### 43\. Compensation administration

```text
src/compensation/
├── mod.rs
├── compensation_arrangement.rs
├── compensation_revision.rs
├── compensation_policy.rs
├── remuneration_basis/
│   ├── salary_basis.rs
│   ├── hourly_basis.rs
│   ├── daily_basis.rs
│   ├── piecework_basis.rs
│   ├── commission_basis.rs
│   └── mixed_basis.rs
├── salary_structures/
│   ├── salary_band.rs
│   ├── salary_scale.rs
│   ├── grade_salary_reference.rs
│   └── market_benchmark_reference.rs
├── compensation_review/
│   ├── review_cycle.rs
│   ├── salary_review.rs
│   ├── promotion_adjustment.rs
│   └── compensation_approval.rs
├── compensation_effective_date.rs
├── compensation_history.rs
├── payroll_terms_reference.rs
└── verification.rs
```

Human Resources shall own approved employment compensation terms.

Payroll shall consume those terms and calculate actual remuneration for the applicable period.

The same salary agreement shall not be independently editable in both crates.

### 44\. Benefits administration

```text
src/benefits/
├── mod.rs
├── benefit_classification.rs
├── benefit_plan_reference.rs
├── benefit_policy.rs
├── eligibility/
│   ├── eligibility_requirement.rs
│   ├── service_eligibility.rs
│   ├── employment_eligibility.rs
│   └── dependant_eligibility.rs
├── enrolment/
│   ├── enrolment.rs
│   ├── enrolment_revision.rs
│   ├── enrolment_request.rs
│   ├── enrolment_approval.rs
│   ├── enrolment_change.rs
│   └── enrolment_termination.rs
├── beneficiaries/
│   ├── beneficiary_reference.rs
│   ├── beneficiary_designation.rs
│   └── beneficiary_change.rs
├── categories/
│   ├── medical_benefit_reference.rs
│   ├── dental_benefit_reference.rs
│   ├── pension_benefit_reference.rs
│   ├── insurance_benefit_reference.rs
│   ├── housing_benefit_reference.rs
│   ├── transport_benefit_reference.rs
│   ├── education_benefit_reference.rs
│   ├── childcare_benefit_reference.rs
│   └── custom_benefit_reference.rs
├── life_event/
│   ├── eligibility_change.rs
│   └── enrolment_review.rs
├── benefit_communication.rs
├── payroll_evidence.rs
└── reconciliation.rs
```

Human Resources shall own the employment relationship's eligibility and enrolment information under the proposed ownership split.

Payroll, Pensions and Insurance shall retain their applicable monetary, financial and contractual authorities.

### 45\. Allowances

```text
src/allowances/
├── mod.rs
├── allowance_entitlement.rs
├── allowance_classification.rs
├── allowance_eligibility.rs
├── housing_allowance_reference.rs
├── transport_allowance_reference.rs
├── meal_allowance_reference.rs
├── travel_allowance_reference.rs
├── hardship_allowance_reference.rs
├── acting_allowance_reference.rs
├── allowance_approval.rs
├── allowance_validity.rs
└── payroll_evidence.rs
```

### 46\. Incentives

```text
src/incentives/
├── mod.rs
├── incentive_policy.rs
├── incentive_eligibility.rs
├── performance_bonus_reference.rs
├── commission_entitlement_reference.rs
├── retention_incentive_reference.rs
├── long_term_incentive_reference.rs
├── share_based_award_reference.rs
├── incentive_approval.rs
├── incentive_evidence.rs
└── reconciliation.rs
```

Equity, Payroll and Accounting shall retain their applicable financial authorities.

### 47\. Employee expenses

```text
src/employee_expenses/
├── mod.rs
├── employee_expense_requirement.rs
├── expense_policy_reference.rs
├── travel_authorisation.rs
├── expense_claim_reference.rs
├── reimbursement_eligibility.rs
├── expense_approval_reference.rs
├── employee_advance_reference.rs
└── reconciliation.rs
```

Payables, Accounting and applicable financial domains shall remain authoritative for employee expense claims and their financial effects.

### Part XIV — Payroll, pensions and insurance coordination

### 48\. Payroll coordination

```text
src/payroll_coordination/
├── mod.rs
├── employee_registration_reference.rs
├── payroll_eligibility.rs
├── payroll_population.rs
├── employment_terms_snapshot.rs
├── remuneration_terms_snapshot.rs
├── approved_time_evidence.rs
├── overtime_evidence.rs
├── leave_evidence.rs
├── absence_evidence.rs
├── benefit_eligibility_evidence.rs
├── allowance_evidence.rs
├── incentive_evidence.rs
├── employment_change_evidence.rs
├── separation_evidence.rs
├── payroll_input_revision.rs
├── payroll_input_validation.rs
├── payroll_submission_reference.rs
├── payroll_result_reference.rs
├── payroll_correction_request.rs
└── reconciliation.rs
```

Human Resources shall provide an immutable or revision-bound snapshot of applicable employment evidence for each payroll calculation.

Payroll shall not calculate remuneration from mutable, unversioned personnel records.

### 49\. Pension coordination

```text
src/pension_coordination/
├── mod.rs
├── pension_scheme_reference.rs
├── pension_membership_requirement.rs
├── pension_eligibility.rs
├── pensionable_service_evidence.rs
├── pensionable_employment_reference.rs
├── beneficiary_reference.rs
├── retirement_evidence.rs
├── employment_termination_evidence.rs
├── pension_contribution_reference.rs
└── reconciliation.rs
```

Pensions shall remain authoritative for pension scheme administration, pension obligations and applicable benefit calculations.

### 50\. Insurance coordination

```text
src/insurance_coordination/
├── mod.rs
├── insurance_policy_reference.rs
├── employee_coverage_eligibility.rs
├── workforce_exposure_evidence.rs
├── insured_population_reference.rs
├── dependant_coverage_reference.rs
├── occupational_incident_reference.rs
├── coverage_change_requirement.rs
├── claim_reference.rs
└── reconciliation.rs
```

Insurance shall remain authoritative for insurance policies, premiums, claims and reserves.

### 51\. End-to-end financial integration

```mermaid
flowchart TD
    HR[Human Resources] --> E[Versioned employment evidence]
    E --> APP[Application orchestration]
    APP --> P[Payroll calculation]
    APP --> C[Costing]
    APP --> B[Budgeting]
    P --> A[Accounting recognition]
    C --> A
    A --> L[Authoritative ledger pathway]
    L --> R[Financial commitment receipt]
    R --> V[Reconciled workforce financial views]
```

Human Resources shall not post financial journals directly.

### Example: employee works overtime

An employee performs ten approved overtime hours.

Human Resources establishes the hours worked, applicable employment terms and approval evidence. Payroll calculates the remuneration. Costing determines the appropriate labour cost attribution. Accounting recognises the resulting expenses and liabilities. Ledger Core commits the authorised financial effects.

Human Resources receives the applicable references and reconciliation status.

This prevents multiple crates from independently calculating and recording the same employee cost.

### Part XV — Skills, qualifications and competencies

### 52\. Skills management

```text
src/skills/
├── mod.rs
├── skill_definition.rs
├── skill_classification_reference.rs
├── skill_profile.rs
├── skill_assignment.rs
├── skill_proficiency.rs
├── skill_evidence.rs
├── skill_assessment.rs
├── skill_validity.rs
├── skill_gap.rs
├── transferable_skill.rs
└── verification.rs
```

### 53\. Competencies

```text
src/competencies/
├── mod.rs
├── competency_framework.rs
├── competency_definition.rs
├── competency_level.rs
├── job_competency_requirement.rs
├── employee_competency.rs
├── competency_assessment.rs
├── competency_evidence.rs
├── competency_gap.rs
├── competency_development.rs
└── verification.rs
```

### 54\. Qualifications

```text
src/qualifications/
├── mod.rs
├── qualification_reference.rs
├── qualification_classification.rs
├── awarding_institution_reference.rs
├── qualification_evidence.rs
├── qualification_verification.rs
├── qualification_equivalence.rs
├── professional_registration_reference.rs
├── qualification_requirement.rs
└── verification.rs
```

### 55\. Certifications

```text
src/certifications/
├── mod.rs
├── certification_record.rs
├── certification_identity.rs
├── certification_requirement.rs
├── issuing_authority_reference.rs
├── certification_evidence.rs
├── certification_validity.rs
├── certification_expiry.rs
├── renewal_requirement.rs
├── suspension_reference.rs
├── revocation_reference.rs
├── assignment_eligibility.rs
└── verification.rs
```

Examples include professional licences, driver qualifications, equipment operating certificates, medical registrations and workplace safety certifications.

An expired mandatory certification shall prevent the applicable assignment where required, without automatically terminating the person's employment.

### Part XVI — Learning and development

### 56\. Learning management

```text
src/learning/
├── mod.rs
├── learning_requirement.rs
├── learning_plan.rs
├── learning_path.rs
├── learning_resource_reference.rs
├── learning_assignment.rs
├── learning_progress.rs
├── learning_assessment.rs
├── learning_completion.rs
├── learning_evidence.rs
└── verification.rs
```

### 57\. Training management

```text
src/training/
├── mod.rs
├── training_programme.rs
├── training_session.rs
├── training_provider_reference.rs
├── training_requirement.rs
├── training_registration.rs
├── training_attendance.rs
├── mandatory_training/
│   ├── compliance_training.rs
│   ├── safety_training.rs
│   └── renewal_requirement.rs
├── professional_development/
│   ├── development_requirement.rs
│   └── continuing_education_reference.rs
├── training_assessment.rs
├── training_completion.rs
├── training_cost_reference.rs
├── training_budget_reference.rs
├── training_effectiveness.rs
└── verification.rs
```

Human Resources shall administer training requirements and evidence.

General educational content delivery may be integrated from external or approved learning platforms.

### Part XVII — Talent and performance management

### 58\. Talent management

```text
src/talent/
├── mod.rs
├── talent_profile.rs
├── talent_requirement.rs
├── talent_pool.rs
├── internal_opportunity.rs
├── critical_skill_reference.rs
├── critical_position_reference.rs
├── development_requirement.rs
├── talent_review.rs
├── talent_retention_requirement.rs
└── verification.rs
```

Talent assessments shall be explainable, relevant to legitimate employment purposes and subject to appropriate human review.

### 59\. Performance management

```text
src/performance/
├── mod.rs
├── performance_policy.rs
├── performance_cycle.rs
├── objectives/
│   ├── employee_objective.rs
│   ├── departmental_objective_reference.rs
│   ├── objective_assignment.rs
│   └── objective_progress.rs
├── measures/
│   ├── performance_measure.rs
│   ├── measurement_definition.rs
│   ├── measurement_evidence.rs
│   └── target_comparison.rs
├── reviews/
│   ├── self_review.rs
│   ├── manager_review.rs
│   ├── peer_review.rs
│   ├── multi_source_review.rs
│   └── review_calibration.rs
├── feedback/
│   ├── feedback_record.rs
│   ├── feedback_response.rs
│   └── feedback_confidentiality.rs
├── improvement/
│   ├── improvement_plan.rs
│   ├── improvement_objective.rs
│   ├── support_requirement.rs
│   └── improvement_review.rs
├── performance_rating.rs
├── performance_decision.rs
├── performance_appeal.rs
└── verification.rs
```

Performance management shall support continuous feedback rather than requiring annual reviews as the only assessment mechanism.

Performance ratings shall not automatically trigger dismissal, promotion or remuneration changes.

### 60\. Career development

```text
src/career_development/
├── mod.rs
├── career_profile.rs
├── career_preference.rs
├── career_path.rs
├── progression_requirement.rs
├── promotion_readiness.rs
├── mentoring/
│   ├── mentor_assignment.rs
│   └── mentoring_plan.rs
├── coaching/
│   ├── coaching_requirement.rs
│   └── coaching_review.rs
├── development_plan.rs
├── development_progress.rs
└── verification.rs
```

### 61\. Succession planning

```text
src/succession/
├── mod.rs
├── succession_plan.rs
├── critical_position_reference.rs
├── successor_candidate.rs
├── readiness_assessment.rs
├── succession_gap.rs
├── development_requirement.rs
├── emergency_successor_reference.rs
├── succession_review.rs
├── appointment_reference.rs
└── verification.rs
```

Departmental shall retain responsibility for departmental managerial assignments and operational handover.

Human Resources shall own workforce succession planning and employment-position readiness.

### Part XVIII — Employee and industrial relations

### 62\. Employee relations

```text
src/employee_relations/
├── mod.rs
├── employee_relation_case.rs
├── case_identity.rs
├── case_revision.rs
├── workplace_concern.rs
├── employee_consultation.rs
├── mediation_reference.rs
├── resolution_requirement.rs
├── resolution_evidence.rs
├── follow_up_requirement.rs
└── verification.rs
```

### 63\. Industrial relations

```text
src/industrial_relations/
├── mod.rs
├── employee_representative_reference.rs
├── union_reference.rs
├── bargaining_unit_reference.rs
├── consultation_requirement.rs
├── negotiation_reference.rs
├── industrial_dispute.rs
├── industrial_action_reference.rs
├── dispute_resolution_reference.rs
├── settlement_reference.rs
└── verification.rs
```

Union membership and related employee information shall receive appropriate confidentiality protection.

Such information must not be used to discriminate against employees.

### 64\. Collective agreements

```text
src/collective_agreements/
├── mod.rs
├── agreement_reference.rs
├── bargaining_population.rs
├── agreement_applicability.rs
├── employment_terms_mapping.rs
├── wage_terms_reference.rs
├── working_time_terms_reference.rs
├── leave_terms_reference.rs
├── benefit_terms_reference.rs
├── agreement_effective_date.rs
├── agreement_revision.rs
└── verification.rs
```

Contracts shall own the underlying agreement representation.

Human Resources shall determine employment-specific applicability under approved legal and policy rules.

### 65\. Grievances

```text
src/grievances/
├── mod.rs
├── grievance_case.rs
├── grievance_submission.rs
├── confidential_submission.rs
├── grievance_classification.rs
├── grievance_acknowledgement.rs
├── grievance_review.rs
├── representation_reference.rs
├── grievance_resolution.rs
├── grievance_appeal.rs
├── retaliation_protection_requirement.rs
├── case_closure.rs
└── verification.rs
```

### 66\. Disciplinary administration

```text
src/disciplinary/
├── mod.rs
├── disciplinary_case.rs
├── allegation.rs
├── applicable_policy_reference.rs
├── notice_requirement.rs
├── evidence_reference.rs
├── employee_response.rs
├── hearing/
│   ├── hearing_requirement.rs
│   ├── hearing_panel.rs
│   ├── representation_reference.rs
│   └── hearing_record.rs
├── finding.rs
├── disciplinary_decision.rs
├── warning_reference.rs
├── corrective_requirement.rs
├── appeal.rs
├── decision_review.rs
└── verification.rs
```

A recorded allegation shall not be treated as an established finding.

Disciplinary actions shall require appropriate procedural safeguards and authorised human decisions.

### 67\. Investigations

```text
src/investigations/
├── mod.rs
├── investigation_case.rs
├── investigation_scope.rs
├── investigator_authority.rs
├── conflict_of_interest.rs
├── evidence_reference.rs
├── witness_reference.rs
├── statement_reference.rs
├── finding_reference.rs
├── investigation_report_reference.rs
├── confidentiality_requirements.rs
└── verification.rs
```

Audit shall remain authoritative for independent organisational and financial audit.

Human Resources investigations concern employment and workplace matters.

### Part XIX — Workplace safety, health and wellbeing

### 68\. Workplace safety

```text
src/workplace_safety/
├── mod.rs
├── safety_requirement.rs
├── workplace_hazard_reference.rs
├── employee_exposure_reference.rs
├── safety_training_reference.rs
├── protective_equipment_reference.rs
├── incident/
│   ├── incident_record.rs
│   ├── incident_classification.rs
│   ├── incident_notification.rs
│   └── affected_worker_reference.rs
├── accident/
│   ├── accident_reference.rs
│   ├── lost_work_time.rs
│   └── compensation_claim_reference.rs
├── corrective_action_reference.rs
├── return_to_work_requirement.rs
└── verification.rs
```

Risk, Compliance, Maintenance and applicable operational domains shall remain authoritative for their respective hazard, equipment and regulatory responsibilities.

### 69\. Occupational health

```text
src/occupational_health/
├── mod.rs
├── occupational_health_requirement.rs
├── fitness_for_work_reference.rs
├── medical_clearance_reference.rs
├── occupational_exposure_reference.rs
├── health_surveillance_requirement.rs
├── work_restriction_reference.rs
├── medical_review_requirement.rs
├── return_to_work_reference.rs
├── confidential_health_reference.rs
└── verification.rs
```

Human Resources shall not become a clinical diagnosis or medical records engine.

Where possible, it shall retain only employment-relevant clearance, restrictions and necessary evidence references.

### 70\. Employee wellbeing

```text
src/wellbeing/
├── mod.rs
├── wellbeing_programme.rs
├── programme_eligibility.rs
├── employee_assistance_reference.rs
├── workload_concern.rs
├── wellbeing_support_request.rs
├── confidential_referral_reference.rs
├── programme_participation.rs
├── aggregate_outcome_reference.rs
└── verification.rs
```

### 71\. Workplace accommodations

```text
src/accommodations/
├── mod.rs
├── accommodation_request.rs
├── accommodation_requirement.rs
├── functional_restriction_reference.rs
├── workplace_adjustment.rs
├── equipment_requirement.rs
├── schedule_adjustment.rs
├── accommodation_decision.rs
├── accommodation_review.rs
├── confidential_evidence_reference.rs
└── verification.rs
```

### 72\. Equality and fair employment

```text
src/equality/
├── mod.rs
├── equal_opportunity_policy.rs
├── fair_recruitment_requirements.rs
├── equal_remuneration_review_reference.rs
├── accessibility_requirements.rs
├── discrimination_concern_reference.rs
├── lawful_monitoring_requirements.rs
├── aggregate_representation_reference.rs
├── corrective_requirement.rs
└── verification.rs
```

Sensitive characteristics shall only be processed where lawful, necessary and appropriately protected.

They must not be used as unjustified decision criteria for recruitment, promotion, compensation or separation.

### Part XX — Employee engagement and recognition

### 73\. Employee engagement

```text
src/employee_engagement/
├── mod.rs
├── engagement_programme.rs
├── employee_feedback.rs
├── survey_definition_reference.rs
├── anonymous_feedback_requirement.rs
├── participation_reference.rs
├── engagement_measure_reference.rs
├── engagement_action_plan.rs
├── action_plan_review.rs
└── verification.rs
```

### 74\. Employee recognition

```text
src/recognition/
├── mod.rs
├── recognition_programme.rs
├── recognition_criteria.rs
├── recognition_nomination.rs
├── recognition_approval.rs
├── service_award_reference.rs
├── achievement_reference.rs
├── monetary_award_reference.rs
├── recognition_history.rs
└── verification.rs
```

Monetary awards shall be processed through Payroll or another applicable financial authority.

### Part XXI — Alternative workforce arrangements

### 75\. Contractors

```text
src/contractors/
├── mod.rs
├── contractor_reference.rs
├── contractor_engagement.rs
├── engagement_classification.rs
├── independent_contractor_assessment.rs
├── contract_reference.rs
├── contractor_assignment.rs
├── qualification_requirement.rs
├── service_evidence_reference.rs
├── invoice_reference.rs
├── engagement_expiry.rs
└── verification.rs
```

Independent contractor invoices shall remain within applicable Purchases, Payables and Accounting pathways.

A contractor must not automatically be treated as a payroll employee.

### 76\. Volunteers

```text
src/volunteers/
├── mod.rs
├── volunteer_record.rs
├── volunteer_engagement.rs
├── volunteer_agreement_reference.rs
├── volunteer_assignment.rs
├── volunteer_availability.rs
├── volunteer_hours.rs
├── volunteer_training.rs
├── volunteer_expense_reference.rs
├── volunteer_service_history.rs
└── verification.rs
```

Non-profit and Community capabilities may consume volunteer information without maintaining duplicate volunteer employment registries.

### 77\. Apprenticeships and internships

```text
src/apprenticeships/
├── mod.rs
├── apprenticeship_programme.rs
├── internship_programme.rs
├── participant_reference.rs
├── training_agreement_reference.rs
├── supervisor_assignment.rs
├── learning_requirement.rs
├── practical_work_requirement.rs
├── progression_review.rs
├── completion_evidence.rs
├── employment_transition_reference.rs
└── verification.rs
```

### Part XXII — Separation and retirement

### 78\. Employment separation

```text
src/separation/
├── mod.rs
├── separation_case.rs
├── separation_identity.rs
├── separation_classification.rs
├── resignation/
│   ├── resignation_notice.rs
│   ├── resignation_acknowledgement.rs
│   └── notice_period.rs
├── termination/
│   ├── termination_requirement.rs
│   ├── termination_authority.rs
│   ├── termination_notice.rs
│   └── termination_decision.rs
├── redundancy/
│   ├── restructuring_reference.rs
│   ├── consultation_requirement.rs
│   ├── selection_review.rs
│   └── redundancy_decision.rs
├── contract_completion/
│   ├── expiry_confirmation.rs
│   └── completion_evidence.rs
├── death_in_service/
│   ├── notification_reference.rs
│   ├── beneficiary_reference.rs
│   └── outstanding_obligation_reference.rs
├── offboarding/
│   ├── offboarding_plan.rs
│   ├── knowledge_handover.rs
│   ├── equipment_return_reference.rs
│   ├── access_revocation_reference.rs
│   ├── outstanding_leave_reference.rs
│   └── final_payroll_requirement.rs
├── exit_interview.rs
├── separation_effective_date.rs
├── separation_confirmation.rs
└── reconciliation.rs
```

Separation shall not erase historical employment records.

The system must distinguish the legal employment termination date from the date on which administrative offboarding is completed.

### 79\. Retirement

```text
src/retirement/
├── mod.rs
├── retirement_requirement.rs
├── retirement_eligibility.rs
├── retirement_notice.rs
├── retirement_plan.rs
├── pension_reference.rs
├── phased_retirement.rs
├── retirement_handover.rs
├── retirement_confirmation.rs
└── verification.rs
```

### 80\. Post-employment administration

```text
src/post_employment/
├── mod.rs
├── former_employee_reference.rs
├── employment_certificate.rs
├── service_record_reference.rs
├── employment_reference_request.rs
├── outstanding_obligation_reference.rs
├── post_employment_benefit_reference.rs
├── reemployment_eligibility.rs
├── record_retention.rs
└── verification.rs
```

Outstanding employment obligations shall remain traceable after separation.

### Part XXIII — Employee services and documentation

### 81\. Employee self-service

```text
src/employee_services/
├── mod.rs
├── employee_service_definition.rs
├── employee_service_request.rs
├── personal_record_update_request.rs
├── employment_information_request.rs
├── leave_request_reference.rs
├── attendance_correction_request.rs
├── payslip_reference.rs
├── benefit_information_request.rs
├── employment_certificate_request.rs
├── confidential_service_request.rs
├── manager_service_request.rs
└── verification.rs
```

Human Resources shall define employee service semantics.

The applications shall provide employee and manager interfaces.

### 82\. Personnel documents

```text
src/personnel_documents/
├── mod.rs
├── document_reference.rs
├── document_classification.rs
├── employment_contract_reference.rs
├── identity_evidence_reference.rs
├── qualification_document_reference.rs
├── work_authorisation_reference.rs
├── appointment_letter_reference.rs
├── employment_certificate_reference.rs
├── document_validity.rs
├── document_expiry.rs
├── document_access_requirements.rs
├── document_retention.rs
└── verification.rs
```

The approved document infrastructure shall own document storage, encryption, versioning and integrity.

Human Resources shall preserve employment-specific document relationships and requirements.

### Part XXIV — Workforce economics and financial coordination

### 83\. Workforce economics

```text
src/workforce_economics/
├── mod.rs
├── economic_context.rs
├── workforce_cost_structure.rs
├── direct_labour_cost_reference.rs
├── indirect_labour_cost_reference.rs
├── total_employment_cost_reference.rs
├── productivity_reference.rs
├── labour_utilisation_reference.rs
├── marginal_labour_cost_reference.rs
├── recruitment_cost_reference.rs
├── turnover_cost_reference.rs
├── training_investment_reference.rs
├── outsourcing_scenario.rs
├── insourcing_scenario.rs
├── workforce_expansion_scenario.rs
├── workforce_restructuring_scenario.rs
├── economic_result_reference.rs
└── verification.rs
```

Finance, Costing and Analytics shall provide applicable reusable calculations.

Human Resources shall supply workforce-specific economic context and evidence.

### 84\. Workforce budgeting

```text
src/workforce_budgeting/
├── mod.rs
├── workforce_budget_requirement.rs
├── authorised_headcount_reference.rs
├── position_budget_reference.rs
├── remuneration_budget_reference.rs
├── recruitment_budget_reference.rs
├── training_budget_reference.rs
├── benefit_budget_reference.rs
├── overtime_budget_reference.rs
├── workforce_forecast_reference.rs
├── budget_variance_reference.rs
├── workforce_budget_revision_request.rs
└── reconciliation.rs
```

Budgeting shall remain authoritative for approved monetary budgets and forecasts.

### 85\. Labour costing

```text
src/labour_costing/
├── mod.rs
├── labour_cost_requirement.rs
├── labour_cost_object_reference.rs
├── department_reference.rs
├── project_reference.rs
├── production_order_reference.rs
├── service_order_reference.rs
├── direct_labour_evidence.rs
├── indirect_labour_evidence.rs
├── labour_time_driver.rs
├── workforce_allocation_driver.rs
├── payroll_cost_reference.rs
├── allocation_result_reference.rs
└── reconciliation.rs
```

Costing shall own the calculation and allocation of labour costs.

Human Resources shall provide approved working-time and workforce assignment evidence.

### Part XXV — Actuarial integration

### 86\. Workforce actuarial infrastructure

```text
src/actuarial_integration/
├── mod.rs
├── workforce_population.rs
├── exposure_definition.rs
├── exposure_period.rs
├── demographic_evidence/
│   ├── authorised_population_data.rs
│   ├── service_duration_evidence.rs
│   └── employment_cohort.rs
├── workforce_transitions/
│   ├── recruitment_observation.rs
│   ├── resignation_observation.rs
│   ├── retirement_observation.rs
│   ├── disability_exposure_reference.rs
│   └── transition_probability_reference.rs
├── workforce_models/
│   ├── survival_model_reference.rs
│   ├── turnover_model_reference.rs
│   ├── workforce_transition_model_reference.rs
│   ├── stochastic_headcount_reference.rs
│   └── scenario_distribution_reference.rs
├── employee_benefits/
│   ├── pension_exposure_reference.rs
│   ├── long_service_benefit_reference.rs
│   ├── accumulated_leave_reference.rs
│   ├── post_employment_benefit_reference.rs
│   └── termination_benefit_reference.rs
├── occupational_exposure/
│   ├── accident_frequency_reference.rs
│   ├── absence_frequency_reference.rs
│   └── loss_severity_reference.rs
├── assumptions_reference.rs
├── model_applicability.rs
├── model_validation_reference.rs
├── uncertainty_reference.rs
├── actuarial_result_reference.rs
└── verification.rs
```

### 86.1 Applicable actuarial methodologies

| Methodology               | Workforce application                                                         |
| ------------------------- | ----------------------------------------------------------------------------- |
| Survival analysis         | Expected employment duration                                                  |
| Multiple-decrement models | Resignation, retirement and other workforce exits                             |
| Markov transition models  | Workforce movement between employment states                                  |
| Frequency-severity models | Occupational loss exposure                                                    |
| Stochastic simulation     | Workforce capacity and future expenditure uncertainty                         |
| Cohort analysis           | Long-term workforce composition                                               |
| Scenario analysis         | Workforce restructuring and expansion                                         |
| Projected unit credit     | Applicable defined-benefit valuation through the authorised financial pathway |
| Sensitivity analysis      | Impact of changing assumptions                                                |

Common Actuarial and Statistics are the proposed owners of reusable mathematical methodologies.

Pensions and Accounting shall retain their respective obligation valuation and recognition responsibilities.

Actuarial workforce models shall not be used as unexplained individual employment termination or hiring mechanisms.

### Part XXVI — Workforce risk, analytics and intelligence

### 87\. Workforce risk

```text
src/workforce_risk/
├── mod.rs
├── workforce_risk_context.rs
├── critical_position_exposure.rs
├── skill_concentration_exposure.rs
├── succession_gap_exposure.rs
├── workforce_capacity_exposure.rs
├── turnover_exposure.rs
├── absenteeism_exposure.rs
├── certification_expiry_exposure.rs
├── working_time_exposure.rs
├── occupational_exposure_reference.rs
├── employment_compliance_exposure.rs
├── workforce_continuity_requirement.rs
├── risk_assessment_reference.rs
└── verification.rs
```

Risk shall remain authoritative for enterprise risk assessment and aggregation.

### 88\. Workforce analytics

```text
src/workforce_analytics/
├── mod.rs
├── workforce_analysis_context.rs
├── population_definition.rs
├── headcount_analysis.rs
├── fte_analysis.rs
├── workforce_composition.rs
├── recruitment_analysis.rs
├── attendance_analysis.rs
├── absence_analysis.rs
├── leave_analysis.rs
├── turnover_analysis.rs
├── retention_analysis.rs
├── compensation_analysis_reference.rs
├── performance_analysis_reference.rs
├── training_analysis.rs
├── succession_analysis.rs
├── workforce_cost_analysis_reference.rs
├── comparative_analysis_reference.rs
└── verification.rs
```

Analytics shall own general statistical and analytical algorithms.

Human Resources shall define workforce-specific measurement populations, evidence and interpretations.

### 89\. Workforce metrics

| Metric                 | Definition                                                                |
| ---------------------- | ------------------------------------------------------------------------- |
| Headcount              | Distinct workers within a defined population                              |
| FTE                    | Contracted or actual hours relative to applicable full-time hours         |
| Vacancy rate           | Vacant authorised positions relative to authorised positions              |
| Turnover rate          | Applicable employment exits relative to the defined workforce population  |
| Retention rate         | Retained members of a defined workforce cohort                            |
| Absence rate           | Applicable absence hours relative to scheduled hours                      |
| Overtime rate          | Overtime hours relative to the defined working-time base                  |
| Time to fill           | Duration between defined recruitment commencement and position fulfilment |
| Cost per hire          | Eligible recruitment costs relative to completed hires                    |
| Training completion    | Completed requirements relative to applicable training requirements       |
| Labour productivity    | Applicable output relative to labour input                                |
| Certification coverage | Valid mandatory qualifications relative to required qualifications        |

Each metric shall preserve its denominator, population, period, exclusions, source and measurement definition.

Undefined ratios shall not silently become zero.

### 90\. Workforce intelligence

```text
src/workforce_intelligence/
├── mod.rs
├── intelligence_context.rs
├── staffing_shortage_signals.rs
├── staffing_surplus_signals.rs
├── skill_gap_signals.rs
├── certification_expiry_signals.rs
├── training_requirement_signals.rs
├── excessive_overtime_signals.rs
├── working_time_conflict_signals.rs
├── leave_coverage_signals.rs
├── attendance_anomaly_signals.rs
├── recruitment_delay_signals.rs
├── succession_gap_signals.rs
├── workforce_cost_anomaly_signals.rs
├── workforce_budget_signals.rs
├── contract_expiry_signals.rs
├── permit_expiry_signals.rs
├── compensation_inconsistency_signals.rs
├── recommendation_explanation.rs
├── recommendation_validation.rs
├── human_review_requirement.rs
└── feedback.rs
```

Human Resources intelligence shall operate without mandatory AI.

Deterministic rules, authoritative observations, statistical evidence and approved actuarial models may identify workforce problems and opportunities.

Examples include insufficient staffing for an upcoming shift, expiring mandatory licences, unapproved overtime, missing employment documentation and inconsistent leave balances.

The intelligence infrastructure shall provide explainable recommendations rather than automatically making adverse employment decisions.

### Part XXVII — Sustainability and sector applicability

### 91\. Workforce sustainability

```text
src/sustainability/
├── mod.rs
├── workforce_sustainability_context.rs
├── decent_work_requirement_reference.rs
├── workforce_development_reference.rs
├── occupational_safety_reference.rs
├── employment_stability_reference.rs
├── workforce_accessibility_reference.rs
├── workforce_social_measure_reference.rs
├── sustainability_reporting_reference.rs
└── verification.rs
```

Environmental and Reporting shall retain applicable sustainability measurement and publication responsibilities.

### 92\. Sector profiles

```text
src/sector_profiles/
├── mod.rs
├── profile_registry.rs
├── applicability.rs
├── household/
│   └── domestic_worker_requirements.rs
├── manufacturing/
│   ├── industrial_workforce.rs
│   ├── shift_requirements.rs
│   └── equipment_competency.rs
├── transport/
│   ├── driver_requirements.rs
│   ├── working_time_requirements.rs
│   └── licence_requirements.rs
├── agriculture/
│   ├── seasonal_employment.rs
│   └── agricultural_workforce.rs
├── mining/
│   ├── occupational_requirements.rs
│   └── workforce_deployment.rs
├── healthcare/
│   ├── clinical_credentials.rs
│   ├── duty_roster_requirements.rs
│   └── professional_registration.rs
├── education/
│   ├── academic_appointments.rs
│   └── academic_workload.rs
├── government/
│   ├── public_service_appointments.rs
│   ├── establishment_requirements.rs
│   └── public_service_grades.rs
├── banking/
│   └── regulated_position_requirements.rs
├── insurance/
│   └── professional_competency_requirements.rs
├── hospitality/
│   └── seasonal_staffing_requirements.rs
├── retail/
│   └── workforce_scheduling_requirements.rs
├── technology/
│   └── technical_competency_requirements.rs
├── nonprofit/
│   └── volunteer_requirements.rs
└── verification.rs
```

Sector profiles shall configure the universal engine.

They shall not introduce separate employee registries, attendance engines or employment lifecycle implementations.

### 93\. Jurisdiction profiles

```text
src/jurisdiction_profiles/
├── mod.rs
├── jurisdiction_reference.rs
├── employment_law_reference.rs
├── minimum_employment_terms.rs
├── working_time_requirements.rs
├── minimum_rest_requirements.rs
├── statutory_leave_requirements.rs
├── minimum_remuneration_reference.rs
├── probation_requirements.rs
├── notice_requirements.rs
├── termination_requirements.rs
├── collective_bargaining_requirements.rs
├── social_security_reference.rs
├── occupational_safety_requirements.rs
├── employee_privacy_requirements.rs
├── effective_date_resolution.rs
└── verification.rs
```

Jurisdiction shall remain extensible.

Adding Zimbabwe, South Africa, Botswana, Kenya, the United Kingdom, the United States or another jurisdiction must not require rewriting the core Human Resources engine.

Jurisdiction-specific legal requirements shall be maintained as validated, versioned policies with appropriate provenance and effective dates.

### Part XXVIII — Controls, approvals and evidence

### 94\. Human Resources controls

```text
src/controls/
├── mod.rs
├── control_definition.rs
├── employment_identity_control.rs
├── appointment_authority_control.rs
├── position_occupancy_control.rs
├── working_time_control.rs
├── attendance_integrity_control.rs
├── leave_entitlement_control.rs
├── compensation_authority_control.rs
├── benefit_eligibility_control.rs
├── qualification_control.rs
├── employment_change_control.rs
├── separation_control.rs
├── confidentiality_control.rs
├── segregation_of_duties.rs
└── verification.rs
```

### 95\. Approvals

```text
src/approvals/
├── mod.rs
├── approval_requirement.rs
├── recruitment_approval.rs
├── appointment_approval.rs
├── employment_change_approval.rs
├── compensation_change_approval.rs
├── overtime_approval.rs
├── attendance_correction_approval.rs
├── leave_approval.rs
├── benefit_enrolment_approval.rs
├── promotion_approval.rs
├── transfer_approval.rs
├── disciplinary_approval.rs
├── separation_approval.rs
├── approval_evidence.rs
└── validation.rs
```

Workflow shall execute approval routing.

Human Resources shall define the applicable business prerequisites and validate approval receipts against the exact operation revision.

### 96\. Employment evidence

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── employment_evidence.rs
├── appointment_evidence.rs
├── contract_evidence.rs
├── attendance_evidence.rs
├── working_time_evidence.rs
├── leave_evidence.rs
├── compensation_evidence.rs
├── benefit_evidence.rs
├── qualification_evidence.rs
├── performance_evidence.rs
├── disciplinary_evidence.rs
├── separation_evidence.rs
├── provenance.rs
├── integrity_reference.rs
└── verification.rs
```

Evidence shall preserve its source, authority, observation time, recording time and applicable revision.

### Part XXIX — Cross-domain integration

### 97\. Integration architecture

```text
src/integration/
├── mod.rs
├── identity/
│   ├── person_reference.rs
│   ├── identity_verification_reference.rs
│   └── identity_binding.rs
├── departmental/
│   ├── department_reference.rs
│   ├── workforce_assignment.rs
│   ├── headcount_evidence.rs
│   └── responsibility_reference.rs
├── contracts/
│   ├── employment_contract_reference.rs
│   └── collective_agreement_reference.rs
├── payroll/
│   ├── employment_snapshot.rs
│   ├── working_time_evidence.rs
│   ├── remuneration_terms.rs
│   ├── benefit_evidence.rs
│   └── payroll_receipt.rs
├── accounting/
│   ├── employment_obligation_evidence.rs
│   ├── employee_benefit_reference.rs
│   └── recognition_receipt.rs
├── costing/
│   ├── labour_time_driver.rs
│   ├── workforce_driver.rs
│   └── allocation_reference.rs
├── budgeting/
│   ├── workforce_budget_requirement.rs
│   └── approved_budget_reference.rs
├── pensions/
│   ├── pensionable_service_evidence.rs
│   └── membership_reference.rs
├── insurance/
│   ├── workforce_exposure_evidence.rs
│   └── coverage_reference.rs
├── taxation/
│   ├── employment_tax_context.rs
│   └── statutory_requirement_reference.rs
├── assets/
│   ├── equipment_assignment_request.rs
│   └── equipment_return_receipt.rs
├── projects/
│   ├── workforce_assignment_reference.rs
│   └── approved_time_evidence.rs
├── manufacturing/
│   ├── workforce_capacity_evidence.rs
│   └── operator_qualification_reference.rs
├── transport/
│   ├── driver_qualification_reference.rs
│   └── working_time_evidence.rs
├── maintenance/
│   ├── technician_competency_reference.rs
│   └── workforce_availability.rs
├── procurement/
│   └── workforce_service_requirement.rs
├── payables/
│   └── employee_expense_reference.rs
├── equity/
│   └── employee_award_reference.rs
├── risk/
│   └── workforce_exposure_reference.rs
├── compliance/
│   └── employment_compliance_evidence.rs
├── reporting/
│   └── workforce_snapshot.rs
├── analytics/
│   └── workforce_population_reference.rs
├── audit/
│   └── employment_evidence_reference.rs
├── workflow/
│   └── approval_receipt.rs
├── automation/
│   └── scheduled_requirement.rs
├── security/
│   └── authority_receipt.rs
├── operation_identity.rs
├── failure_semantics.rs
└── compatibility.rs
```

These modules shall contain Human Resources-facing contracts and evidence references, not copies of neighbouring implementations.

Application orchestration shall coordinate cross-domain operations without prohibited sibling-domain dependencies.

### 98\. Dependency model

```mermaid
flowchart TD
    UI[Employee and manager applications] --> APP[Application orchestration]
    APP --> HR[Human Resources]
    APP --> DEP[Departmental]
    APP --> PAY[Payroll]
    APP --> ID[Identity and Security]
    APP --> WF[Workflow]
    APP --> ACC[Accounting]
    HR --> COM[Approved Common interfaces]
    HR --> STORE[Approved storage interfaces]
    ACC --> L[Authoritative ledger pathway]
    L --> LC[Ledger Core]
```

The final Cargo dependencies shall be reconciled against the repository's actual dependency rules.

### 99\. Proposed package manifest

```toml
[package]
name = "vimbai_service_human_resources"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Employment and workforce management services"

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }

# Approved Common and storage dependencies
# shall be reconciled with the workspace.
```

The crate root shall enforce:

```rust
#![forbid(unsafe_code)]
```

The manifest is proposed and has not been compiled.

### Part XXX — Persistence, queries and reconciliation

### 100\. Persistence

```text
src/persistence/
├── mod.rs
├── repositories/
│   ├── workforce.rs
│   ├── personnel.rs
│   ├── employment.rs
│   ├── employment_revisions.rs
│   ├── positions.rs
│   ├── candidates.rs
│   ├── recruitment.rs
│   ├── appointments.rs
│   ├── assignments.rs
│   ├── attendance.rs
│   ├── timesheets.rs
│   ├── leave_entitlements.rs
│   ├── leave_movements.rs
│   ├── benefit_enrolments.rs
│   ├── compensation_terms.rs
│   ├── qualifications.rs
│   ├── performance.rs
│   ├── employment_cases.rs
│   └── separation.rs
├── transaction_requirements.rs
├── revision_control.rs
├── idempotency_records.rs
├── operation_state.rs
├── historical_snapshot.rs
├── pagination.rs
└── consistency.rs
```

Human Resources shall define its persistence requirements.

Approved database adapters shall provide actual database transactions, indexing, isolation, durability and recovery.

Human Resources shall not contain another SQLite or PostgreSQL implementation.

### 101\. Queries

```text
src/queries/
├── mod.rs
├── workforce_lookup.rs
├── personnel_lookup.rs
├── employment_lookup.rs
├── employee_search.rs
├── employment_history.rs
├── position_occupancy.rs
├── vacancy_query.rs
├── workforce_availability.rs
├── attendance_query.rs
├── working_time_query.rs
├── leave_balance_query.rs
├── leave_history_query.rs
├── benefit_enrolment_query.rs
├── qualification_query.rs
├── training_query.rs
├── performance_query.rs
├── separation_query.rs
├── historical_snapshot_query.rs
└── pagination.rs
```

Queries shall support complete scoped retrieval and configurable resource protection.

There shall be no arbitrary 500-person or 1,000-person business population ceiling.

### 102\. Projections

```text
src/projections/
├── mod.rs
├── employee_directory.rs
├── workforce_overview.rs
├── employment_overview.rs
├── position_overview.rs
├── recruitment_overview.rs
├── attendance_overview.rs
├── roster_overview.rs
├── leave_overview.rs
├── benefits_overview.rs
├── training_overview.rs
├── performance_overview.rs
├── workforce_cost_overview.rs
├── compliance_overview.rs
├── projection_watermark.rs
├── projection_freshness.rs
└── rebuild.rs
```

Projections shall be reconstructable from authoritative employment records and applicable financial references.

A stale projection must not authorise leave, remuneration changes or employee access.

### 103\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── personnel_reconciliation.rs
├── employment_reconciliation.rs
├── position_reconciliation.rs
├── department_assignment_reconciliation.rs
├── attendance_reconciliation.rs
├── timesheet_reconciliation.rs
├── leave_entitlement_reconciliation.rs
├── benefit_enrolment_reconciliation.rs
├── compensation_terms_reconciliation.rs
├── payroll_evidence_reconciliation.rs
├── pension_reference_reconciliation.rs
├── insurance_reference_reconciliation.rs
├── separation_reconciliation.rs
├── discrepancy.rs
├── discrepancy_resolution.rs
└── verification.rs
```

Human Resources shall reconcile employment-related business facts.

It shall not duplicate bank, payroll financial or ledger reconciliation.

### Part XXXI — Domain events

### 104\. Human Resources events

```text
src/events/
├── mod.rs
├── definitions.rs
├── envelope_reference.rs
├── workforce_events.rs
├── employment_events.rs
├── recruitment_events.rs
├── appointment_events.rs
├── assignment_events.rs
├── attendance_events.rs
├── working_time_events.rs
├── leave_events.rs
├── compensation_events.rs
├── benefit_events.rs
├── qualification_events.rs
├── training_events.rs
├── performance_events.rs
├── separation_events.rs
├── event_version.rs
└── validation.rs
```

Proposed event names include:

```text
human_resources.worker.registered
human_resources.employment.created
human_resources.employment.activated
human_resources.employment.terms_changed
human_resources.employment.suspended

human_resources.position.established
human_resources.position.vacated

human_resources.recruitment.requested
human_resources.candidate.applied
human_resources.appointment.confirmed

human_resources.assignment.changed
human_resources.employee.promoted
human_resources.employee.transferred

human_resources.attendance.recorded
human_resources.attendance.corrected
human_resources.timesheet.approved
human_resources.overtime.approved

human_resources.leave.accrued
human_resources.leave.requested
human_resources.leave.reserved
human_resources.leave.approved
human_resources.leave.taken
human_resources.leave.cancelled

human_resources.compensation.changed
human_resources.benefit.enrolled
human_resources.benefit.terminated

human_resources.certification.expiring
human_resources.training.completed
human_resources.performance.reviewed

human_resources.separation.confirmed
human_resources.employment.terminated
human_resources.employee.retired

human_resources.operation.reconciled
```

Platform Events shall remain responsible for transport and delivery.

Events shall carry minimal necessary information. Confidential medical, disciplinary or personnel details shall not be broadcast through general-purpose event payloads.

### Part XXXII — Offline-first infrastructure

### 105\. Offline operation

```text
src/offline/
├── mod.rs
├── capabilities.rs
├── local_authority.rs
├── delegated_authority.rs
├── cached_employment_context.rs
├── cached_work_schedule.rs
├── cached_leave_entitlement.rs
├── offline_attendance.rs
├── offline_timesheet.rs
├── offline_leave_request.rs
├── offline_training_evidence.rs
├── offline_personnel_update_request.rs
├── pending_operations.rs
├── authority_expiry.rs
├── offline_restrictions.rs
└── verification.rs
```

| Operation                        | Offline behaviour                                               |
| -------------------------------- | --------------------------------------------------------------- |
| View authorised employee records | Available from permitted local data                             |
| Record attendance                | Locally recorded with provenance                                |
| Record working time              | Permitted                                                       |
| Submit timesheet                 | Local or pending confirmation                                   |
| Request leave                    | Permitted as a request                                          |
| Approve leave                    | Requires authoritative entitlement and approval authority       |
| Change compensation terms        | Requires applicable delegated authority and revision control    |
| Record training completion       | Permitted with applicable evidence                              |
| Establish employment             | Requires applicable authoritative control                       |
| Terminate employment             | Requires valid authority and applicable procedural requirements |
| Confirm remote payroll results   | Requires authoritative remote evidence                          |

Offline-first operation shall not weaken employment authority or privacy.

### 106\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── employment_revision_exchange.rs
├── personnel_revision_exchange.rs
├── assignment_exchange.rs
├── attendance_event_exchange.rs
├── timesheet_exchange.rs
├── leave_request_exchange.rs
├── leave_movement_exchange.rs
├── benefit_enrolment_exchange.rs
├── compensation_revision_exchange.rs
├── qualification_evidence_exchange.rs
├── authority_receipt_exchange.rs
├── dependency_tracking.rs
├── conflict_classification.rs
├── conflict_resolution.rs
└── verification.rs
```

Last-write-wins shall not silently resolve conflicting employment terms, leave approvals, compensation changes or separation decisions.

### Part XXXIII — Concurrency and distributed operation

### 107\. Concurrency

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── operation_preconditions.rs
├── employee_identity_claim.rs
├── employment_identity_claim.rs
├── employee_number_claim.rs
├── position_occupancy_claim.rs
├── attendance_event_claim.rs
├── leave_entitlement_claim.rs
├── roster_assignment_claim.rs
├── compensation_revision_claim.rs
├── benefit_enrolment_claim.rs
├── separation_operation_claim.rs
├── conflict_detection.rs
└── verification.rs
```

Concurrent operations shall be isolated at the applicable aggregate and relationship scope.

### Concurrent leave approval example

An employee has five available leave days. Two managers simultaneously attempt to approve separate four-day requests.

Available entitlement

### 5 days

Request A 4 days

Request B 4 days

Atomic entitlement validation

Revision check and reservation

Request A approved

1 day remains

Request B re-evaluated

Insufficient entitlement under ordinary policy

The result must remain correct regardless of which request reaches the authoritative transaction first.

Where an authorised negative-balance policy applies, the system must enforce that policy explicitly.

### 108\. Distributed workforce administration

```text
src/distributed/
├── mod.rs
├── organisation_partition.rs
├── employer_partition.rs
├── regional_partition.rs
├── workforce_partition.rs
├── authority_assignment.rs
├── remote_employment_reference.rs
├── cross_region_assignment.rs
├── coordination_state.rs
├── partial_failure.rs
└── reconciliation.rs
```

Distributed organisations shall support independently authorised local operations while preserving central or federated employment authority.

Runtime shall own general distributed execution and resource management.

### 109\. Federation

```text
src/federation/
├── mod.rs
├── participant_reference.rs
├── employer_reference.rs
├── external_worker_reference.rs
├── external_employment_reference.rs
├── secondment_agreement_reference.rs
├── shared_workforce_reference.rs
├── external_authority.rs
├── trust_evidence.rs
├── selective_disclosure.rs
├── cross_organisation_evidence.rs
└── reconciliation.rs
```

Federated organisations shall retain independent ownership of employment relationships and personnel information.

A shared worker or secondment arrangement shall not grant unrestricted access to another employer's records.

### Part XXXIV — Resilience and recovery

### 110\. Resilience

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── interrupted_operation.rs
├── connectivity_failure.rs
├── power_interruption.rs
├── unavailable_authority.rs
├── incomplete_employment_evidence.rs
├── incomplete_payroll_evidence.rs
├── degraded_operation.rs
├── retry_eligibility.rs
├── failure_isolation.rs
└── continuity.rs
```

### 111\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_employment_creation.rs
├── interrupted_appointment.rs
├── interrupted_assignment.rs
├── interrupted_attendance_recording.rs
├── interrupted_timesheet_approval.rs
├── interrupted_leave_accrual.rs
├── interrupted_leave_approval.rs
├── interrupted_benefit_enrolment.rs
├── interrupted_compensation_change.rs
├── interrupted_payroll_submission.rs
├── interrupted_separation.rs
├── missing_authority_receipt.rs
├── unknown_operation_outcome.rs
├── orphaned_operation.rs
├── compensation_request.rs
├── replay_validation.rs
├── projection_rebuild.rs
└── recovery_verification.rs
```

### Recovery scenario

An approved employment change is submitted to Payroll. Payroll accepts the revised employment evidence, but Human Resources loses power before recording the acknowledgement.

After restart, Human Resources shall recover the original operation identity, query the authoritative outcome, retrieve the existing receipt and reconcile the operation.

It must not submit an unrelated duplicate change.

Cross-authority operations shall use durable coordination state and idempotent contracts. Distributed atomicity must not be claimed where the infrastructure cannot provide it.

### Part XXXV — Security, privacy and compliance

### 112\. Human Resources security

```text
src/security/
├── mod.rs
├── operation_permissions.rs
├── employee_record_access.rs
├── manager_access_scope.rs
├── recruiter_access_scope.rs
├── payroll_evidence_access.rs
├── compensation_access.rs
├── benefits_access.rs
├── medical_information_access.rs
├── disciplinary_case_access.rs
├── grievance_case_access.rs
├── employment_change_authority.rs
├── separation_authority.rs
├── segregation_of_duties.rs
├── external_evidence_validation.rs
└── security_evidence.rs
```

Security, Identity, RBAC and ABAC shall provide authoritative access decisions.

Human Resources shall define employment-specific resource scopes and business permissions.

| Actor                       | Illustrative access                              |
| --------------------------- | ------------------------------------------------ |
| Employee                    | Own authorised employment information            |
| Line manager                | Applicable direct-report operational information |
| Recruiter                   | Authorised candidate and recruitment records     |
| HR administrator            | Applicable employment administration records     |
| Payroll officer             | Required remuneration and approved time evidence |
| Occupational health officer | Restricted occupational health information       |
| Auditor                     | Explicitly authorised evidence                   |
| Executive                   | Applicable aggregate workforce information       |

These are illustrative roles, not a hardcoded universal role catalogue.

### 113\. Privacy

```text
src/privacy/
├── mod.rs
├── personnel_information_classification.rs
├── purpose_limitation.rs
├── data_minimisation.rs
├── candidate_privacy.rs
├── employee_privacy.rs
├── dependant_privacy.rs
├── compensation_confidentiality.rs
├── medical_information_protection.rs
├── disciplinary_confidentiality.rs
├── grievance_confidentiality.rs
├── sensitive_information_requirements.rs
├── consent_reference.rs
├── lawful_basis_reference.rs
├── selective_disclosure.rs
├── redaction_requirements.rs
├── retention_requirements.rs
├── erasure_requirements.rs
├── employee_information_request.rs
└── export_validation.rs
```

Personnel information shall be separated from general organisational and financial data where appropriate.

Immutable financial records must not be used as justification for indefinitely retaining unrelated sensitive personnel information.

### 114\. Compliance

```text
src/compliance/
├── mod.rs
├── jurisdiction_reference.rs
├── employment_law_reference.rs
├── statutory_employment_requirements.rs
├── working_time_compliance.rs
├── minimum_rest_compliance.rs
├── leave_compliance.rs
├── employment_classification_compliance.rs
├── collective_agreement_compliance.rs
├── occupational_safety_compliance.rs
├── work_authorisation_compliance.rs
├── employee_privacy_compliance.rs
├── remuneration_requirement_reference.rs
├── employee_benefit_requirement_reference.rs
├── termination_compliance.rs
├── regulatory_reporting_reference.rs
└── compliance_evidence.rs
```

### Potential international alignment targets

| Framework                           | Applicable subject                      |
| ----------------------------------- | --------------------------------------- |
| ILO conventions and recommendations | Labour and employment principles        |
| ISO 30400 series                    | Human resources management              |
| ISO 30414                           | Human capital reporting                 |
| ISO 30405                           | Recruitment                             |
| ISO 30409                           | Workforce planning                      |
| ISO 45001                           | Occupational health and safety          |
| ISO 45003                           | Psychological health and safety at work |
| ISO 27001                           | Information security management         |
| IAS 19                              | Employee benefits                       |
| IFRS 2                              | Share-based payment                     |
| IPSAS 39                            | Public-sector employee benefits         |
| GDPR, where applicable              | Personal information protection         |

These are potential alignment targets, not verified certifications or a claim that every framework applies to every employer.

The applicable editions, jurisdictions and effective dates shall be determined through Standards and Compliance.

### Part XXXVI — Interoperability and migration

### 115\. Interoperability

```text
src/interoperability/
├── mod.rs
├── employee_mapping.rs
├── employment_mapping.rs
├── organisation_mapping.rs
├── position_mapping.rs
├── attendance_mapping.rs
├── working_time_mapping.rs
├── leave_mapping.rs
├── benefit_mapping.rs
├── compensation_mapping.rs
├── qualification_mapping.rs
├── payroll_evidence_mapping.rs
├── import_validation.rs
├── export_validation.rs
└── compatibility.rs
```

Human Resources shall support migration from existing HR systems, ERP systems, spreadsheets, paper registers and external payroll systems.

External connectors shall remain within approved integration infrastructure.

Multimodal and OCR capabilities may extract employment information from paper records, subject to validation and authorised human confirmation.

### 116\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_benefit_plan_contract.rs
├── legacy_enrolment_contract.rs
├── legacy_leave_accrual_contract.rs
├── legacy_leave_quantity_mapping.rs
├── legacy_employee_reference.rs
├── legacy_payroll_evidence.rs
├── contract_version.rs
├── compatibility_validation.rs
└── deprecation.rs
```

### 117\. Migration from existing Payroll benefits implementation

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── migration_checkpoint.rs
├── legacy_plan_mapping.rs
├── legacy_enrolment_mapping.rs
├── legacy_leave_mapping.rs
├── legacy_employee_identity_mapping.rs
├── legacy_leave_quantity_conversion.rs
├── legacy_entitlement_reconstruction.rs
├── legacy_classification_mapping.rs
├── historical_record_preservation.rs
├── duplicate_detection.rs
├── discrepancy_quarantine.rs
├── migration_validation.rs
├── cutover_verification.rs
└── reconciliation.rs
```

### 117.1 Existing record ownership reconciliation

| Existing record    | Proposed treatment                                                                                  |
| ------------------ | --------------------------------------------------------------------------------------------------- |
| BenefitPlan        | Reconcile operational benefit definitions and monetary plan terms with their designated authorities |
| BenefitEnrollment  | Preserve historical enrolment identity and migrate operational ownership if approved                |
| LeaveAccrual       | Preserve original accrual evidence and reconcile exact entitlement quantities                       |
| PAYROLL_RUN        | Remain within the applicable payroll accounting pathway                                             |
| Department records | Remain within the approved Departmental migration pathway                                           |

### 117.2 Migration correctness

Migration shall preserve existing record identities and historical evidence wherever possible.

The system shall independently reconcile original leave balances before cutover. Where legacy values have already lost precision, that uncertainty shall be documented rather than concealed through invented quantities.

There shall be exactly one authoritative writer for every migrated responsibility throughout the transition.

### Part XXXVII — Core domain model

### 118\. Proposed primary types

```text
WorkerId
Worker
WorkerClassification
PersonnelRecord
EmploymentId
Employment
EmploymentRevision
EmploymentTerms
EmploymentStatus

JobDefinition
JobFamily
PositionId
Position
PositionOccupancy
EmploymentGrade
EmploymentAssignment

RecruitmentRequest
Candidate
CandidateApplication
SelectionDecision
Appointment

WorkingTimeInterval
AttendanceEvent
Timesheet
ApprovedWorkingTime
OvertimeEvidence
Shift
Roster

LeavePolicy
LeaveEntitlement
LeaveQuantity
LeaveMovement
LeaveReservation
LeaveRequest

CompensationArrangement
BenefitEligibility
BenefitEnrollment
PayrollEvidenceSnapshot

Skill
Competency
Qualification
Certification
TrainingRequirement

PerformanceReview
CareerDevelopmentPlan
SuccessionPlan
EmploymentCase
SeparationOperation
AuthorityReceipt
```

### 119\. Illustrative employment aggregate

```rust
pub struct Employment {
    id: EmploymentId,
    employer: EmployerReference,
    worker: WorkerReference,
    classification: EmploymentClassification,
    jurisdiction: JurisdictionReference,
    contract: Option<ContractReference>,
    commencement: EffectiveDate,
    status: EmploymentStatus,
    revision: Revision,
}
```

The model is conceptual and has not been compiled.

Working-time records, compensation revisions, assignments, leave movements and employment cases shall be independently versioned where necessary.

An employment aggregate must not contain an unbounded collection of every attendance event or personnel document.

### 120\. Proposed command model

```text
RegisterWorker
CreateEmployment
ActivateEmployment
AmendEmploymentTerms

EstablishPosition
AssignPosition
VacatePosition

RequestRecruitment
RegisterCandidateApplication
RecordSelectionDecision
ConfirmAppointment

AssignEmployee
TransferEmployee
PromoteEmployee

RecordAttendance
CorrectAttendance
SubmitTimesheet
ApproveTimesheet
ApproveOvertime

AccrueLeave
RequestLeave
ReserveLeave
ApproveLeave
CancelLeave
RecordLeaveTaken

ChangeCompensationTerms
DetermineBenefitEligibility
EnrollEmployeeBenefit

RecordQualification
VerifyCertification
CompleteTraining

RecordPerformanceReview
CreateDevelopmentPlan

OpenEmploymentCase
RecordEmploymentDecision

ConfirmSeparation
ConfirmRetirement
ReconcileEmploymentOperation
```

Every authoritative command shall carry the applicable operation identity, expected revision, authorised context and evidence.

### 121\. Temporal semantics

| Time dimension       | Meaning                                                         |
| -------------------- | --------------------------------------------------------------- |
| Effective time       | When the employment fact becomes applicable                     |
| Observation time     | When an event such as attendance occurred                       |
| Recording time       | When the system recorded the event                              |
| Approval time        | When an authorised decision was made                            |
| Commitment time      | When the authoritative transaction committed                    |
| Synchronisation time | When records were exchanged                                     |
| Expiry time          | When a qualification, permission or entitlement ceases to apply |

Historical queries shall distinguish what was applicable at a particular time from what was known to the system at that time.

### Part XXXVIII — Continuous workforce and financial visibility

### 122\. Continuous processing

Human Resources shall not require month-end processing before users can view current workforce information.

As soon as authoritative employment events are committed, applicable operational projections shall be updated.

Financial information shall become available after the applicable Payroll, Accounting and Ledger Core processing has completed.

| Information                   | Availability                                      |
| ----------------------------- | ------------------------------------------------- |
| Employee count                | After employment status commitment                |
| Attendance                    | After observation recording, with approval status |
| Leave balance                 | After authoritative entitlement movement          |
| Available staffing            | After applicable assignment and roster updates    |
| Accrued remuneration estimate | After applicable Payroll calculation              |
| Recognised employee costs     | After Accounting and ledger commitment            |
| Employee benefit liabilities  | After applicable financial recognition            |
| Historical workforce reports  | At any supported effective date                   |

Estimated, approved, recognised and committed amounts shall remain clearly distinguishable.

### Part XXXIX — Configuration and documentation

### 123\. Configuration

```text
config/
├── employment_profiles/
├── jurisdiction_profiles/
├── sector_profiles/
├── recruitment_policies/
├── working_time_policies/
├── attendance_policies/
├── leave_policies/
├── compensation_policies/
├── benefits_policies/
├── performance_policies/
├── training_policies/
├── safety_policies/
├── disciplinary_policies/
├── separation_policies/
├── privacy_policies/
└── README.md
```

### 124\. Reference data

```text
reference_data/
├── occupations/
├── job_classifications/
├── employment_classifications/
├── skill_classifications/
├── qualification_classifications/
├── competency_frameworks/
├── leave_classifications/
├── benefit_classifications/
├── workforce_metric_definitions/
├── sector_profiles/
├── jurisdiction_requirements/
├── provenance/
└── README.md
```

Reference data shall preserve licensing, provenance, applicability and effective dates.

### 125\. Schemas

```text
schemas/
├── workforce/
├── personnel/
├── employment/
├── employment_terms/
├── positions/
├── recruitment/
├── appointments/
├── assignments/
├── attendance/
├── timesheets/
├── leave/
├── compensation/
├── benefits/
├── qualifications/
├── training/
├── performance/
├── separation/
├── reconciliation/
└── events/
```

Schemas shall reuse the repository's approved contract and serialization infrastructure.

### 126\. Engineering documentation

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── authority-boundaries.md
│   ├── dependency-rules.md
│   ├── domain-model.md
│   ├── lifecycle-model.md
│   └── consistency-model.md
├── employment/
├── workforce-planning/
├── recruitment/
├── onboarding/
├── working-time/
├── attendance/
├── leave/
├── compensation/
├── benefits/
├── payroll-integration/
├── skills/
├── learning/
├── performance/
├── employee-relations/
├── occupational-safety/
├── workforce-economics/
├── actuarial-integration/
├── separation/
├── integration/
├── offline/
├── concurrency/
├── distributed/
├── federation/
├── recovery/
├── security/
├── privacy/
├── compliance/
├── migration/
├── testing/
├── decisions/
└── components/
    └── README.md
```

Every implemented source file shall have corresponding engineering documentation covering responsibilities, dependencies, invariants, failure semantics, security requirements and verification.

### Part XL — User experience

### 127\. Human Resources workspace

### Human Resources

Illustrative workspace

Active employees

### 220

Open positions

### 30

On leave today

### 12

Pending approvals

### 18

### Workforce management

Employees

Personnel and employment records

Recruitment

8 active recruitment processes

Attendance

Working time and timesheets

Leave

6 requests awaiting review

Compensation

Employment remuneration terms

Training

14 outstanding training requirements

Performance

Employee objectives and reviews

Compliance

3 certifications approaching expiry

### 128\. Employee profile

### Example Employee

EMP-000128 · Production

Active employment

Position

Production supervisor

Employment type

Permanent

Leave available

### 17 days

Training completion

### 90%

Employment history

Assignments

Attendance and timesheets

Leave and benefits

Compensation

Skills and qualifications

Performance

Documents

Access to each section shall depend on the actor's authority.

### 129\. Workforce analytics dashboard

### Workforce trends

Synthetic six-month workforce data

### Workforce distribution

### 130\. Application navigation

```text
Human Resources
├── Overview
├── Workforce
│   ├── Employees
│   ├── Contractors
│   ├── Volunteers
│   └── Former employees
├── Organisation
│   ├── Jobs
│   ├── Positions
│   ├── Grades
│   └── Department assignments
├── Recruitment
├── Onboarding
├── Working time
│   ├── Attendance
│   ├── Timesheets
│   ├── Shifts
│   ├── Rosters
│   └── Overtime
├── Leave
├── Compensation
├── Benefits
├── Learning
├── Skills and qualifications
├── Performance
├── Career development
├── Succession
├── Employee relations
├── Workplace safety
├── Workforce planning
├── Workforce costs
├── Reports
├── Compliance
├── History
└── Settings
```

The interface shall expose only applicable capabilities based on Book type, organisational profile, entitlement and actor authority.

### Part XLI — Testing and verification

### 131\. Test architecture

```text
tests/
├── unit/
│   ├── employment/
│   ├── personnel/
│   ├── positions/
│   ├── recruitment/
│   ├── attendance/
│   ├── working_time/
│   ├── leave/
│   ├── benefits/
│   ├── compensation/
│   └── separation/
├── property/
│   ├── stable_employment_identity.rs
│   ├── employment_lifecycle.rs
│   ├── position_occupancy.rs
│   ├── working_time_conservation.rs
│   ├── leave_quantity_conservation.rs
│   ├── leave_reservation_correctness.rs
│   ├── historical_terms_correctness.rs
│   ├── enrolment_uniqueness.rs
│   ├── idempotency.rs
│   └── temporal_consistency.rs
├── integration/
│   ├── identity/
│   ├── departmental/
│   ├── payroll/
│   ├── accounting/
│   ├── costing/
│   ├── budgeting/
│   ├── pensions/
│   ├── insurance/
│   ├── contracts/
│   └── workflow/
├── jurisdiction/
├── concurrency/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── recovery/
├── security/
├── privacy/
├── migration/
├── interoperability/
├── performance/
└── conformance/
```

Cross-domain tests shall execute through approved application or integration-suite boundaries.

### 132\. Benchmarks

```text
benches/
├── employee_registration.rs
├── employee_lookup.rs
├── workforce_search.rs
├── employment_history.rs
├── position_occupancy.rs
├── attendance_ingestion.rs
├── bulk_attendance_ingestion.rs
├── timesheet_validation.rs
├── leave_accrual.rs
├── concurrent_leave_approval.rs
├── roster_validation.rs
├── payroll_evidence_generation.rs
├── workforce_projection.rs
├── historical_reporting.rs
└── large_workforce_population.rs
```

Benchmarks shall measure latency, throughput, memory consumption, storage overhead and recovery behaviour.

### 133\. Performance engineering

```text
src/performance_engineering/
├── mod.rs
├── resource_requirements.rs
├── workforce_lookup_requirements.rs
├── attendance_ingestion_requirements.rs
├── historical_query_requirements.rs
├── bulk_operation_requirements.rs
├── roster_workload.rs
├── payroll_evidence_workload.rs
├── projection_workload.rs
├── backpressure_requirements.rs
└── performance_evidence.rs
```

The architecture shall support individual employers through organisations with millions of employment records, subject to demonstrated infrastructure capacity.

Large historical populations shall not require loading every employee or attendance event into memory.

### 134\. Independent verification

```text
src/verification/
├── mod.rs
├── invariant_verification.rs
├── employment_verification.rs
├── personnel_verification.rs
├── assignment_verification.rs
├── attendance_verification.rs
├── working_time_verification.rs
├── leave_verification.rs
├── compensation_verification.rs
├── benefits_verification.rs
├── payroll_evidence_verification.rs
├── separation_verification.rs
├── migration_verification.rs
├── recovery_verification.rs
└── independent_verification.rs
```

### 135\. Verification evidence

```text
verification/
├── requirements-matrix.md
├── invariants-matrix.md
├── ownership-matrix.md
├── integration-matrix.md
├── jurisdiction-matrix.md
├── privacy-matrix.md
├── security-matrix.md
├── failure-matrix.md
├── concurrency-matrix.md
├── migration-matrix.md
├── performance-matrix.md
└── readiness-assessment.md

evidence/
├── test-results/
├── conformance/
├── benchmarks/
├── security/
├── privacy/
├── recovery/
├── migration/
└── release/
```

Verification evidence shall identify the exact commit, configuration, backend and reproducible test environment.

### Part XLII — Mandatory Human Resources invariants

### 136\. Normative correctness contract

The following 100 invariants constitute the proposed minimum Human Resources correctness contract.

| ID     | Mandatory invariant                                                                                            |
| ------ | -------------------------------------------------------------------------------------------------------------- |
| HR-001 | Every operation belongs to an authorised organisational context.                                               |
| HR-002 | Book and organisation isolation is enforced.                                                                   |
| HR-003 | Worker identities remain stable.                                                                               |
| HR-004 | Employment identities remain stable.                                                                           |
| HR-005 | Worker identity and employment identity remain distinct.                                                       |
| HR-006 | Employment identity and authentication identity remain distinct.                                               |
| HR-007 | Employee numbers have explicit uniqueness scopes.                                                              |
| HR-008 | Personnel corrections preserve applicable provenance.                                                          |
| HR-009 | Employment revisions remain traceable.                                                                         |
| HR-010 | Historical employment terms remain resolvable.                                                                 |
| HR-011 | Employment classifications are extensible.                                                                     |
| HR-012 | Employment classification reflects applicable legal requirements.                                              |
| HR-013 | Employment commencement requires applicable authority.                                                         |
| HR-014 | Invalid employment lifecycle transitions are rejected.                                                         |
| HR-015 | Employment suspension remains distinct from termination.                                                       |
| HR-016 | Re-employment preserves applicable historical relationships.                                                   |
| HR-017 | Job definitions remain distinct from positions.                                                                |
| HR-018 | Position occupancy respects authorised capacity.                                                               |
| HR-019 | Departmental hierarchy is not duplicated.                                                                      |
| HR-020 | Employment assignments preserve validity intervals.                                                            |
| HR-021 | Workforce capacity cannot be double-counted.                                                                   |
| HR-022 | Recruitment requires applicable authorisation.                                                                 |
| HR-023 | Candidate records remain distinct from active employment records.                                              |
| HR-024 | Candidate selection uses legitimate job-relevant criteria.                                                     |
| HR-025 | Employment decisions require applicable human authority.                                                       |
| HR-026 | Appointment acceptance is distinguishable from appointment approval.                                           |
| HR-027 | Onboarding completion requires applicable evidence.                                                            |
| HR-028 | Probation expiry does not automatically establish dismissal.                                                   |
| HR-029 | Employment transfers preserve employment history.                                                              |
| HR-030 | Work authorisation requirements remain jurisdiction-aware.                                                     |
| HR-031 | Working time uses exact duration representations.                                                              |
| HR-032 | Working-time calculations preserve time-zone context.                                                          |
| HR-033 | Overnight shifts remain correctly attributable.                                                                |
| HR-034 | Attendance observations remain distinct from approved time.                                                    |
| HR-035 | Duplicate attendance events are detected.                                                                      |
| HR-036 | Attendance corrections preserve original evidence.                                                             |
| HR-037 | Timesheet approvals bind to applicable revisions.                                                              |
| HR-038 | Conflicting roster assignments are detected.                                                                   |
| HR-039 | Applicable working-time restrictions are enforced.                                                             |
| HR-040 | Overtime quantities remain distinct from monetary remuneration.                                                |
| HR-041 | Absence does not automatically establish misconduct.                                                           |
| HR-042 | Leave classifications are extensible.                                                                          |
| HR-043 | Leave quantities are not monetary amounts.                                                                     |
| HR-044 | Leave accrual preserves exact quantities.                                                                      |
| HR-045 | Leave entitlement movements remain traceable.                                                                  |
| HR-046 | Leave reservations cannot silently exceed applicable authority.                                                |
| HR-047 | Concurrent leave approvals preserve entitlement correctness.                                                   |
| HR-048 | Leave cancellation releases applicable reservations exactly once.                                              |
| HR-049 | Carry-forward quantities cannot be counted twice.                                                              |
| HR-050 | Expired leave remains historically traceable.                                                                  |
| HR-051 | Compensation terms preserve effective dates.                                                                   |
| HR-052 | Monetary amounts use authoritative exact representations.                                                      |
| HR-053 | Payroll remains authoritative for remuneration calculations.                                                   |
| HR-054 | Human Resources does not independently calculate net payroll.                                                  |
| HR-055 | Benefit eligibility remains distinct from monetary benefit calculations.                                       |
| HR-056 | Benefit enrolment uniqueness respects validity intervals.                                                      |
| HR-057 | Pension obligations remain within their designated authorities.                                                |
| HR-058 | Insurance calculations remain within Insurance.                                                                |
| HR-059 | Tax calculations are not duplicated.                                                                           |
| HR-060 | Payroll evidence binds to applicable employment revisions.                                                     |
| HR-061 | Costing remains authoritative for labour cost allocation.                                                      |
| HR-062 | Budgeting remains authoritative for approved workforce budgets.                                                |
| HR-063 | Accounting remains authoritative for financial recognition.                                                    |
| HR-064 | Ledger Core remains authoritative for financial posting integrity.                                             |
| HR-065 | Human Resources does not independently post journals.                                                          |
| HR-066 | Qualification evidence preserves provenance.                                                                   |
| HR-067 | Mandatory certification expiry is detectable.                                                                  |
| HR-068 | Training completion requires applicable evidence.                                                              |
| HR-069 | Performance measurements remain explainable.                                                                   |
| HR-070 | Performance ratings do not independently authorise adverse employment decisions.                               |
| HR-071 | Allegations remain distinct from established findings.                                                         |
| HR-072 | Grievance information receives applicable confidentiality protection.                                          |
| HR-073 | Disciplinary decisions require applicable procedural safeguards.                                               |
| HR-074 | Occupational health information remains appropriately restricted.                                              |
| HR-075 | Sensitive information is processed only for lawful and necessary purposes.                                     |
| HR-076 | Employee access does not imply unrestricted organisational access.                                             |
| HR-077 | Manager access remains limited to authorised scope.                                                            |
| HR-078 | Separation preserves historical employment records.                                                            |
| HR-079 | Outstanding employment obligations survive administrative closure.                                             |
| HR-080 | Equipment and access handover remain independently reconcilable.                                               |
| HR-081 | Duplicate operations are idempotent.                                                                           |
| HR-082 | Concurrent conflicting revisions are detected.                                                                 |
| HR-083 | Unknown operation outcomes remain distinguishable.                                                             |
| HR-084 | Recovery cannot duplicate leave movements.                                                                     |
| HR-085 | Recovery cannot duplicate employment changes.                                                                  |
| HR-086 | Recovery cannot duplicate financial commitments.                                                               |
| HR-087 | Offline operations respect applicable authority.                                                               |
| HR-088 | Synchronisation cannot silently overwrite confirmed employment history.                                        |
| HR-089 | Federated employers retain independent authority.                                                              |
| HR-090 | External employment evidence requires validation.                                                              |
| HR-091 | Projections remain reconstructable.                                                                            |
| HR-092 | Projection freshness remains observable.                                                                       |
| HR-093 | Queries cannot silently truncate authoritative workforce populations.                                          |
| HR-094 | Resource protection limits remain configurable.                                                                |
| HR-095 | Historical migration preserves original evidence.                                                              |
| HR-096 | Each authoritative business fact has one designated writer.                                                    |
| HR-097 | Generic statistical and actuarial models are not duplicated.                                                   |
| HR-098 | Adding jurisdictions does not require rewriting the employment engine.                                         |
| HR-099 | Adding employment classifications does not require rewriting the core engine.                                  |
| HR-100 | Employment correctness, financial correctness and privacy cannot be sacrificed for performance or convenience. |

### Part XLIII — Implementation roadmap

### 137\. Proposed implementation sequence

| Stage | Deliverable                                                   |
| ----- | ------------------------------------------------------------- |
| 1     | Complete repository governance and architectural discovery    |
| 2     | Audit existing Payroll benefits implementation                |
| 3     | Identify existing employment and employee record consumers    |
| 4     | Reconcile Payroll design ownership                            |
| 5     | Reconcile Departmental design ownership                       |
| 6     | Reconcile Identity and Contracts boundaries                   |
| 7     | Approve Human Resources normative contract                    |
| 8     | Register crate and foundational types                         |
| 9     | Implement workforce identity and registry                     |
| 10    | Implement employment aggregate                                |
| 11    | Implement effective-dated employment terms                    |
| 12    | Implement personnel administration                            |
| 13    | Implement job architecture                                    |
| 14    | Implement positions and grades                                |
| 15    | Implement employment assignments                              |
| 16    | Implement recruitment and appointment                         |
| 17    | Implement onboarding and probation                            |
| 18    | Implement working-time quantities                             |
| 19    | Implement attendance                                          |
| 20    | Implement timesheets                                          |
| 21    | Implement shifts and rostering                                |
| 22    | Implement overtime evidence                                   |
| 23    | Implement leave policies and entitlements                     |
| 24    | Implement leave movements and reservations                    |
| 25    | Implement concurrent leave approval                           |
| 26    | Reconcile existing leave accrual records                      |
| 27    | Implement compensation terms                                  |
| 28    | Implement benefit eligibility and enrolment                   |
| 29    | Reconcile existing benefit records                            |
| 30    | Implement Payroll evidence contracts                          |
| 31    | Integrate Accounting and Costing                              |
| 32    | Complete first end-to-end employment vertical slice           |
| 33    | Implement workforce planning                                  |
| 34    | Implement workforce mobility                                  |
| 35    | Implement international employment                            |
| 36    | Implement skills and qualifications                           |
| 37    | Implement learning and training                               |
| 38    | Implement performance management                              |
| 39    | Implement career development and succession                   |
| 40    | Implement employee relations                                  |
| 41    | Implement industrial relations                                |
| 42    | Implement grievance and disciplinary administration           |
| 43    | Implement workplace safety coordination                       |
| 44    | Implement employee wellbeing and accommodations               |
| 45    | Implement alternative workforce arrangements                  |
| 46    | Implement separation and retirement                           |
| 47    | Implement post-employment administration                      |
| 48    | Integrate Pensions and Insurance                              |
| 49    | Implement workforce economics                                 |
| 50    | Implement workforce budgeting and labour costing coordination |
| 51    | Implement actuarial integration                               |
| 52    | Implement workforce analytics and intelligence                |
| 53    | Implement jurisdiction and sector profiles                    |
| 54    | Verify offline operation                                      |
| 55    | Verify synchronisation conflicts                              |
| 56    | Verify concurrency                                            |
| 57    | Verify distributed and federated operation                    |
| 58    | Verify crash recovery                                         |
| 59    | Complete legacy migration                                     |
| 60    | Reconcile existing API compatibility                          |
| 61    | Integrate employee and manager interfaces                     |
| 62    | Complete cross-backend conformance                            |
| 63    | Complete security and privacy verification                    |
| 64    | Complete performance and scalability verification             |
| 65    | Complete per-file engineering documentation                   |
| 66    | Conduct independent D4 assessment                             |

Security, privacy, stable identities, transactional correctness and recovery shall be established from the first operational implementation rather than deferred to the final stages.

### 138\. First end-to-end vertical slice

The first implementation shall demonstrate an employee's complete operational and financial pathway.

* Register a worker under an authorised employer.

* Establish an approved employment relationship.

* Assign an authorised position and department.

* Record employment terms and compensation references.

* Complete applicable onboarding requirements.

* Record attendance and working time.

* Approve the applicable timesheet and overtime.

* Accrue and reconcile applicable leave entitlement.

* Establish applicable benefit eligibility.

* Generate revision-bound Payroll evidence.

* Obtain authoritative Payroll results.

* Obtain applicable Accounting and ledger commitment references.

* Display current workforce and recognised employment cost information.

* Demonstrate crash recovery without duplicate employment or financial effects.

### Part XLIV — D4 readiness assessment

### 139\. Proposed acceptance gates

### Human Resources D4 acceptance tracker

### 0/44

### 0%

Manual proposed acceptance checklist, not executed verification results.

Repository governance reconciled

Existing employee record consumers audited

Payroll ownership reconciled

Departmental ownership reconciled

Identity and Contracts boundaries reconciled

Normative contract approved

Safe Rust enforced

Stable employment identity verified

Book and organisation isolation verified

Employment lifecycle verified

Historical employment terms verified

Position occupancy verified

Recruitment and appointment verified

Onboarding verified

Working-time correctness verified

Attendance integrity verified

Timesheet approval verified

Roster constraints verified

Leave quantity correctness verified

Concurrent leave approval verified

Benefit enrolment verified

Compensation authority verified

Payroll evidence verified

Accounting integration verified

Ledger commitment references verified

Qualification and training verified

Performance administration verified

Employment case safeguards verified

Workplace privacy verified

Separation and retirement verified

Jurisdiction applicability verified

Actuarial integration verified

Offline authority verified

Synchronisation conflicts verified

Concurrency verified

Distributed operation verified

Federated authority verified

Crash recovery verified

Legacy migration verified

Cross-backend conformance verified

Security verification completed

Performance evidence completed

Per-file documentation completed

Independent D4 assessment approved

Copy checklistReset

### Part XLV — Final architectural boundaries

### 140\. What Human Resources must never duplicate

Human Resources shall not contain another:

* Ledger or financial journal engine.

* Accounting recognition engine.

* Payroll calculation engine.

* Pension valuation engine.

* Insurance pricing or claims engine.

* Tax calculation engine.

* General-purpose contract engine.

* Organisation ownership registry.

* Department hierarchy engine.

* Authentication identity registry.

* RBAC or ABAC engine.

* Cryptographic engine.

* Asset register.

* Inventory engine.

* Cost allocation engine.

* Budget calculation engine.

* Statistical or actuarial mathematics library.

* General-purpose workflow engine.

* Automation scheduler.

* Database engine.

* Distributed runtime.

* Document storage engine.

* General-purpose reporting engine.

### 141\. Final authority architecture

Human Resources

Employment, people, working time and workforce administration

Departmental

Organisational responsibility

Payroll

Remuneration calculations

Costing

Labour cost allocation

Budgeting

Workforce financial plans

Pensions

Pension obligations

Insurance

Insurance obligations

Accounting

Financial recognition and measurement

Ledger Core

Authoritative financial posting integrity

Conceptual authority relationships coordinated through approved application contracts, not direct Cargo dependencies.

### 142\. Repository verification status

| Verification activity                               | Status                                     |
| --------------------------------------------------- | ------------------------------------------ |
| Actual repository accessed                          | Completed                                  |
| Exact repository commit pinned                      | Completed                                  |
| All 343 business domain directory entries inspected | Completed                                  |
| Human Resources directory existence checked         | Confirmed absent                           |
| Existing Payroll source inventory identified        | Completed                                  |
| Payroll crate root inspected                        | Complete                                   |
| Payroll benefits source inspected                   | Partial — first 3,000 of 16,278 characters |
| Payroll accounting source inspected                 | Partial — first 3,000 of 26,235 characters |
| Existing Payroll design inspected                   | Partial                                    |
| Existing Departmental design inspected              | Partial                                    |
| Repository engineering constitution inspected       | Partial                                    |
| Complete employment consumer audit                  | Pending                                    |
| Complete Identity and Contracts reconciliation      | Pending                                    |
| Complete neighbouring design reconciliation         | Pending                                    |
| Complete architectural decision reconciliation      | Pending                                    |
| Proposed ownership changes approved                 | Not established                            |
| Implementation                                      | Not performed                              |
| Compilation and conformance testing                 | Not performed                              |
| D4 readiness                                        | Not established                            |
| Repository modification                             | Not performed                              |

A larger initial source retrieval exceeded the repository manager's output budget. I reduced the retrieval size and successfully inspected the relevant opening source sections. Therefore, this design is grounded in the actual repository inventory and inspected source, but it is not a complete repository-wide source audit.

### 143\. Final architectural recommendation

Vimbai should establish `domains/human_resources/` as a dedicated domain crate.

Its primary responsibility shall be:

The complete, secure, historically traceable and authoritative administration of employment relationships, personnel, workforce capacity, working time, employee development and employment-related operational obligations.

The existing Payroll benefits and leave implementation must be reconciled through an approved ownership migration rather than duplicated.

Departmental shall manage organisational subdivisions and departmental responsibilities. Human Resources shall manage people and their employment relationships. Payroll shall calculate remuneration. Accounting shall recognise financial effects. Ledger Core shall preserve financial integrity.

This separation will allow Vimbai to support a household employing one domestic worker, a small enterprise employing ten people, a manufacturing company employing thousands, or an international institution administering a geographically distributed workforce.

The same foundational Human Resources engine shall support new jurisdictions, employment arrangements, industries and workforce structures without fundamental architectural redesign.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md#L158). The repository master assigns employment evidence to Human Resources, while Payroll and Accounting own separate outcomes. The archived path count describes planned scope and is not reconciliation or execution evidence.

Reconciliation rule: An accepted offer, effective assignment, and observed worked-time record are distinct. Preserve the employment edition and original time evidence across later approved corrections. See [D](HUMAN-RESOURCES-ACCEPTANCE-153.md#d) (NotRun).

File-specific proposed acceptance (NotRun): Synthetic worker W has assignment A1 and seven hours observed under A1; later an independently approved correction references A1 but adds one hour after payroll cutoff. The original approved cut remains seven hours and a linked correction record is separate; no pay or access is created.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns workforce assignments and approved time.

## Does not own

This file does not own identity authentication, access grants, external payments or authoritative posting.

## Invariants

Revision 59 source observation at 2187ba166dcc (blob afe9af5a30a4f8db4cbcd383129e4b8860ff9401): The directory has a master design, not an implemented crate, and the master explicitly says Payroll consumes revision-bound HR evidence.

Proposed qualified behavior: Keep approved time, terms, benefits and department assignment cut immutable; planned HR records cannot authorize or claim posting, payment or identity grants.

Revision 38 source observation at 2187ba166dcc (blob afe9af5a30a4f8db4cbcd383129e4b8860ff9401): Dedicated directory is design-only; leave records live in Payroll benefits.
Proposed protected behavior: Freeze effective assignment, policy and period at approval; emit evidence ID, not wages, access or posting.

## Integration

```text
authorized workforce and department evidence
   ↓
scoped administration and qualification
   ↓
Payroll, Costing and Accounting consumers
```

## Scalability

No semantic limit is imposed on eligible personnel, departments or revisions. Use explicit memory and work budgets.

## Determinism

Freeze effective and recorded cuts, units, source versions and stable ordering.

## Resource safety

Use bounded native Safe Rust concurrency and no external waits under write locks.

## Errors

Distinguish unknown effect, stale revision, conflicting operation key, incomplete evidence and refusal.

## Serialization

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Versioned scoped IDs and effective/revision cuts. Preserve exact decimal strings with their currency or time unit, and explicit missing and withheld states where applicable.

## Testing

Proposed acceptance IDs WFX01, WFX06, WFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs WF01, WF02, WF03, WF04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---




---

### Revision 38: approved workforce evidence

**Identity and time.** Scope is tenant, Book and employer. Worker is an opaque domain identifier distinct from Identity principal. AssignmentVersion carries department, optional position, half-open effective interval, immutable source revision and supersession link. Check same-scope references at one cut; allow one primary assignment at any instant. Secondary allocations require explicit weights and cannot double-charge time. HR owns assignment evidence, not grants. A TimeSubmission carries original operation key, worker, assignment revision, start/end instants, local timezone context, exact duration, and evidence refs. Reject reversed or ambiguous intervals and overlapping payable time before approval. Distinguish elapsed quantity from policy-qualified payable quantity; no assumed working-day conversion.

**Leave and posting.** Compute exact balance as opening plus approved accruals less approved use plus linked adjustments. Treat missing or malformed opening as incomplete, not zero. Use a declared time unit and policy-specific conversion; no intermediate rounding. Negative availability is disallowed unless an explicit approved plan rule permits and bounds it. Offline submission remains draft. Approve only with current scoped permission and matching source revisions; atomically commit projected balance, movement and receipt against expected version. Same key and digest returns original authorized receipt, changed bytes conflict, lost response is Unknown until original receipt lookup. Do not hold locks across external waits.

**Handoff and migration.** Payroll consumes an approved immutable cut and selects pay rules; corrections after close create linked adjustments. Accounting interprets ledger effects and durable receipt proves posting. Payment is separate external evidence. Preserve prior source records and aliases; only migrate qualification after full history and opening evidence readback. Scope-restricted workforce IDs and documents never accompany public cost summaries. Qualify concurrency and isolated restore before writer activation. WF01–WF04 and WF10–WF11 are design tests, not runtime evidence.


#### Revision 84: Recruitment-to-employment evidence and scoped offboarding

**Status:** planned; HD84 acceptance cases NotRun. Human Resources has design documents, not a compiled crate at this pin.

- Separate recruitment, published opportunity, candidate application, restricted evidence, qualified human decision, exact offer acceptance, employment and subsequent onboarding. No automatic hiring or rejection. Selection uses authorized job-related criteria with explicit incomplete evidence and accountable human decisions. Purpose and audience apply to all access and export; a withdrawn candidate cannot be processed for that purpose unless a separately documented ground applies, and a retention hold is not disclosure authority.
- Bind applicant/employer scope, original operation identity, offer digest, current responsible authorization, exact assignment and effective date. A revision changing pay cannot reuse older acceptance. Commit durable employment creation and outcome together under qualified backend; equivalent retry reuses outcome, changed meaning conflicts, uncertainty queries original identity. Human Resources must not issue identities, grants or payroll. Track equipment return, access revocation, final payroll and employment end as separate authoritative receipts.
- Workload partitions conserve the approved whole: 60/40 across two departments does not count one worker or hour twice. Use exact data and effective cuts to transfer assignments. Migration verifies worker, employer and department relations even if counts and totals agree. Preserve old receipts/versions and do not reacquire access when restoring archives. Implement typed privacy-aware readers and scoped fixture verification before new writes.

### Rev153: Human Resources file-level implementation readiness

The pinned map contains 1,692 planned Rust paths. This overlay adds the remaining 1,536 colocated implementation contracts. [Acceptance and authority migration](HUMAN-RESOURCES-ACCEPTANCE-153.md) keeps employment, time, benefits, payroll, Accounting and access effects distinct. The crate remains design-only. No source or workflow changed; all new acceptance is NotRun.
