**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Actuarial Mathematics Infrastructure

### ACTUARIAL-DESIGN.md

Comprehensive architectural and engineering specification for `common/actuarial/`

The `vimbai_actuarial` crate shall become Vimbai's authoritative common foundation for actuarial mathematics, mortality, longevity, survival, insurance mathematics, pension mathematics, demographic projections, life-contingent financial calculations and the mathematical evaluation of uncertain future financial obligations.

It shall support individuals, households, communities, businesses, insurance companies, pension funds, governments, social security systems and international organisations.

It must operate independently of any particular currency, jurisdiction, insurance provider, pension scheme, accounting framework or deployment environment.

The crate shall remain offline-first, sovereign, deterministic under declared execution conditions, independently verifiable, resource-aware, extensible and implemented using Safe Rust.

Actuarial shall own actuarial mathematical models. It shall not become another accounting engine, insurance administration system, pension administration system, statistical engine, valuation engine or ledger.

### 1\. Repository verification

I have reread the actual Vimbai repository through the Repository Manager.

| Property                | Specification                            |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Verified commit         | ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3 |
| Proposed directory      | rust/crates/common/actuarial/            |
| Proposed package        | vimbai_actuarial                         |
| Proposed document       | ACTUARIAL-DESIGN.md                      |
| Architecture layer      | Common foundation                        |
| Language                | Safe Rust                                |
| Target design readiness | D4                                       |
| Implementation status   | Proposed                                 |

### 1.1 Existing common foundation structure

The following directory structure is verified against the repository.

```text
rust/crates/common/
├── Cargo.toml
├── calendar/
│   └── CALENDAR-DESIGN.md
├── classification/
│   └── CLASSIFICATION-DESIGN.md
├── commodities/
│   └── COMMODITIES-DESIGN.md
├── currency/
│   └── CURRENCY-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
├── financial_math/
│   └── FINANCIAL-MATH-DESIGN.md
├── jurisdiction/
│   └── JURISDICTION-DESIGN.md
├── market_data/
│   └── MARKET-DATA-DESIGN.md
├── standards/
│   └── STANDARDS-DESIGN.md
├── units/
│   └── UNITS-DESIGN.md
├── valuation/
│   └── VALUATION-DESIGN.md
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
└── tests/
    └── secret.rs
```

### Verified findings

* Eleven of the fifteen previously discussed common foundation design documents are present.

* The Financial Mathematics design document is present.

* The `common/actuarial/` directory does not yet exist at the inspected commit.

* The eleven specialist common directories currently contain design documents rather than independent Rust implementations.

* Statistics remains a proposed common foundation.

* Actuarial must be coordinated with Financial Mathematics, Statistics, Valuation and Calendar to prevent competing implementations of the same mathematical operations.

[Verified repository directory at the pinned commit](https://github.com/Benwellonedge28/Vimbai/tree/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/common).

### 1.2 Existing actuarial-related implementations

The repository already contains pension accounting, employee benefit administration, insurance claims processing and supporting mathematical functionality.

The following files were identified through recursive inspection of the existing calculation and domain directories.

```text
rust/crates/
├── common/
│   └── src/
│       ├── money.rs
│       ├── normal.rs
│       ├── numbers.rs
│       └── dates.rs
│
├── calculations/
│   ├── equity_payroll/
│   │   └── src/
│   │       └── pension.rs
│   ├── group_accounting/
│   │   └── src/
│   │       └── pension.rs
│   └── ifrs/
│       └── src/
│           └── provisions.rs
│
├── domains/
│   ├── payroll/
│   │   └── src/
│   │       └── benefits.rs
│   ├── finance/
│   │   └── src/
│   │       └── insurance_claims.rs
│   └── receivables/
│       └── src/
│           └── provision.rs
│
└── kernel/
    └── ledger-core/
        └── src/
            ├── lib.rs
            ├── analytics.rs
            ├── double_entry.rs
            ├── hash_chain.rs
            └── reversal.rs
```

### 1.3 Verified existing implementation weaknesses

| Existing component        | Observed behaviour                                                | Required improvement                                                              |
| ------------------------- | ----------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| Equity Payroll pension    | Uses f64 for monetary calculations                                | Authoritative Money integration                                                   |
| Group Accounting pension  | Contains a separate pension roll-forward implementation           | Consolidate shared arithmetic                                                     |
| Equity Payroll pension    | Actual investment return of zero is replaced with expected return | Distinguish missing data from valid zero                                          |
| Group Accounting pension  | Documents the same zero-return substitution                       | Remove unsafe default semantics                                                   |
| Equity Payroll pension    | Rounds results to two decimal places                              | Explicit precision and rounding policies                                          |
| Equity Payroll pension    | Receives actuarial gains and losses as supplied amounts           | Integrate independently calculated actuarial results                              |
| Payroll benefits          | Five hardcoded benefit plan types                                 | Extensible benefit definitions in the owning domain                               |
| Payroll benefits          | Four hardcoded leave types                                        | Extensible leave definitions in the owning domain                                 |
| Payroll benefits          | Invalid monetary formatting can produce zero                      | Explicit validation failures                                                      |
| Finance insurance claims  | Fixed retrieval limit of 500 records                              | Pagination in the owning service                                                  |
| Finance insurance claims  | Basic settlement arithmetic                                       | Preserve administration while introducing appropriate actuarial models separately |
| Common normal mathematics | Combines normal-distribution functions and Black-Scholes pricing  | Reconcile Statistics and Valuation ownership                                      |
| IFRS provisions           | Missing probability flag defaults to probable                     | Require authoritative recognition evidence in Accounting                          |

These weaknesses must be addressed by the components that own them. They must not all be moved into Actuarial.

The inspected pension implementations perform accounting roll-forward calculations. They do not, by themselves, constitute comprehensive actuarial engines.

### 1.4 Repository evidence

The following source files were inspected at the pinned commit:

* [Equity Payroll pension calculations](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/calculations/equity_payroll/src/pension.rs)

* [Group Accounting pension calculations](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/calculations/group_accounting/src/pension.rs)

* [Payroll benefits administration](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/domains/payroll/src/benefits.rs)

* [Insurance claims processing](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/domains/finance/src/insurance_claims.rs)

* [Shared normal-distribution mathematics](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/common/src/normal.rs)

* [IFRS provisions](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/calculations/ifrs/src/provisions.rs)

* [Ledger Core public interface](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/rust/crates/kernel/ledger-core/src/lib.rs)

* [Repository engineering constitution](https://github.com/Benwellonedge28/Vimbai/blob/ec730a4c8d21ddf31b37d5c4dc56fb8381c213f3/AGENTS.md)

### 2\. Institutional purpose

Actuarial shall provide reusable mathematical infrastructure for calculating financial consequences associated with uncertain events, particularly those involving human lives, insurance exposures, future benefits and long-duration obligations.

The foundation shall support:

| Area                | Actuarial capabilities                                      |
| ------------------- | ----------------------------------------------------------- |
| Life insurance      | Mortality-contingent benefits and premiums                  |
| General insurance   | Claim frequency, severity and aggregate losses              |
| Health insurance    | Morbidity, utilisation and medical cost projections         |
| Pensions            | Retirement benefits and future obligations                  |
| Social security     | Population and contribution projections                     |
| Employee benefits   | Long-term benefit obligations                               |
| Reinsurance         | Retained and transferred loss calculations                  |
| Annuities           | Life-contingent payments                                    |
| Disability          | Incidence, recovery and benefit duration                    |
| Demography          | Population transitions and longevity                        |
| Public finance      | Long-term social expenditure projections                    |
| Agriculture         | Insurance exposure and loss modelling                       |
| Microinsurance      | Small-scale insurance mathematics                           |
| Cooperative finance | Mutual benefit and risk-pooling calculations                |
| Takaful             | Mathematical support for cooperative insurance arrangements |
| Future arrangements | Extensible actuarial models                                 |

The crate shall not assume that every actuarial calculation belongs to a commercial insurance company.

### 3\. Fundamental engineering objectives

| Objective             | Mandatory requirement                                 |
| --------------------- | ----------------------------------------------------- |
| Correctness           | Independently verified actuarial mathematics          |
| Universality          | Support diverse populations and economic arrangements |
| Monetary integrity    | Reuse authoritative Money                             |
| Statistical integrity | Reuse Statistics                                      |
| Financial integrity   | Reuse Financial Mathematics                           |
| Determinism           | Reproducible execution under declared conditions      |
| Transparency          | Explainable assumptions and results                   |
| Historical integrity  | Immutable model and assumption versions               |
| Extensibility         | New models without rewriting unrelated components     |
| Privacy               | Minimise sensitive personal information               |
| Fairness              | Explicit, reviewable segmentation and assumptions     |
| Offline-first         | No mandatory network dependency                       |
| Sovereignty           | No mandatory external actuarial provider              |
| Scalability           | Individual to national population calculations        |
| Resilience            | Controlled failure and recovery                       |
| Portability           | Mobile, desktop and server execution                  |
| Security              | Validated inputs and resource-aware processing        |
| Safety                | Safe Rust                                             |
| Longevity             | Preserve historical calculation semantics             |

### 4\. Authoritative responsibility boundaries

### 4.1 Component ownership

| Responsibility                         | Authoritative component                     |
| -------------------------------------- | ------------------------------------------- |
| Monetary representation                | Existing vimbai_common::Money               |
| Currency definitions                   | Currency                                    |
| Financial arithmetic                   | Financial Mathematics                       |
| Probability distributions              | Statistics                                  |
| Statistical estimation algorithms      | Statistics                                  |
| Generic random sampling                | Statistics or approved numerical foundation |
| Mortality models                       | Actuarial                                   |
| Longevity models                       | Actuarial                                   |
| Life tables                            | Actuarial                                   |
| Survival-contingent financial models   | Actuarial                                   |
| Insurance loss models                  | Actuarial                                   |
| Actuarial premium calculations         | Actuarial                                   |
| Actuarial reserve estimates            | Actuarial                                   |
| Pension obligation models              | Actuarial                                   |
| Demographic actuarial projections      | Actuarial                                   |
| Insurance policy administration        | Insurance domain                            |
| Claims administration                  | Insurance or existing owning domain         |
| Pension scheme administration          | Pensions domain                             |
| Employee enrolment                     | Payroll                                     |
| Contractual rights and obligations     | Contracts                                   |
| Market observations                    | Market Data                                 |
| Economic valuation methodology         | Valuation                                   |
| Enterprise risk management             | Risk                                        |
| Regulatory requirements metadata       | Standards                                   |
| Jurisdiction identity                  | Jurisdiction                                |
| Accounting recognition and disclosures | Accounting                                  |
| Authoritative journal validation       | Ledger Core                                 |
| Persistence and recovery               | Storage and runtime                         |
| Access control                         | Security                                    |

### 4.2 Dependency architecture

Money primitives

Currency

Calendar

Statistics

Financial Mathematics

Units

### vimbai_actuarial

Mortality

Survival

Longevity

Morbidity

Life contingencies

Insurance losses

Premium models

Reserving

Pension models

Demography

Reinsurance

Actuarial projections

Insurance

Pensions

Payroll

Valuation

Risk

Accounting

Government finance

Social protection

Application orchestration

Authorised financial decisions and recording through existing ledger infrastructure

Actuarial must not depend on Accounting, Payroll, Insurance administration, Pension administration or Ledger Core.

Market Data and other external observations should ordinarily be supplied as immutable input snapshots rather than fetched directly during mathematical execution.

The final dependency graph must be acyclic.

### 5\. Comprehensive proposed directory structure

All files below are proposed additions. The existing repository structure remains preserved.

```text
rust/crates/common/actuarial/
│
├── Cargo.toml
├── README.md
├── ACTUARIAL-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── actuarial_calculation.rs
│   │   ├── actuarial_request.rs
│   │   ├── actuarial_result.rs
│   │   ├── actuarial_context.rs
│   │   ├── actuarial_method.rs
│   │   ├── actuarial_status.rs
│   │   ├── actuarial_capabilities.rs
│   │   ├── actuarial_constraints.rs
│   │   └── actuarial_limitations.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── model_id.rs
│   │   ├── model_version.rs
│   │   ├── assumption_id.rs
│   │   ├── assumption_version.rs
│   │   ├── table_id.rs
│   │   ├── table_version.rs
│   │   ├── cohort_id.rs
│   │   ├── scenario_id.rs
│   │   ├── projection_id.rs
│   │   └── evidence_reference.rs
│   │
│   ├── primitives/
│   │   ├── mod.rs
│   │   ├── age.rs
│   │   ├── attained_age.rs
│   │   ├── entry_age.rs
│   │   ├── duration.rs
│   │   ├── exposure.rs
│   │   ├── life_count.rs
│   │   ├── event_count.rs
│   │   ├── probability_reference.rs
│   │   ├── hazard_rate.rs
│   │   ├── transition_rate.rs
│   │   ├── benefit_amount.rs
│   │   ├── actuarial_factor.rs
│   │   └── actuarial_period.rs
│   │
│   ├── assumptions/
│   │   ├── mod.rs
│   │   ├── assumption_set.rs
│   │   ├── assumption_definition.rs
│   │   ├── assumption_basis.rs
│   │   ├── assumption_snapshot.rs
│   │   ├── assumption_versioning.rs
│   │   ├── assumption_dependencies.rs
│   │   ├── assumption_override.rs
│   │   ├── assumption_selection.rs
│   │   ├── assumption_validation.rs
│   │   ├── assumption_uncertainty.rs
│   │   ├── assumption_comparison.rs
│   │   │
│   │   ├── demographic/
│   │   │   ├── mod.rs
│   │   │   ├── mortality.rs
│   │   │   ├── longevity.rs
│   │   │   ├── fertility.rs
│   │   │   ├── migration.rs
│   │   │   ├── retirement.rs
│   │   │   ├── disability.rs
│   │   │   ├── recovery.rs
│   │   │   ├── withdrawal.rs
│   │   │   └── dependants.rs
│   │   │
│   │   ├── economic/
│   │   │   ├── mod.rs
│   │   │   ├── discount_rate.rs
│   │   │   ├── inflation.rs
│   │   │   ├── salary_growth.rs
│   │   │   ├── benefit_indexation.rs
│   │   │   ├── medical_inflation.rs
│   │   │   ├── investment_return.rs
│   │   │   └── expense_growth.rs
│   │   │
│   │   └── behavioural/
│   │       ├── mod.rs
│   │       ├── lapse.rs
│   │       ├── surrender.rs
│   │       ├── renewal.rs
│   │       ├── contribution.rs
│   │       ├── benefit_option.rs
│   │       └── policyholder_behaviour.rs
│   │
│   ├── population/
│   │   ├── mod.rs
│   │   ├── population_definition.rs
│   │   ├── population_snapshot.rs
│   │   ├── cohort.rs
│   │   ├── cohort_definition.rs
│   │   ├── cohort_membership.rs
│   │   ├── cohort_aggregation.rs
│   │   ├── age_distribution.rs
│   │   ├── exposure_distribution.rs
│   │   ├── population_weights.rs
│   │   ├── segmentation.rs
│   │   ├── representativeness.rs
│   │   └── population_validation.rs
│   │
│   ├── life_tables/
│   │   ├── mod.rs
│   │   ├── life_table.rs
│   │   ├── life_table_row.rs
│   │   ├── life_table_metadata.rs
│   │   ├── life_table_basis.rs
│   │   ├── period_life_table.rs
│   │   ├── cohort_life_table.rs
│   │   ├── select_life_table.rs
│   │   ├── ultimate_life_table.rs
│   │   ├── select_ultimate_table.rs
│   │   ├── abridged_life_table.rs
│   │   ├── complete_life_table.rs
│   │   ├── multiple_decrement_table.rs
│   │   ├── table_lookup.rs
│   │   ├── table_interpolation.rs
│   │   ├── table_extrapolation.rs
│   │   ├── table_conversion.rs
│   │   ├── table_comparison.rs
│   │   ├── terminal_age_policy.rs
│   │   └── table_validation.rs
│   │
│   ├── mortality/
│   │   ├── mod.rs
│   │   ├── mortality_rate.rs
│   │   ├── death_probability.rs
│   │   ├── central_death_rate.rs
│   │   ├── force_of_mortality.rs
│   │   ├── mortality_exposure.rs
│   │   ├── expected_deaths.rs
│   │   ├── mortality_ratio.rs
│   │   ├── mortality_adjustment.rs
│   │   ├── excess_mortality.rs
│   │   ├── cause_specific_mortality.rs
│   │   ├── mortality_improvement.rs
│   │   ├── mortality_projection.rs
│   │   ├── mortality_graduation.rs
│   │   ├── mortality_validation.rs
│   │   │
│   │   └── models/
│   │       ├── mod.rs
│   │       ├── gompertz.rs
│   │       ├── makeham.rs
│   │       ├── gompertz_makeham.rs
│   │       ├── heligman_pollard.rs
│   │       ├── lee_carter.rs
│   │       ├── cairns_blake_dowd.rs
│   │       ├── age_period_cohort.rs
│   │       └── custom_mortality_model.rs
│   │
│   ├── survival/
│   │   ├── mod.rs
│   │   ├── survival_probability.rs
│   │   ├── survival_function.rs
│   │   ├── conditional_survival.rs
│   │   ├── deferred_survival.rs
│   │   ├── cumulative_hazard.rs
│   │   ├── survival_curve.rs
│   │   ├── survival_quantile.rs
│   │   ├── survival_expectation.rs
│   │   ├── fractional_age.rs
│   │   ├── uniform_deaths.rs
│   │   ├── constant_force.rs
│   │   ├── censoring_reference.rs
│   │   ├── competing_risks.rs
│   │   └── survival_validation.rs
│   │
│   ├── longevity/
│   │   ├── mod.rs
│   │   ├── life_expectancy.rs
│   │   ├── remaining_lifetime.rs
│   │   ├── complete_expectation.rs
│   │   ├── curtate_expectation.rs
│   │   ├── lifetime_distribution.rs
│   │   ├── longevity_improvement.rs
│   │   ├── longevity_projection.rs
│   │   ├── longevity_scenario.rs
│   │   ├── longevity_stress.rs
│   │   └── longevity_validation.rs
│   │
│   ├── morbidity/
│   │   ├── mod.rs
│   │   ├── morbidity_rate.rs
│   │   ├── incidence.rs
│   │   ├── prevalence.rs
│   │   ├── recovery_rate.rs
│   │   ├── recurrence_rate.rs
│   │   ├── disability_probability.rs
│   │   ├── disability_duration.rs
│   │   ├── hospitalisation.rs
│   │   ├── healthcare_utilisation.rs
│   │   ├── medical_cost_projection.rs
│   │   └── morbidity_validation.rs
│   │
│   ├── transitions/
│   │   ├── mod.rs
│   │   ├── actuarial_state.rs
│   │   ├── state_definition.rs
│   │   ├── transition_definition.rs
│   │   ├── transition_probability.rs
│   │   ├── transition_matrix.rs
│   │   ├── transition_intensity.rs
│   │   ├── absorbing_state.rs
│   │   ├── state_occupancy.rs
│   │   ├── multiple_decrement.rs
│   │   ├── multiple_increment.rs
│   │   ├── markov_reference.rs
│   │   ├── semi_markov_reference.rs
│   │   ├── competing_transition.rs
│   │   ├── transition_projection.rs
│   │   └── transition_validation.rs
│   │
│   ├── life_contingencies/
│   │   ├── mod.rs
│   │   ├── contingent_payment.rs
│   │   ├── contingent_cash_flow.rs
│   │   ├── expected_payment.rs
│   │   ├── actuarial_present_value.rs
│   │   ├── actuarial_accumulated_value.rs
│   │   ├── payment_probability.rs
│   │   ├── survival_contingency.rs
│   │   ├── death_contingency.rs
│   │   ├── disability_contingency.rs
│   │   ├── deferred_contingency.rs
│   │   ├── joint_life.rs
│   │   ├── last_survivor.rs
│   │   ├── multiple_life.rs
│   │   ├── dependent_lives.rs
│   │   └── contingency_validation.rs
│   │
│   ├── commutation/
│   │   ├── mod.rs
│   │   ├── commutation_table.rs
│   │   ├── commutation_basis.rs
│   │   ├── dx.rs
│   │   ├── nx.rs
│   │   ├── sx.rs
│   │   ├── cx.rs
│   │   ├── mx.rs
│   │   ├── rx.rs
│   │   └── commutation_validation.rs
│   │
│   ├── annuities/
│   │   ├── mod.rs
│   │   ├── life_annuity.rs
│   │   ├── temporary_life_annuity.rs
│   │   ├── whole_life_annuity.rs
│   │   ├── deferred_life_annuity.rs
│   │   ├── joint_life_annuity.rs
│   │   ├── survivor_annuity.rs
│   │   ├── guaranteed_period_annuity.rs
│   │   ├── increasing_annuity.rs
│   │   ├── indexed_annuity.rs
│   │   ├── disability_annuity.rs
│   │   ├── contingent_annuity_due.rs
│   │   ├── contingent_annuity_immediate.rs
│   │   ├── annuity_factor.rs
│   │   └── annuity_validation.rs
│   │
│   ├── insurance_math/
│   │   ├── mod.rs
│   │   ├── insurance_exposure.rs
│   │   ├── coverage_reference.rs
│   │   ├── insured_event.rs
│   │   ├── benefit_trigger.rs
│   │   ├── expected_benefit.rs
│   │   │
│   │   ├── life/
│   │   │   ├── mod.rs
│   │   │   ├── term_assurance.rs
│   │   │   ├── whole_life_assurance.rs
│   │   │   ├── endowment_assurance.rs
│   │   │   ├── pure_endowment.rs
│   │   │   ├── deferred_assurance.rs
│   │   │   ├── increasing_assurance.rs
│   │   │   ├── decreasing_assurance.rs
│   │   │   ├── joint_life_assurance.rs
│   │   │   └── life_benefit_projection.rs
│   │   │
│   │   ├── general/
│   │   │   ├── mod.rs
│   │   │   ├── property_exposure.rs
│   │   │   ├── casualty_exposure.rs
│   │   │   ├── motor_exposure.rs
│   │   │   ├── marine_exposure.rs
│   │   │   ├── aviation_exposure.rs
│   │   │   ├── liability_exposure.rs
│   │   │   ├── agricultural_exposure.rs
│   │   │   ├── catastrophe_exposure.rs
│   │   │   └── business_interruption.rs
│   │   │
│   │   ├── health/
│   │   │   ├── mod.rs
│   │   │   ├── medical_benefits.rs
│   │   │   ├── hospital_benefits.rs
│   │   │   ├── disability_benefits.rs
│   │   │   ├── critical_illness.rs
│   │   │   ├── long_term_care.rs
│   │   │   └── health_cost_projection.rs
│   │   │
│   │   └── cooperative/
│   │       ├── mod.rs
│   │       ├── mutual_risk_pool.rs
│   │       ├── takaful_contribution.rs
│   │       ├── participant_fund_projection.rs
│   │       ├── surplus_arithmetic.rs
│   │       └── deficit_projection.rs
│   │
│   ├── loss_models/
│   │   ├── mod.rs
│   │   ├── loss_definition.rs
│   │   ├── loss_exposure.rs
│   │   ├── loss_distribution.rs
│   │   ├── expected_loss.rs
│   │   ├── aggregate_loss.rs
│   │   ├── retained_loss.rs
│   │   ├── transferred_loss.rs
│   │   │
│   │   ├── frequency/
│   │   │   ├── mod.rs
│   │   │   ├── claim_frequency.rs
│   │   │   ├── poisson_reference.rs
│   │   │   ├── binomial_reference.rs
│   │   │   ├── negative_binomial_reference.rs
│   │   │   └── frequency_calibration.rs
│   │   │
│   │   ├── severity/
│   │   │   ├── mod.rs
│   │   │   ├── claim_severity.rs
│   │   │   ├── gamma_reference.rs
│   │   │   ├── lognormal_reference.rs
│   │   │   ├── pareto_reference.rs
│   │   │   ├── weibull_reference.rs
│   │   │   ├── heavy_tail_reference.rs
│   │   │   └── severity_calibration.rs
│   │   │
│   │   └── aggregate/
│   │       ├── mod.rs
│   │       ├── compound_loss.rs
│   │       ├── collective_risk_model.rs
│   │       ├── individual_risk_model.rs
│   │       ├── panjer_recursion.rs
│   │       ├── convolution_reference.rs
│   │       ├── dependency_reference.rs
│   │       └── aggregate_loss_validation.rs
│   │
│   ├── coverage_math/
│   │   ├── mod.rs
│   │   ├── deductible_effect.rs
│   │   ├── policy_limit_effect.rs
│   │   ├── coinsurance_effect.rs
│   │   ├── copayment_effect.rs
│   │   ├── attachment_point.rs
│   │   ├── coverage_layer.rs
│   │   ├── excess_loss.rs
│   │   ├── aggregate_limit.rs
│   │   ├── waiting_period.rs
│   │   └── coverage_validation.rs
│   │
│   ├── premiums/
│   │   ├── mod.rs
│   │   ├── premium_basis.rs
│   │   ├── net_premium.rs
│   │   ├── gross_premium.rs
│   │   ├── single_premium.rs
│   │   ├── recurring_premium.rs
│   │   ├── level_premium.rs
│   │   ├── risk_premium.rs
│   │   ├── expense_loading.rs
│   │   ├── contingency_loading.rs
│   │   ├── profit_loading.rs
│   │   ├── premium_equivalence.rs
│   │   ├── premium_solver.rs
│   │   ├── premium_sensitivity.rs
│   │   └── premium_validation.rs
│   │
│   ├── reserves/
│   │   ├── mod.rs
│   │   ├── reserve_basis.rs
│   │   ├── reserve_context.rs
│   │   ├── reserve_estimate.rs
│   │   ├── prospective_reserve.rs
│   │   ├── retrospective_reserve.rs
│   │   ├── net_premium_reserve.rs
│   │   ├── gross_premium_reserve.rs
│   │   ├── best_estimate_cash_flows.rs
│   │   ├── reserve_uncertainty.rs
│   │   ├── reserve_sensitivity.rs
│   │   ├── reserve_reconciliation.rs
│   │   └── reserve_validation.rs
│   │
│   ├── claims_development/
│   │   ├── mod.rs
│   │   ├── claims_triangle.rs
│   │   ├── triangle_cell.rs
│   │   ├── accident_period.rs
│   │   ├── development_period.rs
│   │   ├── reporting_period.rs
│   │   ├── incremental_triangle.rs
│   │   ├── cumulative_triangle.rs
│   │   ├── development_factor.rs
│   │   ├── ultimate_loss.rs
│   │   ├── reported_loss.rs
│   │   ├── paid_loss.rs
│   │   ├── outstanding_loss.rs
│   │   ├── ibnr.rs
│   │   ├── ibner.rs
│   │   ├── tail_factor.rs
│   │   ├── claims_inflation.rs
│   │   ├── claims_validation.rs
│   │   │
│   │   └── methods/
│   │       ├── mod.rs
│   │       ├── chain_ladder.rs
│   │       ├── bornhuetter_ferguson.rs
│   │       ├── cape_cod.rs
│   │       ├── expected_loss_ratio.rs
│   │       ├── mack_chain_ladder.rs
│   │       ├── bootstrap_reserving.rs
│   │       ├── frequency_severity.rs
│   │       └── stochastic_reserving.rs
│   │
│   ├── credibility/
│   │   ├── mod.rs
│   │   ├── credibility_weight.rs
│   │   ├── full_credibility.rs
│   │   ├── partial_credibility.rs
│   │   ├── limited_fluctuation.rs
│   │   ├── buhlmann.rs
│   │   ├── buhlmann_straub.rs
│   │   ├── empirical_bayes_reference.rs
│   │   ├── experience_weighting.rs
│   │   └── credibility_validation.rs
│   │
│   ├── reinsurance/
│   │   ├── mod.rs
│   │   ├── reinsurance_terms_reference.rs
│   │   ├── retained_risk.rs
│   │   ├── ceded_risk.rs
│   │   ├── quota_share.rs
│   │   ├── surplus_share.rs
│   │   ├── excess_of_loss.rs
│   │   ├── aggregate_excess.rs
│   │   ├── stop_loss.rs
│   │   ├── catastrophe_layer.rs
│   │   ├── reinstatement_arithmetic.rs
│   │   ├── expected_recovery.rs
│   │   ├── retained_loss_distribution.rs
│   │   └── reinsurance_validation.rs
│   │
│   ├── pensions/
│   │   ├── mod.rs
│   │   ├── pension_basis.rs
│   │   ├── pension_projection.rs
│   │   ├── pension_obligation.rs
│   │   ├── pension_cash_flow.rs
│   │   ├── pension_factor.rs
│   │   │
│   │   ├── benefits/
│   │   │   ├── mod.rs
│   │   │   ├── defined_benefit.rs
│   │   │   ├── defined_contribution_projection.rs
│   │   │   ├── career_average_benefit.rs
│   │   │   ├── final_salary_benefit.rs
│   │   │   ├── flat_rate_benefit.rs
│   │   │   ├── hybrid_benefit.rs
│   │   │   ├── cash_balance_benefit.rs
│   │   │   ├── survivor_benefit.rs
│   │   │   ├── disability_benefit.rs
│   │   │   ├── lump_sum_benefit.rs
│   │   │   └── indexed_benefit.rs
│   │   │
│   │   ├── service/
│   │   │   ├── mod.rs
│   │   │   ├── credited_service.rs
│   │   │   ├── service_projection.rs
│   │   │   ├── salary_projection.rs
│   │   │   ├── benefit_accrual.rs
│   │   │   ├── vesting_probability.rs
│   │   │   ├── retirement_probability.rs
│   │   │   └── withdrawal_probability.rs
│   │   │
│   │   ├── cost_methods/
│   │   │   ├── mod.rs
│   │   │   ├── projected_unit_credit.rs
│   │   │   ├── traditional_unit_credit.rs
│   │   │   ├── entry_age_normal.rs
│   │   │   ├── attained_age_normal.rs
│   │   │   ├── aggregate_cost.rs
│   │   │   └── individual_level_premium.rs
│   │   │
│   │   ├── funding/
│   │   │   ├── mod.rs
│   │   │   ├── funding_projection.rs
│   │   │   ├── funded_ratio.rs
│   │   │   ├── funding_gap.rs
│   │   │   ├── contribution_projection.rs
│   │   │   ├── normal_cost.rs
│   │   │   ├── funding_sensitivity.rs
│   │   │   └── funding_validation.rs
│   │   │
│   │   └── remeasurement/
│   │       ├── mod.rs
│   │       ├── assumption_change.rs
│   │       ├── experience_adjustment.rs
│   │       ├── obligation_change.rs
│   │       ├── actuarial_gain_loss.rs
│   │       └── remeasurement_attribution.rs
│   │
│   ├── employee_benefits/
│   │   ├── mod.rs
│   │   ├── long_service_award.rs
│   │   ├── post_employment_medical.rs
│   │   ├── gratuity_projection.rs
│   │   ├── deferred_compensation.rs
│   │   ├── long_term_leave_projection.rs
│   │   ├── death_in_service.rs
│   │   ├── disability_obligation.rs
│   │   └── benefit_validation.rs
│   │
│   ├── demography/
│   │   ├── mod.rs
│   │   ├── demographic_basis.rs
│   │   ├── fertility_projection.rs
│   │   ├── mortality_projection_reference.rs
│   │   ├── migration_projection.rs
│   │   ├── population_projection.rs
│   │   ├── cohort_component_method.rs
│   │   ├── age_structure.rs
│   │   ├── dependency_ratio.rs
│   │   ├── workforce_projection.rs
│   │   ├── household_projection.rs
│   │   └── demographic_validation.rs
│   │
│   ├── social_protection/
│   │   ├── mod.rs
│   │   ├── contributor_projection.rs
│   │   ├── beneficiary_projection.rs
│   │   ├── pay_as_you_go_projection.rs
│   │   ├── social_pension_projection.rs
│   │   ├── unemployment_benefit_projection.rs
│   │   ├── disability_support_projection.rs
│   │   ├── public_health_projection.rs
│   │   ├── contribution_rate_projection.rs
│   │   ├── expenditure_projection.rs
│   │   └── sustainability_indicators.rs
│   │
│   ├── cash_flows/
│   │   ├── mod.rs
│   │   ├── actuarial_cash_flow.rs
│   │   ├── contingent_cash_flow_series.rs
│   │   ├── expected_cash_flow.rs
│   │   ├── premium_cash_flow.rs
│   │   ├── benefit_cash_flow.rs
│   │   ├── expense_cash_flow.rs
│   │   ├── claim_cash_flow.rs
│   │   ├── recovery_cash_flow.rs
│   │   ├── contribution_cash_flow.rs
│   │   ├── cash_flow_projection.rs
│   │   └── cash_flow_reconciliation.rs
│   │
│   ├── experience/
│   │   ├── mod.rs
│   │   ├── experience_dataset.rs
│   │   ├── exposure_measurement.rs
│   │   ├── actual_expected.rs
│   │   ├── mortality_experience.rs
│   │   ├── morbidity_experience.rs
│   │   ├── claims_experience.rs
│   │   ├── lapse_experience.rs
│   │   ├── expense_experience.rs
│   │   ├── benefit_experience.rs
│   │   ├── experience_variance.rs
│   │   └── experience_validation.rs
│   │
│   ├── calibration/
│   │   ├── mod.rs
│   │   ├── calibration_request.rs
│   │   ├── calibration_result.rs
│   │   ├── parameter_estimation.rs
│   │   ├── model_fitting.rs
│   │   ├── graduation.rs
│   │   ├── parameter_constraints.rs
│   │   ├── goodness_of_fit_reference.rs
│   │   ├── residual_analysis.rs
│   │   ├── out_of_sample_validation.rs
│   │   └── calibration_evidence.rs
│   │
│   ├── scenarios/
│   │   ├── mod.rs
│   │   ├── scenario_definition.rs
│   │   ├── baseline_scenario.rs
│   │   ├── adverse_scenario.rs
│   │   ├── favourable_scenario.rs
│   │   ├── mortality_shock.rs
│   │   ├── longevity_shock.rs
│   │   ├── morbidity_shock.rs
│   │   ├── inflation_shock.rs
│   │   ├── discount_rate_shock.rs
│   │   ├── catastrophe_scenario.rs
│   │   ├── pandemic_scenario.rs
│   │   ├── climate_exposure_scenario.rs
│   │   ├── combined_scenario.rs
│   │   └── scenario_comparison.rs
│   │
│   ├── stochastic/
│   │   ├── mod.rs
│   │   ├── simulation_request.rs
│   │   ├── simulation_context.rs
│   │   ├── simulation_result.rs
│   │   ├── random_stream_reference.rs
│   │   ├── seed_reference.rs
│   │   ├── monte_carlo_projection.rs
│   │   ├── life_path_projection.rs
│   │   ├── claim_path_projection.rs
│   │   ├── population_path_projection.rs
│   │   ├── variance_reduction_reference.rs
│   │   ├── simulation_convergence.rs
│   │   └── simulation_validation.rs
│   │
│   ├── uncertainty/
│   │   ├── mod.rs
│   │   ├── parameter_uncertainty.rs
│   │   ├── process_uncertainty.rs
│   │   ├── model_uncertainty.rs
│   │   ├── data_uncertainty.rs
│   │   ├── estimation_interval.rs
│   │   ├── prediction_interval.rs
│   │   ├── uncertainty_propagation.rs
│   │   ├── uncertainty_decomposition.rs
│   │   └── uncertainty_disclosure.rs
│   │
│   ├── sensitivity/
│   │   ├── mod.rs
│   │   ├── sensitivity_request.rs
│   │   ├── mortality_sensitivity.rs
│   │   ├── longevity_sensitivity.rs
│   │   ├── discount_rate_sensitivity.rs
│   │   ├── salary_growth_sensitivity.rs
│   │   ├── inflation_sensitivity.rs
│   │   ├── expense_sensitivity.rs
│   │   ├── lapse_sensitivity.rs
│   │   ├── combined_sensitivity.rs
│   │   └── sensitivity_result.rs
│   │
│   ├── risk_math/
│   │   ├── mod.rs
│   │   ├── insurance_loss_quantile.rs
│   │   ├── tail_loss_expectation.rs
│   │   ├── ruin_probability.rs
│   │   ├── capital_loss_distribution.rs
│   │   ├── concentration_effect.rs
│   │   ├── diversification_effect.rs
│   │   ├── dependency_reference.rs
│   │   └── risk_math_validation.rs
│   │
│   ├── asset_liability_math/
│   │   ├── mod.rs
│   │   ├── liability_cash_flow.rs
│   │   ├── asset_cash_flow_reference.rs
│   │   ├── cash_flow_matching.rs
│   │   ├── duration_gap_reference.rs
│   │   ├── funding_gap_projection.rs
│   │   ├── liquidity_projection.rs
│   │   └── mismatch_sensitivity.rs
│   │
│   ├── precision/
│   │   ├── mod.rs
│   │   ├── precision_reference.rs
│   │   ├── probability_precision.rs
│   │   ├── actuarial_factor_precision.rs
│   │   ├── approximation_evidence.rs
│   │   ├── error_propagation.rs
│   │   └── rounding_reference.rs
│   │
│   ├── models/
│   │   ├── mod.rs
│   │   ├── model_definition.rs
│   │   ├── model_registry.rs
│   │   ├── model_reference.rs
│   │   ├── model_versioning.rs
│   │   ├── model_capabilities.rs
│   │   ├── model_assumptions.rs
│   │   ├── model_limitations.rs
│   │   ├── model_compatibility.rs
│   │   ├── model_deprecation.rs
│   │   └── approved_extension.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry_snapshot.rs
│   │   ├── table_registry.rs
│   │   ├── assumption_registry.rs
│   │   ├── dataset_registry.rs
│   │   ├── registry_lookup.rs
│   │   ├── registry_versioning.rs
│   │   ├── registry_overlay.rs
│   │   ├── registry_validation.rs
│   │   │
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── identity_index.rs
│   │   │   ├── jurisdiction_index.rs
│   │   │   ├── population_index.rs
│   │   │   └── effective_date_index.rs
│   │   │
│   │   └── overlays/
│   │       ├── mod.rs
│   │       ├── international.rs
│   │       ├── national.rs
│   │       ├── industry.rs
│   │       ├── organisation.rs
│   │       └── private.rs
│   │
│   ├── execution/
│   │   ├── mod.rs
│   │   ├── actuarial_engine.rs
│   │   ├── execution_context.rs
│   │   ├── execution_plan.rs
│   │   ├── execution_budget.rs
│   │   ├── cancellation_reference.rs
│   │   ├── batch_projection.rs
│   │   ├── cohort_projection.rs
│   │   ├── streaming_projection.rs
│   │   ├── incremental_projection.rs
│   │   ├── partitioned_projection.rs
│   │   └── execution_receipt.rs
│   │
│   ├── results/
│   │   ├── mod.rs
│   │   ├── actuarial_value.rs
│   │   ├── probability_result.rs
│   │   ├── monetary_result.rs
│   │   ├── projection_result.rs
│   │   ├── reserve_result.rs
│   │   ├── premium_result.rs
│   │   ├── pension_result.rs
│   │   ├── scenario_result.rs
│   │   ├── uncertainty_result.rs
│   │   ├── result_breakdown.rs
│   │   ├── result_explanation.rs
│   │   └── result_validation.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_model.rs
│   │   ├── historical_table.rs
│   │   ├── historical_assumptions.rs
│   │   ├── historical_population.rs
│   │   ├── historical_projection.rs
│   │   ├── calculation_reproduction.rs
│   │   └── calculation_revision.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── dataset_provenance.rs
│   │   ├── table_provenance.rs
│   │   ├── assumption_provenance.rs
│   │   ├── model_provenance.rs
│   │   ├── calibration_provenance.rs
│   │   ├── calculation_lineage.rs
│   │   ├── reproducibility_manifest.rs
│   │   └── verification_evidence.rs
│   │
│   ├── privacy/
│   │   ├── mod.rs
│   │   ├── minimum_input_contract.rs
│   │   ├── aggregate_input.rs
│   │   ├── pseudonymous_reference.rs
│   │   ├── sensitive_attribute_reference.rs
│   │   ├── disclosure_risk_reference.rs
│   │   └── privacy_validation.rs
│   │
│   ├── model_governance/
│   │   ├── mod.rs
│   │   ├── model_card.rs
│   │   ├── intended_use.rs
│   │   ├── prohibited_use.rs
│   │   ├── model_review_reference.rs
│   │   ├── assumption_approval_reference.rs
│   │   ├── validation_status.rs
│   │   ├── segmentation_review.rs
│   │   ├── bias_assessment_reference.rs
│   │   └── professional_review_reference.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── probability.rs
│   │   ├── age.rs
│   │   ├── exposure.rs
│   │   ├── life_table.rs
│   │   ├── transition_matrix.rs
│   │   ├── assumption_set.rs
│   │   ├── population.rs
│   │   ├── cash_flow.rs
│   │   ├── model_domain.rs
│   │   ├── projection.rs
│   │   ├── precision.rs
│   │   ├── resource_budget.rs
│   │   └── validation_report.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── life_table_exchange.rs
│   │   ├── mortality_table_exchange.rs
│   │   ├── claims_triangle_exchange.rs
│   │   ├── assumption_exchange.rs
│   │   ├── projection_exchange.rs
│   │   ├── actuarial_result_exchange.rs
│   │   └── standards_reference.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_equity_payroll_pension.rs
│   │   ├── legacy_group_accounting_pension.rs
│   │   ├── legacy_benefit_inputs.rs
│   │   ├── legacy_insurance_inputs.rs
│   │   ├── legacy_probability_inputs.rs
│   │   ├── legacy_monetary_inputs.rs
│   │   ├── legacy_result_mapping.rs
│   │   └── migration_report.rs
│   │
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── dataset_update.rs
│   │   ├── table_update.rs
│   │   ├── assumption_update.rs
│   │   ├── update_manifest.rs
│   │   ├── update_validation.rs
│   │   ├── integrity_reference.rs
│   │   ├── snapshot_activation.rs
│   │   └── update_compatibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── missing_assumption.rs
│       ├── missing_table.rs
│       ├── invalid_probability.rs
│       ├── insufficient_exposure.rs
│       ├── unsupported_population.rs
│       ├── invalid_transition.rs
│       ├── model_instability.rs
│       ├── model_mismatch.rs
│       ├── extrapolation_warning.rs
│       ├── stale_dataset.rs
│       ├── convergence_failure.rs
│       ├── precision_loss.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   │
│   ├── life_tables/
│   │   ├── international/
│   │   ├── national/
│   │   ├── insurance/
│   │   ├── pension/
│   │   ├── historical/
│   │   └── synthetic/
│   │
│   ├── mortality/
│   │   ├── baseline/
│   │   ├── improvement_scales/
│   │   ├── historical/
│   │   └── projection_parameters/
│   │
│   ├── morbidity/
│   │   ├── incidence/
│   │   ├── recovery/
│   │   ├── disability/
│   │   └── healthcare_utilisation/
│   │
│   ├── demographic/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   └── international/
│   │
│   ├── assumption_templates/
│   ├── model_definitions/
│   ├── reference_calculations/
│   ├── claims_triangles/
│   ├── standards_references/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── mathematical_foundations/
│   ├── mortality/
│   ├── survival/
│   ├── longevity/
│   ├── morbidity/
│   ├── life_tables/
│   ├── life_contingencies/
│   ├── insurance_mathematics/
│   ├── loss_models/
│   ├── premiums/
│   ├── reserving/
│   ├── claims_development/
│   ├── credibility/
│   ├── reinsurance/
│   ├── pension_mathematics/
│   ├── employee_benefits/
│   ├── demography/
│   ├── social_protection/
│   ├── stochastic_modelling/
│   ├── uncertainty/
│   ├── calibration/
│   ├── model_governance/
│   ├── data_governance/
│   ├── privacy/
│   ├── security/
│   ├── performance/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── foundation/
│   ├── assumptions/
│   ├── population/
│   ├── life_tables/
│   ├── mortality/
│   ├── survival/
│   ├── longevity/
│   ├── morbidity/
│   ├── transitions/
│   ├── life_contingencies/
│   ├── commutation/
│   ├── annuities/
│   ├── insurance_math/
│   ├── loss_models/
│   ├── coverage_math/
│   ├── premiums/
│   ├── reserves/
│   ├── claims_development/
│   ├── credibility/
│   ├── reinsurance/
│   ├── pensions/
│   ├── employee_benefits/
│   ├── demography/
│   ├── social_protection/
│   ├── cash_flows/
│   ├── experience/
│   ├── calibration/
│   ├── scenarios/
│   ├── stochastic/
│   ├── uncertainty/
│   ├── sensitivity/
│   ├── risk_math/
│   ├── asset_liability_math/
│   ├── precision/
│   ├── registry/
│   ├── historical/
│   ├── provenance/
│   ├── privacy/
│   ├── model_governance/
│   ├── interoperability/
│   ├── compatibility/
│   ├── conformance/
│   ├── regression/
│   ├── differential/
│   ├── property/
│   ├── fuzz/
│   ├── concurrency/
│   ├── offline/
│   ├── recovery/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── life_table_lookup.rs
    ├── mortality_projection.rs
    ├── survival_calculation.rs
    ├── life_annuity.rs
    ├── pension_projection.rs
    ├── aggregate_loss.rs
    ├── claims_triangle.rs
    ├── chain_ladder.rs
    ├── stochastic_reserving.rs
    ├── monte_carlo_projection.rs
    ├── population_projection.rs
    ├── cohort_aggregation.rs
    ├── assumption_resolution.rs
    └── concurrent_projection.rs
```

### 5.1 Structural rules

Every directory must represent a distinct responsibility.

Files ending in `_reference.rs` shall ordinarily provide integration contracts or references to authoritative external components, not competing implementations.

For example:

* `poisson_reference.rs` shall consume the Poisson distribution from Statistics.

* `discount_rate.rs` shall represent an actuarial assumption referencing an applicable rate.

* `duration_gap_reference.rs` shall consume approved duration mathematics.

* `rounding_reference.rs` shall reuse Financial Mathematics rounding contracts.

* `mortality_projection_reference.rs` shall reuse the authoritative mortality projection engine.

The proposed file structure may be consolidated during detailed design if multiple files would otherwise duplicate responsibilities.

### 6\. Canonical actuarial primitives

| Primitive          | Meaning                                        |
| ------------------ | ---------------------------------------------- |
| Age                | Age under a declared convention                |
| AttainedAge        | Age reached at a specified time                |
| Exposure           | Quantity exposed to an uncertain event         |
| LifeCount          | Number or modelled quantity of lives           |
| EventCount         | Observed or projected events                   |
| Probability        | Validated probability from Statistics          |
| HazardRate         | Instantaneous event intensity                  |
| TransitionRate     | Intensity between actuarial states             |
| ActuarialFactor    | Mathematical multiplier for a contingent value |
| BenefitAmount      | Authoritative monetary amount                  |
| AssumptionSet      | Immutable collection of actuarial assumptions  |
| LifeTableReference | Versioned mortality or survival table          |
| ProjectionHorizon  | Explicit projection interval                   |
| ModelReference     | Immutable model and version identity           |

Probabilities must remain within the interval from zero to one.

Hazard rates are not probabilities and must not be incorrectly constrained to the same upper bound.

### 7\. Canonical calculation contracts

The following Rust interfaces illustrate proposed contracts rather than existing repository APIs.

```rust
#![forbid(unsafe_code)]

pub struct ActuarialContext {
    model: ActuarialModelReference,
    assumptions: AssumptionSnapshot,
    valuation_date: FinancialDateReference,
    precision: PrecisionPolicyReference,
    execution_budget: ExecutionBudget,
}

pub struct ActuarialResult<T> {
    value: T,
    uncertainty: UncertaintyAssessment,
    evidence: ActuarialEvidence,
    diagnostics: Vec<ActuarialDiagnostic>,
}

pub trait ActuarialCalculation {
    type Input;
    type Output;

    fn validate(
        &self,
        input: &Self::Input,
        context: &ActuarialContext,
    ) -> Result<(), ActuarialError>;

    fn calculate(
        &self,
        input: &Self::Input,
        context: &ActuarialContext,
    ) -> Result<
        ActuarialResult<Self::Output>,
        ActuarialError,
    >;
}
```

Calculations shall operate over validated, immutable inputs.

No calculation shall silently obtain current market rates, current dates, changing mortality tables or mutable organisation configuration.

### 8\. Universal actuarial assumptions architecture

Actuarial calculations depend on assumptions. Those assumptions must be explicit, identifiable, reviewable and reproducible.

### 8.1 Assumption categories

| Category      | Examples                                      |
| ------------- | --------------------------------------------- |
| Demographic   | Mortality, fertility, migration               |
| Economic      | Inflation, discount rates, salary growth      |
| Behavioural   | Retirement, withdrawal, surrender             |
| Insurance     | Claim frequency and severity                  |
| Health        | Morbidity, disability, recovery               |
| Expenses      | Administration and claims expenses            |
| Financial     | Contribution rates and investment assumptions |
| Environmental | Catastrophe and climate-related exposures     |
| Contractual   | Benefit triggers and payment conditions       |

### 8.2 Assumption resolution

An assumption set must preserve:

```text
AssumptionSet
├── Permanent identity
├── Version
├── Intended purpose
├── Applicable population
├── Applicable jurisdiction references
├── Effective date
├── Knowledge date
├── Source references
├── Mathematical definitions
├── Parameter values
├── Uncertainty
├── Dependencies
├── Limitations
├── Approval references
└── Integrity evidence
```

A missing mortality assumption must not become zero mortality.

A missing inflation assumption must not become zero inflation.

A missing discount rate must not become a zero discount rate.

An explicitly supplied zero remains valid where mathematically appropriate.

### 9\. Worldwide actuarial data coverage

Vimbai shall support actuarial reference data from every jurisdiction and population for which suitable, legally usable data is available.

The architecture must support:

| Coverage                  | Requirement                             |
| ------------------------- | --------------------------------------- |
| Countries                 | All supported jurisdictions             |
| Territories               | Dependent and special territories       |
| Historical populations    | Versioned historical datasets           |
| National populations      | General demographic tables              |
| Insured populations       | Appropriate insurance experience tables |
| Pension populations       | Scheme-specific mortality assumptions   |
| Occupational populations  | Approved occupation-specific data       |
| Private organisations     | Isolated private datasets               |
| International populations | Multinational and regional datasets     |
| Future populations        | Extensible cohort definitions           |

### 9.1 Potential authoritative sources

Suitable datasets may be obtained from national statistical agencies, United Nations population datasets, the Human Mortality Database, actuarial professional bodies, insurance regulators, social security authorities, public health agencies and authorised organisational experience studies.

Every source must undergo licensing, quality, provenance and applicability assessment.

The architecture shall not claim that complete, reliable actuarial data exists for every population.

Where data is unavailable, the result must identify the limitation and any explicitly approved proxy assumptions.

### 10\. Life table architecture

Life tables are central to actuarial mathematics.

### 10.1 Canonical life table quantities

| Symbol | Meaning                                   |
| ------ | ----------------------------------------- |
|        | Age                                       |
|        | Survivors at age                          |
|        | Deaths between ages and                   |
|        | Probability of death within the next year |
|        | Probability of surviving the next year    |
|        | Person-years lived in an interval         |
|        | Future person-years remaining             |
|        | Remaining life expectancy                 |

Fundamental relationships include:

d_x=l_x-l_{x+1}q_x=\\frac{d_x}{l_x}p_x=1-q_x

### 10.2 Illustrative life table

| Age | Survivors | Deaths | Death probability |
| --- | --------- | ------ | ----------------- |
| 60  | 100,000   | 1,000  | 1.000%            |
| 61  | 99,000    | 1,200  | 1.212%            |
| 62  | 97,800    | 1,400  | 1.431%            |
| 63  | 96,400    | 1,600  | 1.660%            |
| 64  | 94,800    | 1,800  | 1.899%            |

These are synthetic examples, not mortality estimates for an actual population.

The crate must support period, cohort, select, ultimate, select-and-ultimate, abridged, complete and multiple-decrement tables.

No universal terminal age shall be hardcoded.

### 11\. Mortality mathematics

Mortality models describe the mathematical occurrence of death within a population.

The crate shall support age-dependent mortality, duration-dependent mortality, calendar-year mortality, cohort effects, mortality improvements, excess mortality, cause-specific mortality and approved custom models.

### 11.1 Force of mortality

For a differentiable positive survival function:

\\mu_x(t)=-\\frac{d}{dt}\\ln S_x(t)

The corresponding survival function is:

S_x(t)=
\\exp\\left(-\\int_0^t\\mu_x(u)\\,du\\right)

The crate shall support analytical and numerical evaluation through approved mathematical foundations.

### 11.2 Mortality model families

| Model             | Purpose                                          |
| ----------------- | ------------------------------------------------ |
| Gompertz          | Exponentially increasing mortality               |
| Makeham           | Age-independent mortality component              |
| Gompertz-Makeham  | Combined mortality structure                     |
| Heligman-Pollard  | Flexible age-specific mortality                  |
| Lee-Carter        | Mortality trends over time                       |
| Cairns-Blake-Dowd | Mortality projection, particularly at older ages |
| Age-period-cohort | Separate age, period and cohort effects          |
| Custom models     | Approved extensible mathematical definitions     |

Generic optimisation and parameter estimation shall remain with Statistics or the approved numerical foundation.

Actuarial shall own the actuarial meaning and constraints of these models.

### 12\. Survival mathematics

For annual survival probabilities:

{}_tp_x=\\prod_{k=0}^{t-1}p_{x+k}

For a life table:

{}_tp_x=\\frac{l_{x+t}}{l_x}

The crate shall support conditional survival, deferred survival, survival curves, cumulative hazards, survival quantiles and fractional-age assumptions.

### Illustrative survival projection

Constant annual mortality probability

2%

Projection horizon

30 years

Survival probability

### 54.55%

Expected survivors per 100,000

### 54,548

Synthetic constant-mortality model for illustrating the mathematics. Not a personal life expectancy prediction.

Actual actuarial models must support changing mortality probabilities over age and calendar time.

### 13\. Longevity mathematics

The crate shall support calculating remaining life expectancy and lifetime distributions.

For a continuous survival function:

e_x^\\circ=\\int_0^\\infty S_x(t)\\,dt

For curtate remaining lifetime:

e_x=\\sum_{k=1}^{\\infty}{}_kp_x

The crate must distinguish complete life expectancy, curtate life expectancy, median remaining lifetime, survival quantiles and cohort versus period expectations.

Longevity calculations shall support pension planning, annuity mathematics, retirement obligations and public social protection projections.

They must not be represented as certain predictions of an individual's death date.

### 14\. Morbidity and disability mathematics

The actuarial foundation shall model uncertain health-related financial exposures.

| Capability          | Mathematical responsibility          |
| ------------------- | ------------------------------------ |
| Incidence           | New cases over an exposure period    |
| Prevalence          | Existing cases within a population   |
| Recovery            | Probability or intensity of recovery |
| Disability duration | Expected duration of disability      |
| Recurrence          | Probability of repeated events       |
| Hospitalisation     | Expected hospital-related exposure   |
| Medical utilisation | Expected use of covered services     |
| Long-term care      | Expected duration and cost of care   |

The crate shall support actuarial states without becoming a medical diagnosis system.

Medical records and sensitive health information shall remain under the owning systems and existing privacy controls.

### 15\. Multiple-state actuarial models

### Illustrative actuarial state transitions

The model architecture shall support arbitrary approved actuarial states and transitions.

For a discrete transition matrix:

P_{ij}\\geq0\\sum_jP_{ij}=1

For continuous-time intensity matrices, the applicable generator constraints must be enforced instead.

The crate shall support competing risks, multiple decrements, recovery, absorbing states, state occupancy and duration-dependent transitions.

Generic matrix operations and Markov mathematics shall be reused rather than duplicated.

### 16\. Life-contingent financial mathematics

Financial Mathematics provides the time value of money.

Actuarial extends that mathematics to payments dependent on uncertain events.

For a payment conditional on survival:

APV=\\sum_{t=1}^{n}
C_t\\,{}_tp_x\\,v_t

Where:

* is the contractual payment.

* is the applicable survival probability.

* is the discount factor supplied through Financial Mathematics.

For payments conditional on death, disability, recovery or another event, the corresponding event probability shall replace the survival condition.

The crate shall support single lives, joint lives, last-survivor benefits and dependent-life arrangements.

Independence between lives must not be silently assumed.

### 17\. Commutation functions

The foundation shall support traditional actuarial commutation functions where appropriate.

| Function | Conventional mathematical meaning |
| -------- | --------------------------------- |
|          | Discounted survivors              |
|          | Summation of discounted survivors |
|          | Further summation of              |
|          | Discounted deaths                 |
|          | Summation of discounted deaths    |
|          | Further summation of              |

For a conventional constant discount factor:

D_x=v^xl_xN_x=\\sum_{k=x}^{\\omega}D_k

These functions shall be treated as reusable actuarial representations under an explicit basis.

They must not replace more general cash-flow projection models when assumptions vary over time.

### 18\. Life-contingent annuity mathematics

The crate shall support:

| Annuity           | Description                                                  |
| ----------------- | ------------------------------------------------------------ |
| Whole-life        | Payments while the covered life survives                     |
| Temporary         | Survival-contingent payments for a limited term              |
| Deferred          | Payments begin after a waiting period                        |
| Joint-life        | Payments dependent on multiple lives                         |
| Last-survivor     | Payments continue while at least one specified life survives |
| Guaranteed-period | Certain payments during a guaranteed interval                |
| Indexed           | Payments change under an indexation rule                     |
| Disability        | Payments depend on an applicable disability state            |
| Immediate         | Payments at the end of applicable intervals                  |
| Due               | Payments at the beginning of applicable intervals            |

For a temporary life annuity-immediate:

a_{x:\\overline{n}|}
=\\sum_{t=1}^{n}v^t{}_tp_x

Financial Mathematics shall retain ordinary annuity and discounting arithmetic.

Actuarial shall own the survival-contingent extension.

### 19\. Life insurance mathematics

The crate shall provide reusable models for term assurance, whole-life assurance, endowment assurance, pure endowments, increasing and decreasing benefits, deferred benefits and joint-life arrangements.

For a conventional term assurance paying benefit at the end of the year of death:

APV=
B\\sum_{k=0}^{n-1}
v^{k+1}{}_kp_xq_{x+k}

The actual payment timing must be explicitly supplied.

A payment at the moment of death is not mathematically identical to a payment at the end of the year of death.

Insurance policy terms, exclusions, beneficiaries and enforceable obligations shall remain with the owning Insurance and Contracts components.

### 20\. General insurance mathematics

The actuarial foundation shall support mathematical modelling of non-life insurance losses.

Applicable exposures include property, motor, liability, marine, aviation, agricultural, engineering, business interruption, catastrophe and future insurance categories.

These categories shall compose common frequency, severity, coverage and loss models.

Adding a new insurance category must not require creating a new probability distribution engine.

### 20.1 Frequency-severity mathematics

Let:

* represent the number of claims.

* represent the severity of claim .

* represent aggregate loss.

S=\\sum_{i=1}^{N}X_i

Under the applicable independence and identical-distribution assumptions:

E\[S\]=E\[N\]E\[X\]

### Illustrative insurance loss projection

Exposure units

Expected claims per 100 exposure units

5

Average claim severity (USD)

Expected claims

### 500

Expected aggregate loss

### $1,000,000

Expected loss is not a guaranteed actual loss or a complete commercial insurance premium.

The crate must also support dependent losses, heterogeneous exposures and non-identically distributed claims.

### 21\. Loss distribution architecture

| Distribution      | Potential actuarial application     |
| ----------------- | ----------------------------------- |
| Poisson           | Claim frequency                     |
| Binomial          | Event counts over fixed exposures   |
| Negative binomial | Overdispersed claim counts          |
| Gamma             | Positive claim severity             |
| Lognormal         | Skewed claim amounts                |
| Pareto            | Heavy-tailed losses                 |
| Weibull           | Lifetime or severity models         |
| Empirical         | Observed experience distributions   |
| Mixture           | Heterogeneous populations           |
| Custom            | Approved mathematical distributions |

Statistics shall implement the generic distributions.

Actuarial shall define how those distributions represent insurance exposures, claims and uncertain financial obligations.

A distribution must not be selected merely because it is traditionally associated with a particular insurance product.

Model suitability must be established from the applicable data and intended use.

### 22\. Coverage mathematics

The crate shall calculate the mathematical effect of deductibles, limits, coinsurance, attachment points, excess layers and waiting periods.

For an ordinary deductible and a maximum insurer payment :

Y=\\min(\\max(X-d,0),L)

Other contracts may apply limits before deductibles or use different settlement conventions.

Those distinctions must be represented explicitly.

The existing Finance insurance claims implementation uses a particular capped-claim-minus-deductible convention. It must not become the universal actuarial settlement formula.

Actuarial shall model expected covered losses. Actual claim eligibility, approval and settlement shall remain with the owning domain.

### 23\. Premium mathematics

The foundation shall support net, gross, single, recurring, level, risk-based and expense-loaded premium calculations.

Under a conventional equivalence principle:

APV(\\text{premiums})=
APV(\\text{benefits and applicable expenses})

For a simplified net premium:

P=\\frac{APV(\\text{benefits})}
{APV(\\text{unit premium payments})}

The crate shall preserve separately:

| Component               | Purpose                                |
| ----------------------- | -------------------------------------- |
| Expected benefit cost   | Mathematical expected claims           |
| Expense loading         | Supplied operating expense assumptions |
| Contingency loading     | Explicit uncertainty provision         |
| Profit loading          | Supplied commercial assumptions        |
| Reinsurance effect      | Applicable transferred loss            |
| Taxes and levies        | Supplied authorised amounts            |
| Final indicated premium | Mathematical result                    |

Commercial pricing approval, underwriting decisions, regulatory restrictions and customer-specific eligibility shall remain outside Actuarial.

### 24\. Actuarial reserve mathematics

The crate shall support prospective and retrospective reserve methods.

For a simplified prospective reserve:

V_t=
APV_t(\\text{future outflows})
-
APV_t(\\text{future inflows})

Supported reserve calculations shall include net premium reserves, gross premium reserves, expected claim obligations, future benefit obligations and uncertainty estimates.

The actuarial estimate is not automatically an accounting liability.

Accounting shall determine whether and how the estimate is recognised under the applicable framework.

The crate must not force every negative reserve estimate to zero unless the selected mathematical or regulatory basis explicitly requires such treatment.

### 25\. Claims development and reserving

The foundation shall support insurance claims triangles and development-based reserving.

### 25.1 Illustrative cumulative claims triangle

Amounts in thousands.

### Claims development triangle

| Accident year | 12m | 24m | 36m | 48m |
| ------------- | --- | --- | --- | --- |
| 2023          | 100 | 150 | 180 | 190 |
| 2024          | 120 | 180 | 216 | —   |
| 2025          | 140 | 210 | —   | —   |
| 2026          | 160 | —   | —   | —   |

Observed cumulative claims occupy the developed portion of the triangle. Missing future cells require estimation.

### 25.2 Reserving methods

| Method               | Purpose                                                 |
| -------------------- | ------------------------------------------------------- |
| Chain Ladder         | Development-factor projection                           |
| Bornhuetter-Ferguson | Combine prior expected losses with observed development |
| Cape Cod             | Experience-based expected loss estimation               |
| Expected Loss Ratio  | Exposure-based loss estimates                           |
| Mack Chain Ladder    | Development uncertainty under stated assumptions        |
| Bootstrap reserving  | Resampling-based uncertainty                            |
| Frequency-severity   | Separate event count and loss amount modelling          |
| Stochastic reserving | Distribution of possible future claim outcomes          |

The crate shall distinguish paid claims, reported claims, case estimates, ultimate claims, IBNR and IBNER.

The exact definitions must be recorded because IBNR terminology can differ between reporting practices.

### 26\. Credibility mathematics

Credibility models combine an organisation's observed experience with relevant broader experience.

A conventional credibility estimate is:

\\widehat{\\mu}
=
Z\\overline{X}+(1-Z)\\mu_0

Where is the credibility weight.

The foundation shall support limited-fluctuation credibility, Bühlmann, Bühlmann-Straub and approved empirical-Bayes approaches.

Statistics shall provide the general estimation machinery.

Actuarial shall define the exposure, experience and insurance-specific credibility semantics.

### 27\. Reinsurance mathematics

The crate shall support mathematical analysis of proportional and non-proportional risk transfer.

| Arrangement        | Mathematical capability             |
| ------------------ | ----------------------------------- |
| Quota share        | Proportional loss sharing           |
| Surplus share      | Exposure-based proportional sharing |
| Excess of loss     | Losses above attachment points      |
| Stop loss          | Aggregate losses above a threshold  |
| Catastrophe layers | Event-based loss layers             |
| Reinstatement      | Supplied reinstatement terms        |
| Retention          | Expected retained loss              |
| Recovery           | Expected transferred loss           |

For a simplified excess-of-loss layer:

R(X)=\\min(\\max(X-A,0),L)

Where is the attachment point and is the layer limit.

Contract administration, reinsurance purchasing, counterparty assessment and actual recoveries shall remain outside this foundation.

### 28\. Pension mathematics

Actuarial shall provide mathematical pension models independently of pension administration.

The crate shall support defined-benefit schemes, defined-contribution projections, career-average schemes, final-salary schemes, cash-balance schemes, hybrid arrangements, survivor pensions, disability pensions and public pension arrangements.

### 28.1 Pension benefit projection

For a simplified final-salary scheme:

B=\\alpha SY

Where:

* is the applicable accrual rate.

* is the applicable projected salary.

* is credited service.

Actual plan definitions may include caps, floors, indexation, service restrictions, retirement adjustments and alternative benefit structures.

Those contractual rules must be supplied by the owning pension component.

### 28.2 Pension obligation calculation

A simplified obligation model is:

DBO=\\sum_{t=1}^{n}
E\[B_t\]DF_t

The applicable benefit attribution method, payment probabilities and assumptions must be explicit.

The crate shall not independently determine whether a particular obligation must be recognised under IAS 19, IPSAS 39 or national accounting requirements.

### 29\. Actuarial pension cost methods

| Method                   | Mathematical purpose                    |
| ------------------------ | --------------------------------------- |
| Projected Unit Credit    | Attribute projected benefits to service |
| Traditional Unit Credit  | Accrued benefit cost calculations       |
| Entry Age Normal         | Allocate costs over working lifetime    |
| Attained Age Normal      | Cost allocation from attained age       |
| Aggregate Cost           | Collective funding cost calculation     |
| Individual Level Premium | Individual level-cost allocation        |

Different methods may be appropriate for different accounting, funding or regulatory purposes.

Accounting and pension governance must select the authorised method.

The crate shall not treat every actuarial funding method as interchangeable with an accounting measurement method.

### 30\. Pension funding mathematics

The foundation shall support funded ratios, funding gaps, contribution projections, normal costs and long-term funding sensitivities.

For compatible plan asset and obligation measurements:

\\text{Funded ratio}=
\\frac{\\text{Plan assets}}
{\\text{Obligation}}

### Illustrative pension funding position

Plan assets (USD)

Actuarial obligation (USD)

Funded ratio

### 85.00%

Assets

$85,000,000

Obligation

$100,000,000

Funding deficit

### $15,000,000

Illustrative funding arithmetic, not a determination of the recognised accounting asset or liability.

Funding decisions, investment decisions, contribution collection and pension payments remain outside Actuarial.

### 31\. Actuarial gains and losses

The existing pension calculations receive actuarial gains and losses as inputs.

The proposed crate shall provide the underlying mathematical attribution of obligation changes.

| Source                       | Potential effect                     |
| ---------------------------- | ------------------------------------ |
| Mortality assumption changes | Change in expected future payments   |
| Longevity improvements       | Change in benefit duration           |
| Discount rate changes        | Change in present value              |
| Salary growth changes        | Change in projected benefits         |
| Retirement experience        | Change in payment timing             |
| Withdrawal experience        | Change in expected beneficiaries     |
| Inflation changes            | Change in indexed benefits           |
| Actual experience            | Difference from previous assumptions |

The crate shall produce a reconciled actuarial movement analysis.

Accounting shall determine presentation in profit or loss, other comprehensive income or other applicable categories.

### 32\. Employee benefit mathematics

The foundation shall support actuarial evaluation of long-service awards, post-employment medical benefits, gratuities, deferred compensation, long-term compensated absences, death-in-service benefits and disability obligations.

The existing Payroll benefit administration shall remain responsible for enrolment, plan membership, contribution records and actual leave balances.

Actuarial shall calculate projected financial consequences from authorised inputs.

It must not maintain another employee database.

### 33\. Demographic projections

The crate shall support population projections through cohort-component and other approved demographic models.

A simplified population movement relationship is:

P_{t+1}=P_t+B_t-D_t+M_t

Where births, deaths and net migration are represented explicitly.

The foundation shall support age structures, workforce projections, retirement populations, dependant populations and demographic scenarios.

Opening population

Births

Deaths

Migration

Projected population

Contributors

Beneficiaries

The crate must distinguish observed population counts from modelled population projections.

### 34\. Social protection and government integration

Actuarial shall support long-term mathematical evaluation of public benefit systems.

| Public system            | Mathematical contribution                      |
| ------------------------ | ---------------------------------------------- |
| National pensions        | Beneficiary and expenditure projections        |
| Social security          | Contribution and benefit projections           |
| Public healthcare        | Demographic and cost projections               |
| Disability support       | Incidence and benefit duration                 |
| Unemployment support     | Eligible exposure and payment projections      |
| Survivor benefits        | Dependant and mortality-contingent projections |
| Public employee pensions | Long-duration obligation calculations          |
| Social insurance         | Risk pooling and funding mathematics           |

For a simplified pay-as-you-go system:

c=\\frac{E}{W}

Where is projected benefit expenditure and is the applicable contribution base.

The calculated contribution rate is not an authorised tax or social contribution policy.

Government and legislative components retain policy ownership.

### 35\. Takaful, mutual insurance and cooperative arrangements

The foundation shall support actuarial models that do not assume conventional shareholder-owned insurance structures.

Applicable arrangements include mutual insurance, community risk pools, cooperative insurance, microinsurance and Takaful.

Mathematical capabilities shall include participant contributions, expected losses, risk-pool funding, expense allocation, projected surplus, projected deficit and benefit distributions.

The crate shall not independently establish legal or religious compliance.

### 36\. Experience studies

Actuarial models must be capable of learning from authorised observed experience without requiring artificial intelligence.

A conventional actual-to-expected ratio is:

A/E=\\frac{\\text{Actual events}}
{\\text{Expected events}}

The foundation shall support mortality experience, morbidity experience, claims experience, lapse experience, retirement experience, withdrawal experience and expense experience.

It must preserve exposure definitions, observation periods, missing observations, censoring information and uncertainty.

Experience studies must not automatically overwrite approved assumptions.

### 37\. Model calibration

Actuarial calibration shall use the approved statistical foundation.

The actuarial crate shall define the model, parameter constraints, applicable population, exposure interpretation, actuarial objective function and model-specific validation requirements.

Statistics shall provide generic estimation, regression, optimisation, goodness-of-fit tests and applicable survival estimators.

Calibration results must include parameter estimates, uncertainty, fit diagnostics, source datasets, validation evidence and model limitations.

A model that fits historical observations well is not automatically suitable for future projections.

### 38\. Stochastic actuarial mathematics

The foundation shall support probabilistic projections rather than only single deterministic estimates.

Applicable stochastic calculations include mortality paths, claim paths, aggregate loss distributions, pension funding paths, demographic scenarios and uncertain reserve estimates.

### Illustrative stochastic obligation projection

Index of projected obligations, starting at 100

● Central scenario● Illustrative uncertainty bounds

Synthetic visualization of widening uncertainty, not results from an implemented Vimbai simulation.

### 38.1 Reproducibility requirements

Stochastic calculations shall preserve the random algorithm version, seed or random-stream reference, stream partitioning strategy, scenario definition, model version, execution policy and simulation convergence evidence.

Parallel execution must not silently change the declared reproducibility guarantees.

Generic random-number generation shall not be independently reimplemented in Actuarial.

### 39\. Uncertainty architecture

The crate shall distinguish different sources of uncertainty.

| Uncertainty | Meaning                                        |
| ----------- | ---------------------------------------------- |
| Process     | Inherent randomness of future events           |
| Parameter   | Uncertainty in estimated parameters            |
| Model       | Uncertainty arising from model selection       |
| Data        | Missing, inaccurate or incomplete observations |
| Scenario    | Uncertain future economic conditions           |
| Numerical   | Approximation and computational limitations    |

Results shall distinguish confidence intervals, prediction intervals, scenario ranges and deterministic stress outcomes.

These are not interchangeable concepts.

### 40\. Sensitivity and stress testing

The crate shall support individual and combined changes in mortality, longevity, discount rates, inflation, salary growth, morbidity, lapse rates, expenses and catastrophe assumptions.

For example, the following synthetic pension obligation sensitivity illustrates the potential effect of changing discount rates.

Illustrative values only. Actual sensitivity depends on the timing, structure and uncertainty of the projected benefits.

Actuarial shall calculate the effects of supplied stresses.

Risk shall own enterprise-wide risk appetite, risk limits and risk governance.

### 41\. Actuarial risk mathematics

The crate may provide actuarial-specific calculations for aggregate insurance losses, ruin probabilities, tail loss expectations, retained-loss distributions and insurance capital-loss projections.

Generic quantiles, expected shortfall, correlations and probability distributions shall be reused from their authoritative mathematical owners.

The Risk domain shall own regulatory capital aggregation, enterprise risk decisions, risk policies and exposure monitoring.

No universal solvency threshold shall be hardcoded.

### 42\. Asset-liability mathematical integration

Actuarial shall provide the liability-side projections necessary for asset-liability management.

| Capability                         | Owner                                |
| ---------------------------------- | ------------------------------------ |
| Future benefit obligations         | Actuarial                            |
| Future claim obligations           | Actuarial                            |
| Asset cash-flow definitions        | Investment and Financial Instruments |
| Discount factors                   | Financial Mathematics                |
| Asset valuation                    | Valuation                            |
| Liability measurement basis        | Applicable specialist consumer       |
| Asset-liability strategy           | Treasury, Investment or Risk         |
| Mathematical liability sensitivity | Actuarial                            |

The crate may calculate actuarial liability mismatches from supplied asset cash flows.

It shall not become a portfolio manager or investment execution engine.

### 43\. Standards and professional frameworks

The crate shall support references to relevant actuarial and financial frameworks.

| Framework                                     | Relevant area                             |
| --------------------------------------------- | ----------------------------------------- |
| IAS 19                                        | Employee benefits                         |
| IFRS 17                                       | Insurance contracts                       |
| IAS 37                                        | Provisions and contingencies              |
| IPSAS 39                                      | Employee benefits                         |
| International Standards of Actuarial Practice | Professional actuarial practice           |
| Solvency II                                   | Insurance solvency framework              |
| Insurance Capital Standard                    | International insurance capital framework |
| Applicable national actuarial standards       | Jurisdiction-specific practice            |
| AAOIFI frameworks                             | Applicable Islamic financial arrangements |
| Social security actuarial guidance            | Public benefit systems                    |

Standards shall own authoritative framework metadata and versioning.

Accounting, Risk and applicable regulatory components shall interpret and apply requirements.

Actuarial shall provide the underlying mathematical calculations.

The presence of an actuarial model must not be represented as professional certification or regulatory compliance.

### 44\. IFRS 17 non-duplication

The Actuarial crate shall provide reusable expected cash flows, claim projections, benefit projections, uncertainty distributions and applicable actuarial inputs.

It shall not implement an independent IFRS 17 accounting engine.

| Capability                           | Ownership                                 |
| ------------------------------------ | ----------------------------------------- |
| Expected future claims               | Actuarial                                 |
| Expected future benefits             | Actuarial                                 |
| Probability-weighted projections     | Actuarial and Financial Mathematics       |
| Discounting                          | Financial Mathematics                     |
| Applicable discount-rate methodology | Accounting and Valuation                  |
| Actuarial uncertainty distribution   | Actuarial                                 |
| Risk adjustment measurement policy   | Accounting and approved specialist models |
| Contract grouping                    | Accounting                                |
| Contractual service margin           | Accounting                                |
| Loss components                      | Accounting                                |
| Insurance revenue recognition        | Accounting                                |
| Financial statements                 | Accounting and Reporting                  |
| Journal recording                    | Existing Ledger infrastructure            |

The same actuarial models must be reusable under frameworks other than IFRS 17.

### 45\. Monetary precision

Actuarial shall reuse the existing authoritative Money representation.

It must not create another monetary engine.

The crate shall distinguish monetary precision, probability precision, rate precision, actuarial factor precision and statistical approximation precision.

The existing six-decimal monetary wire boundary must not impose six-decimal limits on mortality probabilities or intermediate actuarial calculations.

For example:

q_x=0.000012345678

Rounding such a probability prematurely may materially affect calculations across large populations.

Exact monetary arithmetic and approximate statistical mathematics must remain explicitly distinguished.

### 46\. Actuarial registry and data governance

The registry shall support immutable, versioned life tables, mortality models, assumption sets and approved actuarial datasets.

```text
ActuarialRegistry
├── International baseline
├── National datasets
├── Regional datasets
├── Industry datasets
├── Historical datasets
├── Organisation-specific datasets
├── Private assumption overlays
├── Approved model definitions
└── Immutable snapshots
```

Private organisational datasets must not overwrite public definitions.

The registry shall preserve dataset identity, source authority, publication date, observation period, applicable population, methodology, licensing, validation status and integrity references.

Ordinary table updates should not require recompiling the entire application.

New executable mathematical models must pass the approved software verification process.

### 47\. Historical reproducibility

Every authoritative actuarial result must identify its historical calculation basis.

```text
ActuarialReproducibilityManifest
├── Calculation identity
├── Model identity and version
├── Assumption snapshot
├── Life table references
├── Population snapshot
├── Exposure definitions
├── Contractual input references
├── Currency references
├── Calendar conventions
├── Financial calculation references
├── Statistical backend version
├── Numerical precision policy
├── Random-stream information
├── Execution configuration
├── Uncertainty evidence
├── Result breakdown
└── Integrity references
```

An updated mortality table must not silently change a previously calculated pension obligation.

Historical calculations must remain reproducible from the information available at their applicable knowledge date.

### 48\. Model governance

Every actuarial model shall have a documented model card.

| Required metadata             | Purpose                           |
| ----------------------------- | --------------------------------- |
| Model identity                | Permanent reference               |
| Model version                 | Historical reproducibility        |
| Intended use                  | Approved application              |
| Prohibited use                | Known inappropriate applications  |
| Population                    | Applicable population             |
| Mathematical assumptions      | Model transparency                |
| Calibration data              | Evidence                          |
| Validation results            | Demonstrated performance          |
| Limitations                   | Known weaknesses                  |
| Uncertainty                   | Reliability boundaries            |
| Professional review reference | Applicable independent assessment |
| Approval reference            | Authorised use                    |

The crate shall preserve review and approval references.

It shall not independently grant professional qualifications, actuarial approval or security permissions.

### 49\. Privacy and responsible actuarial modelling

Actuarial calculations may involve sensitive demographic and health-related information.

The foundation must minimise the personal information it receives.

Where practical, calculations shall use aggregated cohorts, pseudonymous references and exposure summaries rather than names, addresses, medical documents or other unnecessary identifiers.

The crate shall support:

| Requirement            | Architectural response                         |
| ---------------------- | ---------------------------------------------- |
| Data minimisation      | Minimum necessary input contracts              |
| Confidentiality        | Existing security and storage infrastructure   |
| Small-cohort privacy   | Applicable disclosure controls                 |
| Sensitive segmentation | Explicit authorised purpose and review         |
| Model transparency     | Documented population assumptions              |
| Fairness assessment    | Reviewable segmentation evidence               |
| Legal restrictions     | Applicable jurisdiction and policy enforcement |
| Human oversight        | External approval for consequential decisions  |

The crate must not automatically infer protected characteristics, determine insurance eligibility or deny benefits based solely on actuarial estimates.

### 50\. Continuous actuarial calculations

Vimbai must support financial information at any supported instant without requiring the closure of an accounting period.

Actuarial shall support on-demand calculations using the applicable as-of date and immutable input snapshots.

Authorised event or query

New contribution, claim, benefit event or requested as-of date

Resolve input snapshot

Applicable population, assumptions, contractual terms and observations

Actuarial calculation

Project contingent cash flows and uncertain obligations

Financial Mathematics

Apply discounting and monetary arithmetic

Verification

Validate assumptions, results and uncertainty

Accounting and reporting

Apply authorised recognition and reporting policies

Ledger infrastructure

Record only authorised financial movements

Calculated obligations, forecasts and scenarios must remain distinguishable from actual posted financial balances.

Continuous calculations must not bypass period controls or create unauthorised ledger entries.

### 51\. Offline-first architecture

All core actuarial mathematics shall operate offline when the required inputs and approved model versions are available.

| Operation                       | Offline support                     |
| ------------------------------- | ----------------------------------- |
| Life table lookup               | Yes                                 |
| Mortality calculation           | Yes                                 |
| Survival probability            | Yes                                 |
| Pension projection              | Yes                                 |
| Life annuity calculation        | Yes                                 |
| Insurance premium indication    | Yes                                 |
| Claims reserving                | Yes                                 |
| Demographic projection          | Yes                                 |
| Stochastic simulation           | Yes, subject to available resources |
| Historical reproduction         | Yes, with retained inputs           |
| Obtaining new external datasets | External responsibility             |

Stale data shall be identified explicitly.

Offline availability must not be confused with data freshness.

### 52\. Scalability and resource management

Personal device

Retirement projections and individual benefit mathematics

Business workstation

Employee benefit and pension calculations

Self-hosted infrastructure

Organisation-wide actuarial calculations

Insurance institution

Large portfolios and claims development

Government

National demographic and social protection projections

International infrastructure

Independent multinational and distributed actuarial workloads

The crate shall support streaming populations, cohort aggregation, lazy projections, partitioned workloads, configurable simulation budgets, cancellation, incremental calculation and memory-aware processing.

No arbitrary hardcoded limit shall restrict the number of lives, claims, cohorts, tables, projection periods, scenarios or organisations.

Actual computational and representation constraints must be respected.

### 53\. Concurrency and resilience

| Condition                          | Required behaviour                            |
| ---------------------------------- | --------------------------------------------- |
| Concurrent calculations            | Independent immutable inputs                  |
| Assumption update during execution | Preserve original snapshot                    |
| Mortality table replacement        | Preserve original table version               |
| Failed cohort calculation          | Isolate affected calculation                  |
| Resource exhaustion                | Controlled termination                        |
| Simulation interruption            | Explicit incomplete result                    |
| Cancellation                       | Preserve execution status                     |
| Parallel aggregation               | Deterministic or declared numerical semantics |
| Organisation failure               | No cross-organisation propagation             |
| Recovery                           | Existing runtime and storage contracts        |

Actuarial shall not implement its own database, distributed scheduler, synchronisation engine or general-purpose recovery system.

### 54\. Security architecture

All crate-owned Rust shall enforce:

```rust
#![forbid(unsafe_code)]
```

| Threat                         | Required protection                           |
| ------------------------------ | --------------------------------------------- |
| Manipulated mortality tables   | Validated provenance and integrity references |
| Malicious assumption changes   | Immutable approved snapshots                  |
| Excessive simulation requests  | Execution budgets                             |
| Invalid probability values     | Strict validation                             |
| Malicious model definitions    | Approved model registry                       |
| Sensitive data leakage         | Minimum-input contracts                       |
| Calculation tampering          | Canonical evidence                            |
| Hidden model changes           | Versioned mathematical methods                |
| Unauthorised benefit decisions | Existing security enforcement                 |
| Cross-organisation access      | Existing tenancy isolation                    |

The crate must not duplicate cryptography, identity, RBAC, ABAC, zero-trust enforcement or key management.

### 55\. Vimbai Intelligence integration

Actuarial shall provide deterministic mathematical intelligence without requiring generative AI.

| Intelligence capability                 | Actuarial contribution          |
| --------------------------------------- | ------------------------------- |
| Identify pension funding gaps           | Funding projections             |
| Detect unusual claims experience        | Actual-to-expected calculations |
| Explain premium changes                 | Assumption attribution          |
| Identify longevity exposure             | Longevity projections           |
| Detect inconsistent benefit assumptions | Validation                      |
| Identify reserve uncertainty            | Claims development models       |
| Explain demographic changes             | Population projections          |
| Detect outdated mortality assumptions   | Registry diagnostics            |
| Compare future obligations              | Scenario calculations           |
| Identify excessive model sensitivity    | Sensitivity analysis            |

Intelligence shall explain the mathematical evidence and assumptions behind its findings.

It must not invent actuarial assumptions or silently approve consequential decisions.

### 56\. Multimodal and OCR+ integration

Multimodal and OCR+ may extract candidate inputs from pension statements, actuarial reports, insurance documents, mortality tables, handwritten records, claims schedules and employee benefit documents.

The Actuarial crate shall validate the extracted mathematical relationships.

For example, an extracted mortality table may contain inconsistent survivor counts or invalid death probabilities.

Actuarial shall identify those inconsistencies.

OCR, document recognition and source-document storage shall remain outside the crate.

### 57\. Universal Book integration

| Vimbai Book                | Actuarial applications                         |
| -------------------------- | ---------------------------------------------- |
| Personal                   | Retirement and annuity projections             |
| Household                  | Long-term financial protection planning        |
| Community                  | Mutual benefit and risk-pool projections       |
| Sole Trader                | Long-term financial protection                 |
| Company                    | Employee benefit obligations                   |
| Government                 | Social security and public pension projections |
| Nonprofit                  | Long-term beneficiary obligations              |
| Insurance Institution      | Premium, reserve and loss mathematics          |
| Pension Institution        | Benefit and funding calculations               |
| Agricultural Organisation  | Insurance exposure projections                 |
| International Organisation | Multinational benefit obligations              |
| Future Books               | Reuse applicable actuarial foundations         |

The foundation must remain independent of Book-specific workflows and commercial subscription policies.

### 58\. Ledger Core non-duplication

The inspected Ledger Core public interface exposes double-entry validation, hash-chain functionality and reversal validation.

Actuarial shall not reproduce these capabilities.

| Capability                              | Actuarial ownership |
| --------------------------------------- | ------------------- |
| Calculate mortality probability         | Yes                 |
| Calculate expected insurance losses     | Yes                 |
| Calculate pension obligations           | Yes                 |
| Calculate actuarial reserve estimates   | Yes                 |
| Project uncertain benefit cash flows    | Yes                 |
| Construct authoritative journal entries | No                  |
| Validate double-entry transactions      | No                  |
| Maintain actual financial balances      | No                  |
| Maintain ledger hash chains             | No                  |
| Reverse ledger transactions             | No                  |
| Enforce ledger immutability             | No                  |
| Implement transaction atomicity         | No                  |
| Implement ledger recovery               | No                  |

Actuarial estimates financial consequences. Ledger Core protects authoritative financial recording.

### 59\. Error architecture

```text
ActuarialError
├── InvalidAge
├── InvalidDuration
├── InvalidExposure
├── InvalidProbability
├── InvalidHazardRate
├── InvalidLifeCount
├── InvalidEventCount
├── InvalidLifeTable
├── InvalidMortalityTable
├── InvalidSurvivalCurve
├── InvalidTransitionMatrix
├── InvalidAssumption
├── InvalidPopulation
├── InvalidCohort
├── InvalidBenefit
├── InvalidCoverage
├── InvalidClaimsTriangle
├── InvalidPremiumBasis
├── InvalidReserveBasis
├── InvalidPensionBasis
├── InvalidModelDomain
├── MissingAssumption
├── MissingLifeTable
├── MissingPopulationData
├── MissingExposureData
├── MissingDiscountBasis
├── InsufficientExperience
├── UnsupportedPopulation
├── UnsupportedModel
├── UnknownModelVersion
├── IncompatibleAssumptions
├── CurrencyMismatch
├── TemporalMismatch
├── ProbabilityReconciliationFailure
├── PopulationReconciliationFailure
├── CashFlowReconciliationFailure
├── InvalidExtrapolation
├── CalibrationFailure
├── ModelInstability
├── NumericalFailure
├── PrecisionLoss
├── ConvergenceFailure
├── SimulationIncomplete
├── ResourceBudgetExceeded
├── ExecutionCancelled
├── PrivacyContractViolation
├── DatasetIntegrityFailure
└── CompatibilityFailure
```

Errors shall be typed, machine-readable and localisable.

A missing result must never be represented as a successful zero estimate.

### 60\. Existing implementation migration

### 60.1 Pension implementations

The following existing files require coordinated reconciliation:

```text
calculations/equity_payroll/src/pension.rs

calculations/group_accounting/src/pension.rs
```

| Existing responsibility                 | Required destination     |
| --------------------------------------- | ------------------------ |
| Underlying mortality assumptions        | Actuarial                |
| Projected future benefit calculations   | Actuarial                |
| Actuarial gain and loss estimation      | Actuarial                |
| Reusable monetary arithmetic            | Financial Mathematics    |
| Defined-benefit accounting roll-forward | Accounting               |
| Plan asset accounting                   | Accounting               |
| Pension expense recognition             | Accounting               |
| OCI classification                      | Accounting               |
| Balance sheet presentation              | Accounting and Reporting |
| Existing response compatibility         | Existing adapters        |

The existing pension accounting formulas must not simply be copied into Actuarial.

The duplicate accounting roll-forward implementations require a separate Accounting reconciliation.

### 60.2 Payroll benefits

```text
domains/payroll/src/benefits.rs
```

Payroll shall retain plan administration, employee enrolment, actual contributions, leave accrual and benefit records.

Actuarial shall provide projections of long-term benefit obligations.

Hardcoded benefit and leave classifications must be addressed within the owning domain and shared classification architecture.

### 60.3 Insurance claims

```text
domains/finance/src/insurance_claims.rs
```

Existing claims records and settlement workflows shall remain in the owning domain.

Actuarial shall provide expected loss, claims development, coverage effects and reserve estimates.

The existing fixed retrieval limit must be addressed by the owning service and storage contracts.

### 60.4 Shared mathematics

```text
common/src/normal.rs
common/src/numbers.rs
common/src/money.rs
common/src/dates.rs
```

Generic probability distributions shall be reconciled with Statistics.

Financial pricing models shall be reconciled with Valuation.

Financial arithmetic shall be reconciled with Financial Mathematics.

Temporal arithmetic shall be reconciled with Calendar.

The authoritative Money implementation shall be preserved.

### 61\. Mandatory mathematical invariants

| Invariant               | Requirement                                                                           |
| ----------------------- | ------------------------------------------------------------------------------------- |
| Probability validity    | Probabilities remain within their mathematical domain                                 |
| Life table consistency  | Survivor and death relationships reconcile                                            |
| Survival monotonicity   | Survival does not increase over time for the same initial cohort and event definition |
| Exposure integrity      | Exposure quantities retain explicit units                                             |
| Transition consistency  | Valid transition probability or intensity constraints                                 |
| Population conservation | Movements reconcile under the declared demographic model                              |
| Monetary integrity      | No unintended precision loss                                                          |
| Currency consistency    | Compatible currencies or explicit conversion                                          |
| Assumption integrity    | Missing assumptions are not invented                                                  |
| Historical integrity    | Model and dataset versions preserved                                                  |
| Numerical integrity     | Approximation limitations disclosed                                                   |
| Uncertainty integrity   | Estimates are not represented as certain outcomes                                     |
| Privacy integrity       | Minimum necessary data                                                                |
| Ledger isolation        | No direct mutation of authoritative financial records                                 |

### 62\. Mandatory regression tests

| Test                                    | Expected behaviour                        |
| --------------------------------------- | ----------------------------------------- |
| Actual pension asset return equals zero | Preserve zero                             |
| Actual pension asset return missing     | Explicit missing-input treatment          |
| Mortality probability above one         | Reject                                    |
| Negative mortality probability          | Reject                                    |
| Valid hazard rate above one             | Accept where mathematically applicable    |
| Missing mortality table                 | Explicit error                            |
| Invalid life table survivor sequence    | Reject                                    |
| Unknown age convention                  | Reject                                    |
| Missing terminal-age treatment          | Explicit limitation                       |
| Inconsistent claims triangle            | Reject                                    |
| Missing claims observation              | Preserve missing status                   |
| Observed claim amount equals zero       | Preserve zero                             |
| Undefined funding ratio                 | Explicit undefined result                 |
| Invalid transition matrix               | Reject                                    |
| Non-convergent calibration              | Explicit failure                          |
| Incomplete simulation                   | Never label complete                      |
| Stale mortality dataset                 | Explicit diagnostic                       |
| Historical assumption change            | Preserve previous result basis            |
| Monetary amount beyond f64 precision    | Preserve authoritative Money              |
| Cross-organisation dataset access       | Existing security controls prevent access |

### 63\. Testing and verification architecture

| Test category        | Required coverage                               |
| -------------------- | ----------------------------------------------- |
| Unit tests           | Every actuarial operation                       |
| Reference tests      | Independently calculated examples               |
| Differential tests   | Approved independent actuarial implementations  |
| Property tests       | Mathematical invariants                         |
| Mortality tests      | Age, period and cohort relationships            |
| Life table tests     | Table consistency                               |
| Survival tests       | Probability and hazard relationships            |
| Pension tests        | Benefit attribution and obligation calculations |
| Reserving tests      | Claims development and uncertainty              |
| Credibility tests    | Exposure-weighted estimation                    |
| Reinsurance tests    | Retained and transferred losses                 |
| Stochastic tests     | Reproducibility and convergence                 |
| Calibration tests    | Fit and out-of-sample behaviour                 |
| Privacy tests        | Minimum-data and disclosure contracts           |
| Regression tests     | Existing inherited weaknesses                   |
| Fuzz tests           | Malformed and adversarial inputs                |
| Concurrency tests    | Independent calculations                        |
| Offline tests        | No mandatory network dependencies               |
| Scale tests          | Large populations and claims portfolios         |
| Integration tests    | Existing Vimbai consumers                       |
| Cross-platform tests | Declared numerical reproducibility              |

Actuarial correctness requires mathematical and professional validation, not merely successful compilation.

### 64\. Proposed implementation sequence

| Phase | Required work                                            |
| ----- | -------------------------------------------------------- |
| ACT1  | Complete repository governance inspection                |
| ACT2  | Complete existing actuarial-related source audit         |
| ACT3  | Complete consumer dependency audit                       |
| ACT4  | Approve crate responsibility boundaries                  |
| ACT5  | Reconcile Statistics and Financial Mathematics contracts |
| ACT6  | Define actuarial primitives                              |
| ACT7  | Define assumption contracts                              |
| ACT8  | Define population and exposure contracts                 |
| ACT9  | Implement life table architecture                        |
| ACT10 | Implement mortality mathematics                          |
| ACT11 | Implement survival mathematics                           |
| ACT12 | Implement longevity mathematics                          |
| ACT13 | Implement morbidity mathematics                          |
| ACT14 | Implement multiple-state models                          |
| ACT15 | Implement life contingencies                             |
| ACT16 | Implement commutation functions                          |
| ACT17 | Implement life-contingent annuities                      |
| ACT18 | Implement life insurance mathematics                     |
| ACT19 | Implement general insurance models                       |
| ACT20 | Implement frequency-severity models                      |
| ACT21 | Implement coverage mathematics                           |
| ACT22 | Implement premium mathematics                            |
| ACT23 | Implement reserve mathematics                            |
| ACT24 | Implement claims development                             |
| ACT25 | Implement credibility mathematics                        |
| ACT26 | Implement reinsurance mathematics                        |
| ACT27 | Implement pension benefit models                         |
| ACT28 | Implement actuarial cost methods                         |
| ACT29 | Implement pension funding mathematics                    |
| ACT30 | Implement actuarial remeasurement                        |
| ACT31 | Implement employee benefit models                        |
| ACT32 | Implement demographic projections                        |
| ACT33 | Implement social protection mathematics                  |
| ACT34 | Implement experience studies                             |
| ACT35 | Implement model calibration                              |
| ACT36 | Implement stochastic projections                         |
| ACT37 | Implement uncertainty and sensitivity                    |
| ACT38 | Implement registry and historical snapshots              |
| ACT39 | Implement provenance and reproducibility                 |
| ACT40 | Implement model governance contracts                     |
| ACT41 | Establish privacy and security verification              |
| ACT42 | Integrate existing pension consumers                     |
| ACT43 | Integrate Payroll and Insurance consumers                |
| ACT44 | Integrate Accounting and Valuation                       |
| ACT45 | Verify Ledger Core isolation                             |
| ACT46 | Complete scale and concurrency verification              |
| ACT47 | Complete independent actuarial validation                |
| ACT48 | Complete acceptance assessment                           |

Implementation shall proceed dependency-first and must not introduce placeholder mathematical engines.

### 65\. Acceptance targets

| Metric                                     | Target |
| ------------------------------------------ | ------ |
| Approved actuarial contract coverage       | 100%   |
| Applicable reference tests passing         | 100%   |
| Life table validation coverage             | 100%   |
| Probability validation coverage            | 100%   |
| Assumption provenance coverage             | 100%   |
| Historical model identification            | 100%   |
| Applicable reconciliation tests            | 100%   |
| Declared offline calculation support       | 100%   |
| Silent missing-assumption substitutions    | 0      |
| Fabricated successful estimates            | 0      |
| Undocumented approximation policies        | 0      |
| Duplicate Money implementations            | 0      |
| Duplicate statistical distribution engines | 0      |
| Duplicate financial mathematics engines    | 0      |
| Duplicate pension administration systems   | 0      |
| Duplicate accounting engines               | 0      |
| Duplicate Ledger Core implementations      | 0      |
| Unsafe crate-owned Rust                    | 0      |
| Arbitrary hardcoded business limits        | 0      |
| Mandatory external actuarial providers     | 0      |

These are acceptance targets, not achieved implementation results.

### 66\. Individual file design requirements

Every proposed file must receive a comprehensive design specification before D4 readiness is declared.

| Section             | Required information                  |
| ------------------- | ------------------------------------- |
| PURPOSE             | Reason for existence                  |
| STATUS              | Current readiness                     |
| SCOPE               | Owned responsibilities                |
| NON_SCOPE           | Excluded responsibilities             |
| PUBLIC_CONTRACTS    | Types and interfaces                  |
| DEPENDENCIES        | Approved dependencies                 |
| INVARIANTS          | Mathematical guarantees               |
| DATA_MODEL          | Canonical representations             |
| FORMULAE            | Complete mathematical definitions     |
| ALGORITHMS          | Execution behaviour                   |
| ASSUMPTIONS         | Required actuarial assumptions        |
| MODEL_DOMAIN        | Applicable populations and conditions |
| NUMERICAL_SEMANTICS | Exactness and approximation           |
| UNCERTAINTY         | Model and parameter uncertainty       |
| TEMPORAL_SEMANTICS  | Effective and knowledge dates         |
| PRECISION_POLICY    | Numerical precision requirements      |
| ERROR_SEMANTICS     | Explicit failures                     |
| PRIVACY             | Sensitive information boundaries      |
| SECURITY            | Trust boundaries                      |
| CONCURRENCY         | Execution guarantees                  |
| RESOURCE_MANAGEMENT | Resource budgets                      |
| PROVENANCE          | Data and model evidence               |
| INTEROPERABILITY    | External representations              |
| COMPATIBILITY       | Existing consumer contracts           |
| VERIFICATION        | Mathematical and actuarial validation |
| ACCEPTANCE_CRITERIA | Completion requirements               |
| FREEZE_CRITERIA     | Conditions for stable contracts       |

### 67\. D4 design readiness checklist

### Actuarial design acceptance

0/35

### 0%

Complete repository governance inspection

Complete existing source audit

Complete consumer audit

Approve acyclic dependency graph

Authoritative Money integration

Statistics integration

Financial Mathematics integration

Calendar integration

Canonical actuarial primitives

Assumption contracts

Population and exposure contracts

Life table specifications

Mortality specifications

Survival and longevity specifications

Morbidity specifications

Multiple-state models

Life-contingent mathematics

Insurance loss models

Premium and reserve models

Claims development models

Credibility and reinsurance models

Pension and employee benefit models

Demographic projections

Social protection projections

Stochastic reproducibility

Uncertainty and sensitivity contracts

Actuarial registry and provenance

Privacy and model governance

Historical reproducibility

Existing implementation migration

Accounting and Valuation integration

Ledger Core isolation

Individual file specifications

Independent actuarial review

Independent D4 acceptance

Future verification checklist. Manual selection does not constitute independent verification.

### 68\. Expanded common foundation architecture

```text
rust/crates/common/
│
├── Cargo.toml
│
├── currency/
├── financial_instruments/
├── units/
├── commodities/
├── jurisdiction/
├── calendar/
├── classification/
├── standards/
├── market_data/
├── valuation/
├── financial_math/
│
├── actuarial/
│   ├── Cargo.toml
│   ├── README.md
│   ├── ACTUARIAL-DESIGN.md
│   ├── src/
│   ├── data/
│   ├── docs/
│   ├── tests/
│   └── benches/
│
├── src/
│   ├── clock.rs
│   ├── currencies.rs
│   ├── dates.rs
│   ├── document_money.rs
│   ├── fx.rs
│   ├── hash.rs
│   ├── ids.rs
│   ├── iso_currencies.rs
│   ├── ledger.rs
│   ├── lib.rs
│   ├── money.rs
│   ├── normal.rs
│   └── numbers.rs
│
└── tests/
```

This is the proposed expanded structure, not the currently implemented repository structure.

### 69\. Progress across the 15 common foundation crates

Foundation design coverage, including this document

### 12 of 15 — 80%

Currency

In repository

Financial Instruments

In repository

Units

In repository

Commodities

In repository

Jurisdiction

In repository

Calendar

In repository

Classification

In repository

Standards

In repository

Market Data

In repository

Valuation

In repository

Financial Mathematics

In repository

Actuarial

Design drafted

Economic Events

Remaining

Contracts

Remaining

Statistics

Remaining

Eleven preceding design documents are verified in the repository. Actuarial is drafted here. This measures design coverage, not implementation readiness.

The remaining common foundations are:

| Number | Crate            | Responsibility                                     |
| ------ | ---------------- | -------------------------------------------------- |
| 13     | economic_events/ | Universal economic event definitions               |
| 14     | contracts/       | Shared contractual rights and obligations          |
| 15     | statistics/      | Universal statistical and quantitative mathematics |

### 70\. Repository verification and outstanding work

| Verification item                           | Status              |
| ------------------------------------------- | ------------------- |
| Actual repository accessed                  | Verified            |
| Repository commit pinned                    | Verified            |
| Common directory                            | Complete listing    |
| Eleven preceding design documents           | Verified present    |
| Actuarial directory                         | Not present         |
| Calculations directory                      | Recursively listed  |
| Domains directory                           | Recursively listed  |
| Equity Payroll pension source               | Partially inspected |
| Group Accounting pension source             | Partially inspected |
| Payroll benefits source                     | Partially inspected |
| Finance insurance claims source             | Partially inspected |
| Common normal mathematics                   | Partially inspected |
| IFRS provisions source                      | Partially inspected |
| Ledger Core public interface                | Fully inspected     |
| Financial Mathematics design                | Partially inspected |
| Repository AGENTS.md                        | Partially inspected |
| Complete consumer audit                     | Outstanding         |
| Final dependency reconciliation             | Outstanding         |
| Actuarial dataset acquisition and licensing | Outstanding         |
| Individual file design specifications       | Outstanding         |
| Independent professional validation         | Outstanding         |
| D4 readiness                                | Not achieved        |
| Repository modifications                    | None                |

The proposed directory structure, package name, mathematical model families, public contracts and migration destinations are architectural decisions introduced in this document.

The source-reading operations returned bounded portions of several files. Therefore, this is a repository-grounded comprehensive architectural draft, not a claim that every relevant source file has been fully audited.

### 71\. Ultimate institutional architecture

Currency

What monetary denomination exists?

Units

How is the quantity measured?

Calendar

What temporal conventions apply?

Financial Instruments

What financial instrument exists?

Market Data

What economic conditions were observed?

Financial Mathematics

How are financial quantities calculated?

Statistics

How are probabilities and statistical quantities calculated?

Actuarial

What are the mathematical financial consequences of uncertain future events?

Valuation

What is the economic resource or obligation worth?

Accounting

How should the financial consequences be recognised and reported?

Ledger Core

How is authoritative financial recording protected?

### 72\. Ultimate objective

The `vimbai_actuarial` crate shall become Vimbai's universal actuarial mathematical foundation.

It shall enable Vimbai to evaluate uncertain financial consequences across human lifetimes, insurance portfolios, employee benefit arrangements, pension systems, communities, national populations and international institutions.

It shall support calculations ranging from one person's retirement projection to the long-term actuarial evaluation of national social security systems.

Every calculation shall preserve its assumptions, mathematical methodology, uncertainty, provenance and historical reproducibility.

The foundation shall remain independent of commercial insurance administration, pension administration, banking, investment execution, accounting recognition and authoritative ledger recording.

One authoritative actuarial foundation. Universal mathematical coverage. Explicit uncertainty. No duplicated financial engines. No fabricated actuarial estimates. No compromise to Ledger Core integrity.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/actuarial/ACTUARIAL-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md#L17). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: The actuarial model identity includes its declared observation kind and assumptions; a missing datum cannot adopt a numeric zero merely because the legacy consumer has a zero fallback. See [D144-A](ACTUARIAL-ACCEPTANCE-144.md#d144-a) (proposed NotRun).

File-specific proposed acceptance (NotRun): In the proposed owner suite D144-A, retain the original case and compare one synthetic model with a recorded zero to one with absent observation; the two input qualification statuses must differ and neither changes the legacy pension record.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev144: Actuarial file-level contracts

[Acceptance and implementation gates](ACTUARIAL-ACCEPTANCE-144.md): all 733 mapped Rust targets have colocated companion designs. Existing Common and Calculations behavior is preserved; runtime acceptance is NotRun.

---

## Reconciled requirements

This design has a second half: [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md). Read both before implementing. This file governs scope, file paths and module layout; the second half adds requirements, interfaces and acceptance cases. A binding ADR outranks both. Where the two halves disagree and no ADR settles it, record the conflict and stop.


---

## How the two halves fit together

Compared on 2026-12-26. This section settles where this design and [RECONCILED-REQUIREMENTS.md](RECONCILED-REQUIREMENTS.md) differ. Read it
first: where it speaks, it governs both. The rules shared by all sixteen specialists are in
[COMMON-DESIGN.md](../COMMON-DESIGN.md), under "Rules for the sixteen specialists".

### Where each requirement goes

This design's file layout stands. The other half names some files that are not in it. Each such requirement (FC) goes to the files on the
right, under `src/`, and is not a file to create. The first file listed holds the function; the others hold the types and checks it uses.

| Requirement | Named in the other half as | Belongs to |
| --- | --- | --- |
| FC-346 | `annuities/life_contingent.rs` | `annuities/annuity_factor.rs`, `annuities/contingent_annuity_due.rs`, `annuities/contingent_annuity_immediate.rs` |
| FC-348 | `assumptions/editions.rs` | `assumptions/assumption_set.rs`, `assumptions/assumption_versioning.rs`, `assumptions/assumption_snapshot.rs` |
| FC-350 | `cash_flows/contingencies.rs` | `cash_flows/expected_cash_flow.rs`, `cash_flows/contingent_cash_flow_series.rs`, `life_contingencies/contingent_cash_flow.rs` |
| FC-352 | `experience/assumption_changes.rs` | `experience/actual_expected.rs`, `experience/experience_variance.rs`, `assumptions/assumption_comparison.rs` |
| FC-355 | `life_tables/validation.rs` | `life_tables/table_validation.rs`, `validation/life_table.rs` |
| FC-358 | `models/projection.rs` | `transitions/transition_projection.rs`, `transitions/state_occupancy.rs` |
| FC-359 | `results/assurance.rs` | `provenance/reproducibility_manifest.rs`, `provenance/verification_evidence.rs`, `results/result_validation.rs` |
| FC-362 | `survival/transitions.rs` | `survival/survival_probability.rs`, `survival/conditional_survival.rs`, `transitions/transition_probability.rs`, `transitions/transition_validation.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Projections | `execution/` describes the steps. The Worker app runs them |
| Several ways to leave a group | Death, leaving and retiring in one year share one starting group: chances of 0.2 and 0.3 leave 0.5, not 0.56 |
| Mortality table missing | "Unavailable". No table is ever assumed |
| Discounting and probability | From Financial Mathematics and Statistics |

### Still open

- Mortality tables and their licences are not chosen.

No test named in this design has been run.
