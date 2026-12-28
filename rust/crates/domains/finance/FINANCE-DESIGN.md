**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI FINANCE

### Comprehensive financial management, financial planning and decision-support design specification

Vimbai Finance shall become a comprehensive financial management and decision-support domain capable of serving individuals, households, communities, businesses, governments and international organisations.

Its primary responsibility shall be helping users understand their financial position, evaluate financial decisions, manage financial commitments, assess financing alternatives and plan their financial future.

It shall expand the existing finance crate without creating a competing accounting system, ledger, treasury engine, investment platform, budgeting engine or financial calculation library.

| Property                    | Specification                                             |
| --------------------------- | --------------------------------------------------------- |
| Repository                  | Benwellonedge28/Vimbai                                    |
| Location                    | rust/crates/domains/finance/                              |
| Classification              | Financial business domain                                 |
| Language                    | Safe Rust                                                 |
| Architecture                | Modular, extensible and configurable                      |
| Design readiness target     | D4                                                        |
| Deployment                  | Offline, embedded, self-hosted, distributed and federated |
| Monetary authority          | Existing common monetary types                            |
| Financial posting authority | Existing ledger kernel                                    |
| Scalability                 | Individuals through multinational organisations           |
| Processing                  | Continuous, event-driven and on demand                    |

### PART I — EXISTING REPOSITORY

### 1\. Verified repository structure

I have inspected the actual finance directory through the Repository Manager.

Verified commit: `a90b1b70a2c5e2d3646785c244199f164c53ceac`

The existing finance crate contains 12 Rust source files.

```text
rust/crates/domains/finance/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── continue_shutdown.rs
    ├── discounting.rs
    ├── insurance_claims.rs
    ├── internal_rate_return.rs
    ├── investment_monitoring.rs
    ├── net_present_value.rs
    ├── payback_period.rs
    ├── personal_dates.rs
    ├── personal_finance.rs
    ├── personal_money.rs
    └── trade_finance.rs
```

[View the verified finance crate](https://github.com/Benwellonedge28/Vimbai/tree/a90b1b70a2c5e2d3646785c244199f164c53ceac/rust/crates/domains/finance).

The existing implementation shall be preserved and progressively reorganised, with explicit responsibility boundaries and migration contracts for each existing source file.

### 2\. Existing package and dependencies

The actual `Cargo.toml` contains:

```toml
[package]
name = "vimbai_service_finance"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name shall be retained.

The crate already prohibits unsafe Rust and uses `vimbai_common::Money`.

Its current package description refers primarily to insurance claims, although its actual responsibilities are considerably broader. The description should be updated following architectural reconciliation.

### 3\. Verified existing functionality

I inspected the complete manifest, complete `lib.rs` and opening implementation sections of all 11 remaining source files.

| Existing file            | Verified responsibility                                                                |
| ------------------------ | -------------------------------------------------------------------------------------- |
| continue_shutdown.rs     | Financial evaluation of continuing or shutting down operations                         |
| discounting.rs           | Shared discounting arithmetic                                                          |
| insurance_claims.rs      | Insurance claim registration and settlement calculation                                |
| internal_rate_return.rs  | IRR calculation and investment decisions                                               |
| investment_monitoring.rs | Investment portfolios, holdings and performance history                                |
| net_present_value.rs     | NPV, profitability index and project comparison                                        |
| payback_period.rs        | Investment recovery periods                                                            |
| personal_dates.rs        | Civil dates and recurring financial schedules                                          |
| personal_finance.rs      | Recurring bills, income, debt repayment and investment transactions                    |
| personal_money.rs        | Personal taxation, savings goals, income sources and financial summaries               |
| trade_finance.rs         | Letters of credit, guarantees, documentary collections, advance payments and factoring |

### 4\. Verified weaknesses requiring correction

The following behaviours are explicitly documented in the existing source.

| Existing behaviour                                                        | Required production treatment                                              |
| ------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Default personal tax bands of 0%, 15%, 25% and 35%                        | Resolve authoritative jurisdiction-specific taxation rules                 |
| Fixed trade-finance fee percentages                                       | Use actual instrument terms and provider quotations                        |
| Trade-finance risk determined solely by instrument value                  | Consume authoritative risk assessments                                     |
| Four fixed investment risk-tolerance categories                           | Support configurable risk profiles through the risk domain                 |
| Monthly income totals ignore income frequency                             | Normalise using actual income schedules                                    |
| Debt-to-income calculation uses outstanding debt against annual income    | Distinguish debt-to-income, debt-service and debt-to-income-stock measures |
| IRR negative and positive results use inconsistent percentage conventions | Introduce explicit rate units                                              |
| IRR search uses fixed reset thresholds                                    | Use configurable numerical policies and convergence evidence               |
| Discounting publishes monetary values rounded to cents                    | Apply authoritative currency and monetary precision policies               |
| Recurring dates use an inherited day-28 convention                        | Support explicit end-of-month and calendar policies                        |
| Debt interest assumes a 365-day basis                                     | Support contractual day-count conventions                                  |
| Insurance claim coverage and deductible are accepted from request data    | Resolve authoritative policy terms                                         |
| Trade-finance settlement moves instrument status                          | Require authoritative settlement evidence                                  |
| NPV comparison excludes zero-rate projects                                | Support mathematically valid zero-rate scenarios                           |

These inherited behaviours must be corrected through versioned contracts rather than silently rewriting historical records.

### 5\. Architectural consolidation requirement

The existing finance crate currently contains responsibilities that overlap with specialised financial domains.

The correct solution is not to remove useful capabilities. It is to establish one authoritative implementation for each responsibility and allow Finance to consume those capabilities through appropriate contracts.

Finance should become the financial decision-making and financial management domain, rather than the owner of every financial operation in Vimbai.

### 6\. Verified overlapping components

Further repository inspection confirms that the following calculation implementations already exist:

```text
rust/crates/calculations/
├── capital_valuation/
│   └── src/
│       ├── acquisition_financing.rs
│       ├── allocation.rs
│       ├── appraisal.rs
│       ├── capital_budgeting.rs
│       ├── capital_returns.rs
│       ├── corporate_events.rs
│       ├── dcf.rs
│       ├── growth.rs
│       ├── irr.rs
│       ├── merger.rs
│       ├── payback.rs
│       ├── risk_return.rs
│       ├── time_value.rs
│       └── valuation.rs
├── budgeting/
├── cost_accounting/
├── advisory/
├── assurance/
├── equity_payroll/
└── group_accounting/
```

This confirms that Finance must not develop another independent capital valuation engine.

The existing ledger kernel also contains:

```text
rust/crates/kernel/
├── ledger-core/
│   └── src/
│       ├── analytics.rs
│       ├── double_entry.rs
│       ├── hash_chain.rs
│       ├── reversal.rs
│       └── lib.rs
└── ledger-services/
    └── src/
        ├── accounts.rs
        ├── control_account.rs
        ├── double_entry.rs
        ├── integrity.rs
        ├── state_machine.rs
        └── lib.rs
```

Finance shall consume authoritative financial information and calculation results without duplicating these components.

### 7\. Non-duplication and ownership boundaries

The repository also confirms the presence of separate investment, insurance, liabilities, ownership, risk, taxation, treasury, pensions, banking, budgeting and analytics directories.

Their existence must be respected when expanding Finance.

| Existing component             | Responsibility outside Finance                                               |
| ------------------------------ | ---------------------------------------------------------------------------- |
| kernel/ledger-core             | Financial transaction invariants and ledger integrity                        |
| kernel/ledger-services         | Ledger-facing services and account resolution                                |
| common                         | Shared money, identifiers and financial primitives                           |
| domains/accounting             | Financial recognition, accounting principles and statements                  |
| domains/analytics              | General financial analytics and benchmarking                                 |
| domains/assets                 | Asset lifecycle and asset registers                                          |
| domains/banking                | Banking operations and bank account integration                              |
| domains/budgeting              | Budget lifecycle, budget control and forecasts                               |
| domains/costing                | Cost accounting and cost management                                          |
| domains/equity                 | Issuer-side capital and equity instruments                                   |
| domains/ownership              | Authoritative ownership responsibilities, subject to contract reconciliation |
| domains/insurance              | Insurance policies, claims and settlement eligibility                        |
| domains/investment             | Portfolios, investment holdings and investment transactions                  |
| domains/liabilities            | Liability and debt records                                                   |
| domains/pensions               | Pension administration                                                       |
| domains/risk                   | Financial and operational risk assessment                                    |
| domains/taxation               | Tax determination and applicable tax rules                                   |
| domains/treasury               | Liquidity, funding execution and treasury debt management                    |
| domains/payables               | Payable obligations                                                          |
| domains/receivables            | Receivable obligations                                                       |
| domains/payments               | Payment-related records and execution contracts                              |
| domains/reporting              | General reporting and presentation                                           |
| domains/compliance             | Regulatory compliance                                                        |
| domains/security               | Security policy and enforcement                                              |
| domains/automation             | Automated workflows                                                          |
| calculations/capital_valuation | NPV, IRR, payback, valuation and capital allocation algorithms               |
| calculations/cost_accounting   | Relevant costing and operational decision calculations                       |
| calculations/budgeting         | Budgeting and forecasting algorithms                                         |
| Application                    | Cross-domain orchestration                                                   |
| Runtime                        | Execution, scheduling, concurrency and operational recovery                  |
| Database adapters              | Storage, transaction isolation and durability                                |

The directory existence is verified. The final ownership contracts still require reconciliation with each component's complete implementation.

### PART II — TARGET FINANCE ARCHITECTURE

### 8\. Purpose and responsibilities

Finance shall own the following business capabilities:

* Financial plans and financial objectives.

* Financial commitments and recurring financial arrangements.

* Financial affordability and financial capacity assessments.

* Capital investment proposals and business cases.

* Financing requirements and financing alternatives.

* Financial decision records and recommendations.

* Financial scenario management.

* Financial restructuring plans.

* Trade-finance arrangements.

* Financial goal management.

* Financial sustainability assessments.

* Financial strategy and financial policy.

* Financial decision monitoring.

* Personal, household, organisational and public-sector financial management.

It shall consume recognised financial facts from other components rather than maintain another authoritative record of those facts.

### 9\. Supported users and institutions

| Book or organisation       | Finance capabilities                                               |
| -------------------------- | ------------------------------------------------------------------ |
| Personal                   | Financial goals, commitments, affordability and financial planning |
| Household                  | Shared obligations, family financial plans and savings objectives  |
| Community                  | Contribution sustainability and project financing                  |
| Sole trader                | Business affordability, financing and project decisions            |
| Partnership                | Financial strategy and capital requirements                        |
| Small business             | Financial planning, borrowing decisions and capital appraisal      |
| Large enterprise           | Capital allocation, financing strategy and restructuring           |
| Cooperative                | Member-related financial sustainability                            |
| Non-profit                 | Funding sustainability and programme financial decisions           |
| Government                 | Public investment appraisal and fiscal sustainability              |
| Financial institution      | Internal financial planning and financing analysis                 |
| International organisation | Multi-currency and multi-jurisdiction financial planning           |

### 10\. Architectural model

Vimbai Books and financial workspaces

Personal · Household · Community · Enterprise · Government

Application orchestration

### Vimbai Finance

Financial strategy and planning

Financial goals and commitments

Capital investment appraisal

Financing and trade finance

Financial decisions and scenarios

Financial sustainability and monitoring

Accounting

Capital valuation

Treasury

Budgeting

Risk

Investment

Liabilities

Taxation

Authoritative ledger and storage infrastructure

The arrows represent logical interactions through approved contracts and application orchestration, not unrestricted direct dependencies between domain crates.

### 11\. Fundamental architectural principles

| Principle             | Requirement                                                |
| --------------------- | ---------------------------------------------------------- |
| Financial correctness | Authoritative and reconciled financial inputs              |
| Exactness             | Exact monetary representation                              |
| Determinism           | Reproducible financial decisions                           |
| Explainability        | Every recommendation has supporting evidence               |
| Independence          | No duplicate ledger or accounting engine                   |
| Configurability       | No arbitrary hardcoded financial assumptions               |
| Extensibility         | New financial products and decision models                 |
| Privacy               | Local processing wherever appropriate                      |
| Sovereignty           | Independent self-hosted operation                          |
| Resilience            | Recoverable financial workflows                            |
| Scalability           | Resource-aware processing                                  |
| Temporal correctness  | Effective-date and historical financial analysis           |
| Transparency          | Distinguish actual, estimated and hypothetical information |
| Security              | Authoritative access and approval decisions                |

### PART III — COMPREHENSIVE DIRECTORY STRUCTURE

### 12\. Crate root

```text
rust/crates/domains/finance/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── FINANCE-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

The following directories are proposed expansions, not claims that they already exist.

### 13\. Foundation and domain contracts

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── context.rs
│   ├── scope.rs
│   ├── invariants.rs
│   ├── effective_date.rs
│   ├── financial_horizon.rs
│   ├── assumptions.rs
│   ├── uncertainty.rs
│   ├── version.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── financial_plan.rs
│   ├── financial_objective.rs
│   ├── financial_commitment.rs
│   ├── financial_proposal.rs
│   ├── financial_decision.rs
│   ├── financial_scenario.rs
│   ├── financing_requirement.rs
│   ├── financial_constraint.rs
│   ├── financial_outcome.rs
│   └── status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── financial_fact_provider.rs
    ├── calculation_provider.rs
    ├── policy_provider.rs
    ├── evidence_provider.rs
    ├── approval_provider.rs
    └── operation_outcome.rs
```

Financial amounts shall reuse common monetary types. Rates, durations, probabilities and quantities must remain distinguishable from monetary amounts.

### 14\. Financial policy infrastructure

```text
src/policies/
├── mod.rs
├── registry.rs
├── resolution.rs
├── applicability.rs
├── versioning.rs
├── validation.rs
│
├── financial/
│   ├── mod.rs
│   ├── affordability_policy.rs
│   ├── borrowing_policy.rs
│   ├── financing_policy.rs
│   ├── capital_allocation_policy.rs
│   ├── financial_goal_policy.rs
│   └── sustainability_policy.rs
│
├── organisational/
│   ├── mod.rs
│   ├── approval_thresholds.rs
│   ├── financial_authority.rs
│   ├── expenditure_constraints.rs
│   └── financial_objectives.rs
│
└── jurisdiction/
    ├── mod.rs
    ├── applicability.rs
    ├── compliance_binding.rs
    ├── taxation_binding.rs
    └── financing_restrictions.rs
```

Financial policies shall be configurable, effective-dated and independently verifiable.

Finance shall not create another general-purpose compliance or policy evaluation engine.

### 15\. Financial planning

```text
src/planning/
├── mod.rs
├── plan.rs
├── plan_registry.rs
├── plan_scope.rs
├── planning_horizon.rs
├── plan_version.rs
├── assumptions.rs
├── constraints.rs
│
├── short_term/
│   ├── mod.rs
│   ├── immediate_requirements.rs
│   ├── upcoming_commitments.rs
│   └── financial_priorities.rs
│
├── medium_term/
│   ├── mod.rs
│   ├── financial_milestones.rs
│   ├── funding_requirements.rs
│   └── planned_obligations.rs
│
├── long_term/
│   ├── mod.rs
│   ├── strategic_objectives.rs
│   ├── capital_requirements.rs
│   ├── financial_independence.rs
│   └── sustainability.rs
│
├── integration/
│   ├── mod.rs
│   ├── budget_binding.rs
│   ├── forecast_binding.rs
│   ├── treasury_binding.rs
│   ├── investment_binding.rs
│   └── accounting_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── draft.rs
    ├── review.rs
    ├── approval_binding.rs
    ├── activation.rs
    ├── revision.rs
    └── retirement.rs
```

A financial plan establishes objectives, funding requirements and decisions.

A budget establishes planned financial allocations and budgetary controls.

These shall remain separate but interoperable.

### 16\. Financial goals

```text
src/goals/
├── mod.rs
├── goal.rs
├── goal_registry.rs
├── target.rs
├── target_date.rs
├── priority.rs
├── dependency.rs
│
├── funding/
│   ├── mod.rs
│   ├── funding_plan.rs
│   ├── contribution_plan.rs
│   ├── funding_gap.rs
│   └── allocation_binding.rs
│
├── progress/
│   ├── mod.rs
│   ├── recognised_progress.rs
│   ├── expected_progress.rs
│   ├── milestone.rs
│   ├── completion_estimate.rs
│   └── deviation.rs
│
├── categories/
│   ├── mod.rs
│   ├── emergency_fund.rs
│   ├── education.rs
│   ├── housing.rs
│   ├── retirement_binding.rs
│   ├── business_capital.rs
│   ├── debt_reduction.rs
│   └── custom_goal.rs
│
└── lifecycle/
    ├── mod.rs
    ├── creation.rs
    ├── activation.rs
    ├── adjustment.rs
    ├── suspension.rs
    └── completion.rs
```

Goal contributions must reference actual financial transactions where funds have genuinely been allocated.

A savings goal must not create fictitious cash or duplicate an account balance.

### 17\. Financial commitments and recurring arrangements

```text
src/commitments/
├── mod.rs
├── commitment.rs
├── commitment_registry.rs
├── commitment_terms.rs
├── commitment_status.rs
│
├── recurring/
│   ├── mod.rs
│   ├── arrangement.rs
│   ├── recurring_income.rs
│   ├── recurring_expense.rs
│   ├── subscription.rs
│   ├── recurring_contribution.rs
│   ├── recurrence_policy.rs
│   ├── due_occurrence.rs
│   ├── calendar_binding.rs
│   └── occurrence_identity.rs
│
├── contractual/
│   ├── mod.rs
│   ├── contract_reference.rs
│   ├── contractual_commitment.rs
│   ├── conditional_commitment.rs
│   ├── cancellation_terms.rs
│   └── renewal_terms.rs
│
├── obligations/
│   ├── mod.rs
│   ├── upcoming.rs
│   ├── overdue.rs
│   ├── payable_binding.rs
│   ├── receivable_binding.rs
│   └── settlement_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── modification.rs
    ├── suspension.rs
    ├── cancellation.rs
    └── reconciliation.rs
```

The existing recurring bill and income functionality shall be consolidated here.

Scheduling execution remains with runtime and automation. Recognised expenses, income and liabilities remain with accounting and the applicable domains.

### 18\. Income and financial resources

```text
src/income/
├── mod.rs
├── income_source.rs
├── source_registry.rs
├── source_classification.rs
├── expected_income.rs
├── income_frequency.rs
├── income_normalisation.rs
├── income_reliability.rs
├── variable_income.rs
├── seasonal_income.rs
├── recurring_income_binding.rs
├── recognised_income_binding.rs
├── taxation_binding.rs
└── reconciliation.rs
```

Income frequencies shall be correctly normalised.

Weekly, monthly, annual, irregular and seasonal income must not be treated as equivalent monthly amounts.

Finance owns the planning representation of income, not the authoritative revenue or income ledger.

### 19\. Financial affordability

```text
src/affordability/
├── mod.rs
├── assessment.rs
├── assessment_context.rs
├── available_resources.rs
├── committed_resources.rs
├── disposable_income.rs
├── discretionary_capacity.rs
├── essential_expenditure.rs
├── affordability_constraints.rs
│
├── borrowing/
│   ├── mod.rs
│   ├── repayment_capacity.rs
│   ├── debt_service_binding.rs
│   ├── borrowing_capacity.rs
│   ├── repayment_stress.rs
│   └── eligibility_evidence.rs
│
├── expenditure/
│   ├── mod.rs
│   ├── purchase_affordability.rs
│   ├── recurring_affordability.rs
│   ├── project_affordability.rs
│   └── opportunity_cost_binding.rs
│
└── resilience/
    ├── mod.rs
    ├── income_interruption.rs
    ├── expenditure_shock.rs
    ├── reserve_requirement.rs
    └── affordability_margin.rs
```

Affordability must consider commitments, essential expenditure, liquidity, uncertainty and existing obligations.

It must not assume that the entire available bank balance is available for discretionary spending.

### 20\. Debt planning and financial obligations

```text
src/debt_planning/
├── mod.rs
├── debt_reference.rs
├── debt_position_binding.rs
├── repayment_objective.rs
├── repayment_capacity.rs
│
├── strategies/
│   ├── mod.rs
│   ├── minimum_payment.rs
│   ├── highest_interest_first.rs
│   ├── smallest_balance_first.rs
│   ├── proportional_repayment.rs
│   ├── accelerated_repayment.rs
│   └── custom_strategy.rs
│
├── restructuring/
│   ├── mod.rs
│   ├── refinancing_proposal.rs
│   ├── consolidation_proposal.rs
│   ├── term_extension.rs
│   ├── repayment_modification.rs
│   └── comparison.rs
│
├── projections/
│   ├── mod.rs
│   ├── repayment_schedule_binding.rs
│   ├── interest_projection_binding.rs
│   ├── payoff_estimate.rs
│   ├── early_settlement.rs
│   └── sensitivity.rs
│
└── monitoring/
    ├── mod.rs
    ├── repayment_progress.rs
    ├── arrears_binding.rs
    ├── deviation.rs
    └── completion.rs
```

The existing personal debt functionality shall be reconciled with `domains/liabilities` and `domains/treasury`.

Finance must not maintain another authoritative debt ledger.

It shall own debt reduction strategies, repayment objectives and comparisons between financial alternatives.

### 21\. Financing requirements

```text
src/financing/
├── mod.rs
├── requirement.rs
├── financing_objective.rs
├── financing_horizon.rs
├── funding_gap.rs
├── financing_constraint.rs
│
├── sources/
│   ├── mod.rs
│   ├── internal_financing.rs
│   ├── debt_financing.rs
│   ├── equity_financing.rs
│   ├── grant_financing.rs
│   ├── supplier_financing.rs
│   ├── asset_financing.rs
│   ├── project_financing.rs
│   └── custom_source.rs
│
├── proposals/
│   ├── mod.rs
│   ├── financing_proposal.rs
│   ├── financing_offer.rs
│   ├── provider_reference.rs
│   ├── terms.rs
│   ├── fees.rs
│   ├── conditions.rs
│   ├── collateral_binding.rs
│   └── covenant_binding.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── total_cost_binding.rs
│   ├── effective_rate_binding.rs
│   ├── affordability.rs
│   ├── risk_binding.rs
│   ├── cash_flow_impact.rs
│   ├── ownership_impact_binding.rs
│   └── comparison.rs
│
└── lifecycle/
    ├── mod.rs
    ├── proposal.rs
    ├── review.rs
    ├── approval_binding.rs
    ├── selection.rs
    ├── execution_binding.rs
    └── outcome_review.rs
```

Finance shall support financing evaluation without becoming a lender, bank or payment processor.

External financing contracts and settlements shall require appropriate authorisation and authoritative evidence.

### 22\. Capital structure strategy

```text
src/capital_strategy/
├── mod.rs
├── capital_objective.rs
├── target_structure.rs
├── financing_mix.rs
├── internal_capital.rs
├── external_capital.rs
├── leverage_binding.rs
├── cost_of_capital_binding.rs
├── equity_impact_binding.rs
├── debt_impact_binding.rs
├── capital_constraints.rs
├── capital_structure_scenario.rs
└── recommendation.rs
```

Finance shall evaluate the implications of different capital structures.

Actual share issuance belongs to Equity. Actual borrowing belongs to the authoritative debt-management component.

### 23\. Capital investment appraisal

```text
src/appraisal/
├── mod.rs
├── project.rs
├── project_registry.rs
├── appraisal_request.rs
├── appraisal_context.rs
├── appraisal_version.rs
│
├── cash_flows/
│   ├── mod.rs
│   ├── initial_outlay.rs
│   ├── incremental_cash_flows.rs
│   ├── operating_cash_flows.rs
│   ├── terminal_cash_flows.rs
│   ├── residual_value.rs
│   ├── working_capital_binding.rs
│   ├── taxation_binding.rs
│   └── cash_flow_validation.rs
│
├── methods/
│   ├── mod.rs
│   ├── npv_binding.rs
│   ├── irr_binding.rs
│   ├── modified_irr_binding.rs
│   ├── payback_binding.rs
│   ├── discounted_payback_binding.rs
│   ├── profitability_index_binding.rs
│   ├── accounting_return_binding.rs
│   ├── equivalent_annual_value_binding.rs
│   └── economic_value_binding.rs
│
├── assumptions/
│   ├── mod.rs
│   ├── discount_rate.rs
│   ├── inflation.rs
│   ├── exchange_rate.rs
│   ├── growth_rate.rs
│   ├── project_lifetime.rs
│   └── uncertainty.rs
│
├── comparison/
│   ├── mod.rs
│   ├── independent_projects.rs
│   ├── mutually_exclusive_projects.rs
│   ├── unequal_lifetimes.rs
│   ├── incremental_analysis.rs
│   ├── ranking.rs
│   └── decision_evidence.rs
│
└── lifecycle/
    ├── mod.rs
    ├── preparation.rs
    ├── evaluation.rs
    ├── review.rs
    ├── approval_binding.rs
    ├── selection.rs
    └── post_investment_review.rs
```

### Existing calculation consolidation

The existing `discounting.rs`, `net_present_value.rs`, `internal_rate_return.rs` and `payback_period.rs` must be reconciled with the verified calculation crate:

```text
rust/crates/calculations/capital_valuation/
```

Finance shall own project assumptions, appraisal workflows, financial decisions and stored appraisal results.

Reusable mathematical algorithms shall have one authoritative implementation in the appropriate calculation crate.

### 24\. Capital allocation and financial prioritisation

```text
src/capital_allocation/
├── mod.rs
├── allocation_request.rs
├── available_capital_binding.rs
├── allocation_objectives.rs
├── capital_constraints.rs
├── project_dependencies.rs
├── project_exclusions.rs
├── capital_rationing_binding.rs
├── allocation_optimisation_binding.rs
├── priority_ranking.rs
├── allocation_proposal.rs
├── budget_binding.rs
├── approval_binding.rs
└── allocation_review.rs
```

Finance shall determine and document recommended allocations of scarce financial resources.

Budgeting remains authoritative for approved budget allocations and controls.

### 25\. Business cases

```text
src/business_cases/
├── mod.rs
├── business_case.rs
├── objective.rs
├── justification.rs
├── alternatives.rs
├── financial_assumptions.rs
├── economic_assumptions.rs
├── financial_benefits.rs
├── financial_costs.rs
├── non_financial_evidence.rs
├── appraisal_binding.rs
├── risk_binding.rs
├── funding_binding.rs
├── recommendation.rs
├── approval_binding.rs
└── benefits_realisation.rs
```

A business case must preserve the evidence supporting a financial decision.

It must distinguish projected benefits from realised benefits.

### 26\. Operational financial decisions

```text
src/decisions/
├── mod.rs
├── decision.rs
├── decision_registry.rs
├── decision_context.rs
├── alternatives.rs
├── decision_criteria.rs
├── decision_evidence.rs
├── recommendation.rs
│
├── continue_shutdown/
│   ├── mod.rs
│   ├── decision_request.rs
│   ├── contribution_binding.rs
│   ├── avoidable_cost_binding.rs
│   ├── unavoidable_cost_binding.rs
│   ├── shutdown_costs.rs
│   ├── restart_costs.rs
│   ├── alternative_use.rs
│   └── evaluation.rs
│
├── operating_alternatives/
│   ├── mod.rs
│   ├── make_or_buy_binding.rs
│   ├── outsource_or_retain.rs
│   ├── lease_or_purchase.rs
│   ├── replace_or_repair.rs
│   ├── expand_or_contract.rs
│   ├── special_order_binding.rs
│   └── capacity_decision_binding.rs
│
├── strategic/
│   ├── mod.rs
│   ├── expansion.rs
│   ├── market_entry.rs
│   ├── acquisition_binding.rs
│   ├── disposal_binding.rs
│   ├── restructuring.rs
│   └── exit.rs
│
└── lifecycle/
    ├── mod.rs
    ├── preparation.rs
    ├── evaluation.rs
    ├── review.rs
    ├── approval_binding.rs
    ├── selection.rs
    ├── implementation_binding.rs
    └── outcome_review.rs
```

The existing continue-or-shutdown service shall be expanded into this decision framework.

Costing algorithms must remain in the authoritative cost calculation components.

### 27\. Trade finance

```text
src/trade_finance/
├── mod.rs
├── arrangement.rs
├── arrangement_registry.rs
├── instrument_reference.rs
├── trade_context.rs
├── counterparty_binding.rs
├── provider_binding.rs
├── terms.rs
│
├── instruments/
│   ├── mod.rs
│   ├── letter_of_credit.rs
│   ├── documentary_collection.rs
│   ├── bank_guarantee.rs
│   ├── advance_payment.rs
│   ├── factoring.rs
│   ├── forfaiting.rs
│   ├── supply_chain_financing.rs
│   ├── export_financing.rs
│   ├── import_financing.rs
│   └── custom_instrument.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── financing_cost.rs
│   ├── provider_quotation.rs
│   ├── fee_schedule.rs
│   ├── currency_exposure_binding.rs
│   ├── counterparty_risk_binding.rs
│   ├── country_risk_binding.rs
│   ├── collateral_binding.rs
│   └── instrument_comparison.rs
│
├── documentation/
│   ├── mod.rs
│   ├── document_requirements.rs
│   ├── document_reference.rs
│   ├── presentation.rs
│   ├── discrepancy.rs
│   ├── verification_binding.rs
│   └── acceptance_evidence.rs
│
├── conditions/
│   ├── mod.rs
│   ├── conditions_precedent.rs
│   ├── expiry.rs
│   ├── amendment.rs
│   ├── shipment_conditions.rs
│   └── compliance_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── proposal.rs
    ├── application.rs
    ├── approval_binding.rs
    ├── issuance_confirmation.rs
    ├── document_presentation.rs
    ├── settlement_binding.rs
    ├── cancellation.rs
    ├── expiry.rs
    └── reconciliation.rs
```

The existing trade-finance service shall be expanded to support configurable financial arrangements.

Its current fixed fees and value-based risk thresholds shall not remain universal production rules.

Finance shall manage the commercial financing arrangement. Banking and Treasury shall retain their respective responsibilities for banking instruments, liquidity and execution.

### PART IV — FINANCIAL STRATEGY AND INTELLIGENCE

### 28\. Financial scenarios

```text
src/scenarios/
├── mod.rs
├── scenario.rs
├── scenario_registry.rs
├── baseline.rs
├── assumptions.rs
├── scenario_version.rs
├── scenario_dependency.rs
│
├── types/
│   ├── mod.rs
│   ├── baseline_scenario.rs
│   ├── optimistic.rs
│   ├── pessimistic.rs
│   ├── stress.rs
│   ├── contingency.rs
│   └── custom.rs
│
├── variables/
│   ├── mod.rs
│   ├── income.rs
│   ├── expenditure.rs
│   ├── financing_cost.rs
│   ├── inflation.rs
│   ├── exchange_rate.rs
│   ├── growth.rs
│   └── market_conditions.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── scenario_execution_binding.rs
│   ├── financial_impact.rs
│   ├── sensitivity_binding.rs
│   ├── simulation_binding.rs
│   ├── break_even_binding.rs
│   └── comparison.rs
│
└── results/
    ├── mod.rs
    ├── scenario_result.rs
    ├── assumption_trace.rs
    ├── uncertainty_range.rs
    ├── decision_implications.rs
    └── reproducibility.rs
```

Financial scenarios must never modify actual ledger balances.

They shall operate against explicitly identified financial snapshots and assumptions.

### 29\. Financial projections

```text
src/projections/
├── mod.rs
├── projection_request.rs
├── projection_context.rs
├── financial_horizon.rs
├── assumptions.rs
├── projection_version.rs
│
├── bindings/
│   ├── mod.rs
│   ├── income_projection.rs
│   ├── expenditure_projection.rs
│   ├── cash_flow_projection.rs
│   ├── debt_projection.rs
│   ├── investment_projection.rs
│   ├── taxation_projection.rs
│   └── budget_forecast.rs
│
├── outcomes/
│   ├── mod.rs
│   ├── projected_financial_position.rs
│   ├── projected_funding_gap.rs
│   ├── projected_affordability.rs
│   ├── projected_goal_completion.rs
│   └── projected_sustainability.rs
│
└── validation/
    ├── mod.rs
    ├── input_completeness.rs
    ├── assumption_consistency.rs
    ├── projection_freshness.rs
    └── outcome_reconciliation.rs
```

Forecasting algorithms and authoritative forecast records shall remain with their existing owners.

Finance shall assemble their results into decision-specific projections.

### 30\. Financial sustainability

```text
src/sustainability/
├── mod.rs
├── assessment.rs
├── sustainability_objective.rs
├── financial_capacity.rs
│
├── liquidity/
│   ├── mod.rs
│   ├── liquidity_binding.rs
│   ├── liquidity_gap.rs
│   └── financial_runway.rs
│
├── solvency/
│   ├── mod.rs
│   ├── solvency_binding.rs
│   ├── debt_capacity.rs
│   ├── financial_distress.rs
│   └── going_concern_binding.rs
│
├── resilience/
│   ├── mod.rs
│   ├── emergency_resources.rs
│   ├── income_disruption.rs
│   ├── financing_disruption.rs
│   ├── expenditure_shock.rs
│   └── recovery_capacity.rs
│
└── assessment_results/
    ├── mod.rs
    ├── financial_strengths.rs
    ├── financial_weaknesses.rs
    ├── sustainability_constraints.rs
    └── improvement_proposals.rs
```

Financial sustainability assessments must disclose their assumptions and limitations.

They must not be presented as independent audit opinions or guaranteed predictions.

### 31\. Financial restructuring

```text
src/restructuring/
├── mod.rs
├── restructuring_plan.rs
├── financial_distress_context.rs
├── restructuring_objective.rs
├── financial_constraints.rs
│
├── alternatives/
│   ├── mod.rs
│   ├── debt_restructuring.rs
│   ├── capital_restructuring_binding.rs
│   ├── expenditure_restructuring.rs
│   ├── asset_disposal_binding.rs
│   ├── refinancing.rs
│   └── operational_restructuring.rs
│
├── recovery/
│   ├── mod.rs
│   ├── financial_recovery_plan.rs
│   ├── recovery_milestones.rs
│   ├── funding_requirements.rs
│   ├── recovery_projection.rs
│   └── contingency_plan.rs
│
└── lifecycle/
    ├── mod.rs
    ├── proposal.rs
    ├── evaluation.rs
    ├── approval_binding.rs
    ├── implementation_binding.rs
    └── outcome_monitoring.rs
```

Finance owns the financial recovery plan, not insolvency administration, legal proceedings or the underlying debt and equity transactions.

### 32\. Financial performance management

```text
src/performance/
├── mod.rs
├── financial_objectives.rs
├── performance_target.rs
├── performance_context.rs
├── actual_result_binding.rs
├── expected_result_binding.rs
├── variance_binding.rs
├── financial_deviation.rs
├── target_achievement.rs
├── corrective_proposal.rs
├── decision_effectiveness.rs
└── performance_review.rs
```

This subsystem evaluates performance against financial plans and decisions.

General-purpose ratios, benchmarking and analytical algorithms remain with the appropriate analytics and calculation crates.

### 33\. Financial decision monitoring

```text
src/monitoring/
├── mod.rs
├── monitoring_plan.rs
├── monitored_objective.rs
├── financial_condition.rs
├── threshold_policy.rs
├── condition_evaluation.rs
├── deviation.rs
├── financial_warning.rs
├── escalation_binding.rs
├── notification_binding.rs
├── corrective_action.rs
└── resolution.rs
```

Vimbai shall be able to identify financial conditions such as deteriorating affordability, funding shortages, missed goals and unexpected financial commitments.

Finance defines the business conditions. Automation, runtime and notification components execute the monitoring and delivery mechanisms.

### 34\. Explainable financial recommendations

```text
src/recommendations/
├── mod.rs
├── recommendation.rs
├── recommendation_context.rs
├── financial_evidence.rs
├── eligibility.rs
├── constraints.rs
├── alternatives.rs
├── trade_offs.rs
├── explanation.rs
├── uncertainty.rs
├── suitability_binding.rs
├── user_decision.rs
└── outcome_feedback.rs
```

Finance must remain capable of generating useful deterministic financial recommendations without requiring artificial intelligence.

Every recommendation shall identify its inputs, applicable policies, alternatives, assumptions, financial consequences and uncertainties.

Vimbai Intelligence may consume these structured financial findings. Finance shall not duplicate the intelligence platform.

### PART V — PERSONAL AND INSTITUTIONAL FINANCE

### 35\. Personal finance

```text
src/personal/
├── mod.rs
├── personal_financial_context.rs
├── financial_profile.rs
├── personal_objectives.rs
├── personal_financial_plan.rs
│
├── financial_health/
│   ├── mod.rs
│   ├── income_stability.rs
│   ├── financial_commitments.rs
│   ├── affordability.rs
│   ├── debt_position_binding.rs
│   ├── emergency_resources.rs
│   └── financial_sustainability.rs
│
├── life_events/
│   ├── mod.rs
│   ├── education.rs
│   ├── employment_change.rs
│   ├── housing.rs
│   ├── family_change.rs
│   ├── retirement_binding.rs
│   └── custom_event.rs
│
└── views/
    ├── mod.rs
    ├── financial_overview.rs
    ├── upcoming_commitments.rs
    ├── goal_overview.rs
    ├── affordability_overview.rs
    └── financial_progress.rs
```

Personal finance shall reuse the shared goals, commitments, planning and affordability subsystems.

It shall not contain independent versions of those engines.

### Subscription boundaries

Under the previously established Vimbai Personal commercial policy:

* Personal Basic remains free, without managed cloud storage.

* Budgeting and financial analysis are excluded from Personal Basic.

* Paid financial management capabilities begin at the applicable $3 subscription tier.

* Subscription options are presented within the relevant Book context.

Finance shall consume authoritative monetisation entitlement decisions rather than implement pricing or subscription enforcement independently.

### 36\. Household finance

```text
src/household/
├── mod.rs
├── household_context.rs
├── shared_financial_objectives.rs
├── contribution_arrangement.rs
├── shared_commitments.rs
├── financial_responsibility.rs
├── individual_privacy_binding.rs
├── shared_affordability.rs
├── household_financial_plan.rs
└── financial_sustainability.rs
```

Household membership shall not automatically grant access to every member's private financial information.

Authoritative identity, ownership and access-control policies shall govern information sharing.

### 37\. Community finance

```text
src/community/
├── mod.rs
├── community_context.rs
├── community_financial_plan.rs
├── contribution_objectives.rs
├── project_funding.rs
├── funding_requirements.rs
├── contribution_sustainability.rs
├── member_affordability_binding.rs
├── collective_financial_objectives.rs
└── financial_progress.rs
```

Community finance shall support geographically distributed communities without assuming that all members use the same currency or live in the same jurisdiction.

Actual member contributions and ownership records shall remain with the authoritative components.

### 38\. Corporate finance

```text
src/corporate/
├── mod.rs
├── corporate_financial_context.rs
├── financial_strategy.rs
├── financial_objectives.rs
├── financing_strategy.rs
├── capital_investment_strategy.rs
├── working_capital_strategy.rs
├── capital_allocation_strategy.rs
├── dividend_strategy_binding.rs
├── growth_financing.rs
├── acquisition_financing_binding.rs
├── financial_restructuring.rs
└── strategic_financial_review.rs
```

Corporate Finance shall coordinate financial strategy without duplicating Equity, Treasury, Investment or Accounting.

### 39\. Public-sector finance

```text
src/public_sector/
├── mod.rs
├── public_financial_context.rs
├── fiscal_objectives.rs
├── fiscal_constraints.rs
│
├── public_investment/
│   ├── mod.rs
│   ├── project_proposal.rs
│   ├── economic_appraisal_binding.rs
│   ├── social_benefit_evidence.rs
│   ├── public_cost_evidence.rs
│   ├── affordability.rs
│   └── prioritisation.rs
│
├── fiscal_sustainability/
│   ├── mod.rs
│   ├── revenue_capacity_binding.rs
│   ├── expenditure_commitment_binding.rs
│   ├── debt_sustainability_binding.rs
│   ├── financing_gap.rs
│   └── long_term_assessment.rs
│
└── funding/
    ├── mod.rs
    ├── programme_financing.rs
    ├── grant_financing.rs
    ├── infrastructure_financing.rs
    ├── development_financing.rs
    └── public_private_partnership_binding.rs
```

Public-sector finance must support public financial objectives beyond profit maximisation.

Statutory appropriations, government budgets, fund accounting and public debt administration shall remain with their authoritative owners.

### 40\. Non-profit and development finance

```text
src/development/
├── mod.rs
├── funding_objectives.rs
├── programme_financial_plan.rs
├── donor_funding_binding.rs
├── grant_sustainability.rs
├── restricted_funding_binding.rs
├── programme_affordability.rs
├── funding_diversification.rs
├── financial_continuity.rs
└── impact_evidence_binding.rs
```

This subsystem shall evaluate programme funding and financial sustainability without duplicating the existing NPO domain.

### PART VI — CROSS-DOMAIN INTEGRATION

### 41\. Integration contracts

```text
src/integration/
├── mod.rs
│
├── accounting/
│   ├── mod.rs
│   ├── recognised_income.rs
│   ├── recognised_expenses.rs
│   ├── financial_position.rs
│   ├── recognised_cash_flows.rs
│   └── financial_snapshot.rs
│
├── treasury/
│   ├── mod.rs
│   ├── liquidity.rs
│   ├── funding.rs
│   ├── financing_execution.rs
│   └── debt_management.rs
│
├── investment/
│   ├── mod.rs
│   ├── portfolio_position.rs
│   ├── investment_performance.rs
│   ├── investment_income.rs
│   └── investment_exposure.rs
│
├── insurance/
│   ├── mod.rs
│   ├── coverage.rs
│   ├── premium_commitment.rs
│   ├── claim_status.rs
│   └── settlement_evidence.rs
│
├── taxation/
│   ├── mod.rs
│   ├── applicable_tax_rules.rs
│   ├── estimated_tax.rs
│   ├── withholding.rs
│   └── tax_impact.rs
│
├── budgeting/
│   ├── mod.rs
│   ├── approved_budget.rs
│   ├── forecast.rs
│   ├── allocation.rs
│   └── budget_constraints.rs
│
├── risk/
│   ├── mod.rs
│   ├── financial_risk.rs
│   ├── credit_risk.rs
│   ├── market_risk.rs
│   └── stress_assessment.rs
│
├── liabilities/
│   ├── mod.rs
│   ├── debt_position.rs
│   ├── repayment_terms.rs
│   ├── contractual_interest.rs
│   └── repayment_schedule.rs
│
├── equity/
│   ├── mod.rs
│   ├── capital_position.rs
│   ├── ownership_impact.rs
│   └── capital_transaction.rs
│
└── calculations/
    ├── mod.rs
    ├── capital_valuation.rs
    ├── financial_mathematics.rs
    ├── cost_accounting.rs
    ├── budgeting.rs
    ├── assurance.rs
    └── advisory.rs
```

These are typed consumer contracts and bindings, not duplicated implementations of the respective domains.

The application composition layer shall provide the authoritative implementations.

### 42\. Financial data authority

Every financial input shall carry sufficient provenance to distinguish its origin.

| Information                | Authority                                   |
| -------------------------- | ------------------------------------------- |
| Actual cash balance        | Authoritative financial records             |
| Actual income              | Accounting                                  |
| Actual debt balance        | Applicable liability and accounting records |
| Actual investment holdings | Investment                                  |
| Actual ownership           | Equity and ownership components             |
| Tax liability              | Taxation and accounting                     |
| Available liquidity        | Treasury                                    |
| Approved budget            | Budgeting                                   |
| Insurance coverage         | Insurance                                   |
| Estimated future income    | Identified forecast or assumption           |
| Proposed financing         | Finance                                     |
| Financial goal             | Finance                                     |
| Financial recommendation   | Finance                                     |
| Hypothetical transaction   | Scenario only                               |

Unknown financial information must not silently become zero.

### 43\. Financial operation integration

```text
src/operations/
├── mod.rs
├── operation_request.rs
├── operation_identity.rs
├── operation_context.rs
├── operation_intent.rs
├── approval_binding.rs
├── execution_binding.rs
├── authoritative_receipt.rs
├── outcome.rs
├── completion_gate.rs
└── reconciliation.rs
```

Finance shall not directly post journal entries or implement an independent ledger.

Financial proposal

A financing, expenditure or investment decision

Financial evaluation

Authoritative inputs and calculation results

Decision and approval

Applicable security and governance requirements

Application orchestration

Route approved operations to their owning domains

Authoritative financial execution

Existing accounting, ledger and settlement contracts

Outcome confirmation

Reconcile the decision with actual results

A recommendation is not an authorisation. An authorisation is not a settlement. A settlement request is not confirmation of settlement.

### PART VII — FINANCIAL MATHEMATICS AND PRECISION

### 44\. Calculation consolidation

The following methods shall be available to Finance through authoritative calculation contracts.

| Calculation family       | Capabilities                              |
| ------------------------ | ----------------------------------------- |
| Time value of money      | Present value, future value, annuities    |
| Investment appraisal     | NPV, IRR, MIRR, payback                   |
| Financing                | Effective interest, total borrowing cost  |
| Debt                     | Amortisation, repayment schedules         |
| Capital structure        | Cost of capital and leverage              |
| Financial decisions      | Relevant costs and incremental cash flows |
| Capital allocation       | Capital rationing and optimisation        |
| Risk                     | Sensitivity, stress and uncertainty       |
| Financial sustainability | Runway and debt-service measures          |
| Financial planning       | Funding requirements and goal projections |

Existing algorithms must be inspected and reconciled before new algorithms are introduced.

### 45\. Monetary correctness

Finance shall reuse `vimbai_common::Money` and applicable shared precision policies.

It shall support:

* Arbitrary-precision monetary arithmetic where provided by the authoritative monetary implementation.

* The established six-decimal monetary wire boundary where applicable.

* Explicit currency identification.

* Configurable rounding policies.

* Exact decimal rate representation.

* Currency-specific presentation.

* Explicit numerical approximation and convergence evidence.

* Deterministic residual allocation.

Money must never be represented authoritatively by binary floating-point values.

Numerical methods that require approximation shall disclose precision, residual error, convergence status and applicable assumptions.

### 46\. Financial time and calendars

```text
src/time/
├── mod.rs
├── financial_period.rs
├── financial_horizon.rs
├── calendar_binding.rs
├── recurrence_terms.rs
├── day_count_binding.rs
├── business_day_binding.rs
├── payment_date.rs
├── end_of_month_policy.rs
└── temporal_validation.rs
```

The existing `personal_dates.rs` shall be reconciled with shared calendar functionality.

Finance shall support contractual conventions such as actual/365, actual/360, actual/actual and applicable 30/360 variants through authoritative calendar and calculation contracts.

The mathematical calendar implementation must not be independently duplicated.

### 47\. Illustrative financial appraisal

The following demonstrates the type of financial decision interface Finance should support.

### Capital investment appraisal simulator

Initial investment ($)

Annual net cash flow ($)

Project lifetime

5 years

Discount rate

10%

Net present value

### $1,372.36

Present value of cash flows

$11,372.36

Simple payback

3.33 years

Discounted annual cash flows

Positive NPV

The result is one financial decision criterion, not automatic approval of the investment.

Illustrative calculation assuming constant year-end cash flows, no residual value and a constant discount rate. Production Vimbai must use its authoritative calculation engine.

### PART VIII — REAL-TIME FINANCIAL MANAGEMENT

### 48\. Financial views

```text
src/views/
├── mod.rs
├── financial_overview.rs
├── financial_plan_view.rs
├── financial_goal_view.rs
├── commitment_view.rs
├── affordability_view.rs
├── financing_view.rs
├── decision_view.rs
├── sustainability_view.rs
│
├── historical/
│   ├── mod.rs
│   ├── as_of.rs
│   ├── date_range.rs
│   ├── financial_snapshot.rs
│   ├── historical_decision.rs
│   └── comparative_view.rs
│
└── freshness/
    ├── mod.rs
    ├── source_version.rs
    ├── calculation_version.rs
    ├── projection_status.rs
    ├── stale_input.rs
    └── consistency_status.rs
```

Users shall be able to access financial information at any supported time without waiting for monthly or annual closing procedures.

Finance must consume continuously available authoritative accounting information.

### 49\. Continuous financial assessment

When a relevant financial transaction is committed, affected financial views should become eligible for recalculation.

Transaction committed by authoritative ledger

Committed financial facts become available

Affected financial plans and commitments identified

Required calculations executed through existing engines

Financial views and recommendations refreshed

Relevant financial warnings delivered

Finance must disclose whether a result is current, pending recalculation, provisional or based on an older financial snapshot.

It must not claim that stale financial information is current.

### 50\. Financial decision evidence

```text
src/evidence/
├── mod.rs
├── source_reference.rs
├── financial_snapshot_reference.rs
├── calculation_reference.rs
├── assumption_reference.rs
├── policy_reference.rs
├── decision_explanation.rs
├── approval_reference.rs
├── outcome_reference.rs
└── reproducibility_manifest.rs
```

Each material financial decision shall be independently explainable and reproducible from its preserved inputs.

General evidence storage, cryptographic verification and audit infrastructure remain outside Finance.

### PART IX — SECURITY, CONCURRENCY AND RESILIENCE

### 51\. Security

```text
src/security/
├── mod.rs
├── context_binding.rs
├── book_scope.rs
├── organisation_scope.rs
├── permission_binding.rs
├── approval_binding.rs
├── entitlement_binding.rs
├── segregation_of_duties.rs
├── sensitive_financial_data.rs
├── export_authorisation.rs
└── evidence_binding.rs
```

Finance shall enforce authoritative security and monetisation decisions.

It shall not maintain independent RBAC, ABAC, identity or subscription systems.

Financial plans, income information, borrowing proposals and personal financial circumstances must be protected against unauthorised access.

### 52\. Concurrency

```text
src/concurrency/
├── mod.rs
├── operation_version.rs
├── expected_state.rs
├── plan_revision_guard.rs
├── commitment_occurrence_guard.rs
├── goal_allocation_guard.rs
├── proposal_approval_guard.rs
├── scenario_version_guard.rs
├── snapshot_consistency.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

The following must be prevented:

| Concurrent situation                    | Required guarantee                          |
| --------------------------------------- | ------------------------------------------- |
| Two executions of one recurring bill    | One authoritative occurrence                |
| Simultaneous plan revisions             | No silent lost updates                      |
| Repeated financing approval             | No duplicate economic effect                |
| Simultaneous goal allocations           | No unsupported allocation of the same funds |
| Concurrent financial calculations       | Consistent input snapshots                  |
| Scenario modification during evaluation | Version-consistent results                  |
| Multiple organisation workloads         | Independent isolation                       |

The runtime owns execution concurrency. The database owns transaction isolation. Finance defines the domain-specific invariants that these components must preserve.

### 53\. Distributed and federated finance

```text
src/distributed/
├── mod.rs
├── financial_authority.rs
├── organisation_scope.rs
├── distributed_snapshot.rs
├── cross_book_plan.rs
├── federated_financial_context.rs
├── source_version_binding.rs
├── data_residency_binding.rs
├── consistency_requirements.rs
└── reconciliation.rs
```

Finance shall support financial planning across independently operated organisations and installations.

It shall not implement another distributed database, consensus protocol or federation engine.

Cross-Book and cross-organisation analysis shall require explicit authorisation.

### 54\. Offline-first operation

```text
src/offline/
├── mod.rs
├── capability_binding.rs
├── local_financial_snapshot.rs
├── local_planning.rs
├── local_scenario.rs
├── provisional_decision.rs
├── deferred_operation.rs
├── stale_evidence.rs
├── synchronisation_binding.rs
└── authoritative_confirmation.rs
```

| Capability                               | Offline availability                     |
| ---------------------------------------- | ---------------------------------------- |
| Financial plans                          | Available from authorised local data     |
| Savings goals                            | Available                                |
| Financial scenarios                      | Available                                |
| Capital appraisal                        | Available with local calculation engines |
| Affordability assessment                 | Available with freshness disclosure      |
| Financial proposals                      | Available                                |
| External financing quotations            | Cached or pending connectivity           |
| External settlement confirmation         | Requires authoritative evidence          |
| Cross-organisation financial commitments | Subject to authoritative coordination    |

No mandatory cloud connection shall be required for eligible local financial planning.

### 55\. Resilience and recovery

```text
src/recovery/
├── mod.rs
├── incomplete_financial_operation.rs
├── interrupted_calculation.rs
├── interrupted_plan_revision.rs
├── interrupted_commitment.rs
├── interrupted_approval.rs
├── uncertain_execution.rs
├── checkpoint_binding.rs
├── recovery_plan.rs
├── reconciliation.rs
└── verification.rs
```

Interrupted calculations shall be recoverable or safely restartable.

Interrupted financial operations shall be reconciled with authoritative execution records before being retried.

Finance must never blindly repeat an operation whose financial outcome is uncertain.

### 56\. Domain events

```text
src/events/
├── mod.rs
├── finance_event.rs
├── financial_plan_created.rs
├── financial_plan_revised.rs
├── goal_created.rs
├── goal_progressed.rs
├── commitment_due.rs
├── appraisal_completed.rs
├── financing_proposed.rs
├── financial_decision_approved.rs
├── financial_condition_detected.rs
├── financial_warning_raised.rs
└── publication_binding.rs
```

Finance owns the meaning of its domain events.

The existing event infrastructure owns delivery, subscriptions, retries and transport.

### PART X — SCALABILITY AND PERFORMANCE

### 57\. Resource-aware financial processing

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── appraisal_workload.rs
├── scenario_workload.rs
├── projection_workload.rs
├── financial_review_workload.rs
├── batch_contract.rs
├── streaming_contract.rs
├── cancellation_contract.rs
├── progress_contract.rs
└── resource_requirements.rs
```

Finance shall support everything from a small offline mobile device to distributed institutional financial analysis.

| Environment             | Required behaviour                                        |
| ----------------------- | --------------------------------------------------------- |
| Low-power mobile device | Incremental calculations and minimal resource usage       |
| Desktop                 | Interactive financial planning                            |
| Self-hosted server      | Concurrent financial workloads                            |
| Enterprise              | Large-scale scenario and project evaluations              |
| Distributed deployment  | Authorised workload partitioning                          |
| Federated organisations | Independent operation and controlled information exchange |

No arbitrary hardcoded limits shall restrict the number of financial plans, scenarios, commitments, goals, projects or organisations.

Actual workloads must operate within configurable resource budgets.

### 58\. Financial processing requirements

Finance shall support streaming inputs, incremental calculations, cancellation, durable long-running evaluations, bounded memory, pagination and version-consistent financial snapshots.

The runtime shall provide execution infrastructure. Finance shall not implement its own thread pool, scheduler, distributed execution engine or resource manager.

### 59\. Fundamental guarantees

| Guarantee            | Finance obligation                                               |
| -------------------- | ---------------------------------------------------------------- |
| Atomicity            | Required domain state transitions complete consistently          |
| Consistency          | Financial plans and decisions remain internally valid            |
| Isolation            | Organisations and Books remain independently protected           |
| Durability           | Committed financial plans and decisions survive interruption     |
| Immutability         | Approved decision history remains traceable                      |
| Determinism          | Identical authoritative inputs produce reproducible results      |
| Idempotency          | Repeated operations do not duplicate economic effects            |
| Traceability         | Decisions reference their supporting evidence                    |
| Recoverability       | Interrupted operations reconcile safely                          |
| Explainability       | Recommendations disclose their reasoning                         |
| Temporal correctness | Financial facts and assumptions use appropriate dates            |
| Boundedness          | Workloads respect resource budgets                               |
| Extensibility        | New financial capabilities integrate without rewriting the crate |

These guarantees complement the ledger's financial transaction guarantees rather than replace them.

### PART XI — MIGRATION AND EXISTING CODE CONSOLIDATION

### 60\. Existing source migration matrix

| Existing file            | Proposed destination                                                               |
| ------------------------ | ---------------------------------------------------------------------------------- |
| continue_shutdown.rs     | decisions/continue_shutdown/                                                       |
| discounting.rs           | Reconcile with calculations/capital_valuation                                      |
| insurance_claims.rs      | Insurance-domain ownership; Finance consumes claim evidence                        |
| internal_rate_return.rs  | appraisal/methods/ and authoritative calculation binding                           |
| investment_monitoring.rs | Investment-domain ownership; Finance consumes portfolio results                    |
| net_present_value.rs     | appraisal/methods/ and authoritative calculation binding                           |
| payback_period.rs        | appraisal/methods/ and authoritative calculation binding                           |
| personal_dates.rs        | Shared calendar reconciliation and time/                                           |
| personal_finance.rs      | commitments/, personal/, debt_planning/; investment records reconciled separately  |
| personal_money.rs        | goals/, income/, affordability/; tax determination moved to authoritative taxation |
| trade_finance.rs         | trade_finance/                                                                     |
| lib.rs                   | Consolidated module registry and compatibility exports                             |

The final migration destinations must be verified against complete source and consumer contracts before moving code.

### 61\. Migration subsystem

```text
src/migration/
├── mod.rs
├── legacy_financial_records.rs
├── legacy_recurring_items.rs
├── legacy_debt_records.rs
├── legacy_investment_records.rs
├── legacy_tax_bands.rs
├── legacy_trade_finance.rs
├── legacy_appraisals.rs
├── legacy_financial_goals.rs
├── legacy_income_sources.rs
├── legacy_calculation_results.rs
├── historical_assumptions.rs
├── validation.rs
└── migration_evidence.rs
```

Historical financial decisions shall preserve the assumptions and calculation versions under which they were originally produced.

Corrected calculations shall not silently overwrite previous decision evidence.

### 62\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_exports.rs
├── legacy_commands.rs
├── legacy_responses.rs
├── legacy_service_routes.rs
├── legacy_calculation_contracts.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

Legacy interfaces shall delegate to the consolidated authoritative implementations wherever possible.

There shall be no separate permanent V2 finance engine.

### PART XII — MACHINE-READABLE CONTRACTS

### 63\. Contract directory

```text
finance/contracts/
├── financial-plan.schema.json
├── financial-objective.schema.json
├── financial-goal.schema.json
├── financial-commitment.schema.json
├── recurring-arrangement.schema.json
├── income-source.schema.json
├── affordability-assessment.schema.json
├── debt-strategy.schema.json
├── financing-requirement.schema.json
├── financing-proposal.schema.json
├── financing-offer.schema.json
├── capital-appraisal.schema.json
├── capital-allocation.schema.json
├── business-case.schema.json
├── financial-decision.schema.json
├── trade-finance-arrangement.schema.json
├── financial-scenario.schema.json
├── financial-projection.schema.json
├── sustainability-assessment.schema.json
├── financial-recommendation.schema.json
├── financial-warning.schema.json
├── financial-evidence.schema.json
├── operation-outcome.schema.json
└── finance-event.schema.json
```

Each contract shall specify units, monetary representation, scope, identifiers, versions, state transitions, required evidence and failure semantics.

### 64\. Configurable financial policies

```text
finance/policies/
├── schema/
│   ├── financial-policy.schema.json
│   ├── affordability-policy.schema.json
│   ├── financing-policy.schema.json
│   ├── appraisal-policy.schema.json
│   └── financial-goal-policy.schema.json
│
├── planning/
├── affordability/
├── commitments/
├── financing/
├── appraisal/
├── capital_allocation/
├── trade_finance/
├── sustainability/
├── financial_decisions/
└── compatibility/
```

No tax rate, financing fee, discount rate, risk threshold or financial assumption shall be treated as universally applicable merely because it appears in an example policy.

### PART XIII — TESTING AND PRODUCTION ASSURANCE

### 65\. Comprehensive test structure

```text
finance/tests/
├── conformance/
├── integration/
├── planning/
├── goals/
├── commitments/
│   ├── recurring_occurrence.rs
│   ├── duplicate_execution.rs
│   ├── calendar_policy.rs
│   └── commitment_reconciliation.rs
├── income/
├── affordability/
├── debt_planning/
├── financing/
├── capital_strategy/
├── appraisal/
│   ├── npv_conformance.rs
│   ├── irr_conformance.rs
│   ├── payback_conformance.rs
│   ├── zero_discount_rate.rs
│   ├── multiple_irr.rs
│   └── calculation_reproducibility.rs
├── capital_allocation/
├── business_cases/
├── decisions/
├── trade_finance/
├── scenarios/
├── projections/
├── sustainability/
├── restructuring/
├── performance/
├── recommendations/
├── personal/
├── household/
├── community/
├── corporate/
├── public_sector/
├── development/
├── accounting_integration/
├── treasury_integration/
├── insurance_integration/
├── taxation_integration/
├── investment_integration/
├── security/
├── concurrency/
├── distributed/
├── offline/
├── recovery/
├── fault_injection/
├── property/
├── historical/
├── migration/
├── compatibility/
└── scale/
```

### 66\. Benchmark structure

```text
finance/benches/
├── financial_plan.rs
├── recurring_commitments.rs
├── financial_goals.rs
├── affordability.rs
├── capital_appraisal.rs
├── project_comparison.rs
├── scenario_evaluation.rs
├── financial_projection.rs
├── financial_snapshot.rs
├── historical_queries.rs
└── concurrent_workloads.rs
```

### 67\. Mandatory acceptance criteria

| Test                          | Required result                              |
| ----------------------------- | -------------------------------------------- |
| Zero-interest borrowing       | Correct principal repayment                  |
| Zero discount rate            | Valid appraisal result                       |
| Negative IRR                  | Consistent rate representation               |
| Multiple IRR roots            | Explicit ambiguity or supported root results |
| No valid IRR                  | Explicit unavailable result                  |
| Invalid financial inputs      | Explicit rejection                           |
| Missing financial information | No silent conversion to zero                 |
| Mixed income frequencies      | Correct normalisation                        |
| Different currencies          | No unsupported monetary aggregation          |
| Tax calculation               | Authoritative jurisdictional rules           |
| Recurring occurrence          | No duplicate execution                       |
| Concurrent plan revision      | No lost update                               |
| Financial scenario            | No modification of actual balances           |
| Insurance coverage            | Authoritative policy evidence                |
| Financing settlement          | Authoritative confirmation                   |
| Cross-organisation access     | Unauthorised access rejected                 |
| Power interruption            | Safe recovery                                |
| Historical appraisal          | Reproducible from preserved assumptions      |
| Offline financial analysis    | Accurate freshness disclosure                |
| Large-scale workloads         | Bounded resource usage                       |
| Legacy migration              | Historical evidence preserved                |
| Rust safety                   | No unsafe code                               |

### PART XIV — DOCUMENTATION AND IMPLEMENTATION

### 68\. Documentation architecture

```text
finance/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── financial-planning-model.md
│   ├── decision-model.md
│   ├── calculation-integration.md
│   ├── financial-data-authority.md
│   ├── concurrency-model.md
│   └── security-model.md
├── subsystems/
├── contracts/
├── files/
├── policies/
├── migration/
├── operations/
└── verification/
```

Each implementation file shall have an independent design contract specifying:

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
FINANCIAL_INVARIANTS
CONCURRENCY
SECURITY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

The final documentation conventions must follow the applicable repository governance documents.

### 69\. Implementation sequence

* Repository reconciliation — Inspect complete source, consumers, calculation implementations and existing domain designs.

* Foundation — Establish typed financial contracts, exact inputs and domain invariants.

* Calculation consolidation — Reconcile NPV, IRR, discounting and payback with capital valuation.

* Legacy responsibility reconciliation — Resolve insurance, investment, taxation and debt ownership.

* Financial commitments — Correct recurring arrangements, calendars and occurrence identity.

* Financial planning — Implement objectives, income planning, goals and affordability.

* Financing — Implement financing requirements, alternatives and debt strategies.

* Capital appraisal — Consolidate projects, business cases and investment decisions.

* Trade finance — Replace fixed assumptions with authoritative terms and lifecycle evidence.

* Advanced financial management — Scenarios, sustainability, restructuring and recommendations.

* Institutional capabilities — Personal, household, community, corporate and public-sector integration.

* Continuous financial views — Connect authoritative financial snapshots and calculation results.

* Distributed resilience — Concurrency, offline operation, recovery and workload scalability.

* Production assurance — Migration, compatibility, verification and measured performance.

Implementation shall proceed through complete, tested capabilities rather than placeholder modules.

### 70\. D4 design freeze requirements

Before the Finance crate can be certified at D4, it must have complete source inspection, verified ownership boundaries, per-file design contracts, authoritative calculation contracts, state machines, migration requirements, security contracts, concurrency guarantees and measurable acceptance criteria.

The proposed expansion must also be reconciled with the design documents already present in the repository.

### PART XV — CONSOLIDATED TARGET ARCHITECTURE

### 71\. Complete Finance crate overview

```text
rust/crates/domains/finance/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── FINANCE-DESIGN.md
├── CHANGELOG.md
├── contracts/
├── policies/
├── docs/
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── policies/
│   ├── planning/
│   ├── goals/
│   ├── commitments/
│   ├── income/
│   ├── affordability/
│   ├── debt_planning/
│   ├── financing/
│   ├── capital_strategy/
│   ├── appraisal/
│   ├── capital_allocation/
│   ├── business_cases/
│   ├── decisions/
│   ├── trade_finance/
│   ├── scenarios/
│   ├── projections/
│   ├── sustainability/
│   ├── restructuring/
│   ├── performance/
│   ├── monitoring/
│   ├── recommendations/
│   ├── personal/
│   ├── household/
│   ├── community/
│   ├── corporate/
│   ├── public_sector/
│   ├── development/
│   ├── integration/
│   ├── operations/
│   ├── time/
│   ├── views/
│   ├── evidence/
│   ├── security/
│   ├── concurrency/
│   ├── distributed/
│   ├── offline/
│   ├── recovery/
│   ├── events/
│   ├── workloads/
│   ├── migration/
│   └── compatibility/
├── tests/
├── benches/
└── examples/
```

### 72\. Ultimate characteristics

Globally applicable

Financially correct

Exactly calculated

Deterministic

Explainable

Intelligent without AI

Real-time

Historically reproducible

Concurrent

Distributed-ready

Federated-ready

Offline-first

Self-hostable

Resource-aware

Resilient

Recoverable

Secure

Privacy-preserving

Multi-currency

Jurisdiction-aware

Configurable

Extensible

Auditable

Interoperable

Ledger-integrated

Backward-compatible

Database-neutral

Long-term maintainable

These are target requirements, not verified implementation achievements.

### 73\. Final repository assessment

| Item                                 | Status                      |
| ------------------------------------ | --------------------------- |
| Existing Finance crate               | Verified                    |
| Existing source inventory            | Verified                    |
| Package and dependencies             | Verified                    |
| Existing module responsibilities     | Inspected                   |
| Legacy behavioural weaknesses        | Identified                  |
| Capital valuation overlap            | Verified at directory level |
| Ledger boundaries                    | Identified                  |
| Specialised domain directories       | Verified                    |
| Expanded Finance architecture        | Specified                   |
| Financial decision infrastructure    | Specified                   |
| Concurrency and resilience           | Specified                   |
| Offline and distributed requirements | Specified                   |
| Complete dependency reconciliation   | Outstanding                 |
| Complete per-file contracts          | Outstanding                 |
| Implementation                       | Not performed               |
| Compilation and testing              | Not performed               |
| D4 certification                     | Outstanding                 |

### 74\. Final architectural direction

Vimbai Finance shall become the domain that answers six fundamental financial questions:

| Question                            | Responsible capability               |
| ----------------------------------- | ------------------------------------ |
| Where are we financially?           | Financial assessment                 |
| Where do we want to go?             | Financial objectives and planning    |
| Can we afford it?                   | Affordability and sustainability     |
| How should we finance it?           | Financing strategy                   |
| Which alternative should we choose? | Financial appraisal and decisions    |
| Are we achieving our objectives?    | Financial monitoring and performance |

Accounting records and explains recognised financial activity. The ledger preserves authoritative financial transactions. Finance uses that information to support informed financial decisions about the future.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 078 implementation handoff reconciliation.** Later observation can inform comparison or a future revision only; Finance is advisory. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Separate net functional cash movement from earned revenue, gain/loss or fee recognition; forecasts cannot change bank evidence. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Advisory quote or preview does not change invoice debt, cash balances or accounting; distinguish original and functional amounts. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 8 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Finance owns advisory plans and projections, not rule-making, settlement or Ledger. Preserve exact base facts, assumptions, qualified computed results and scenario labels. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.


# Ownership

This file owns finance authority and legacy claim services.

# Does not own

This file does not own external disbursement or neighboring authority.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 6f12426771a31a62e644ba2540980a5b1ba318e0): Finance implements discounting, valuation and trade-finance advisory components.

Proposed qualified behavior: Label scenarios by source cut, rate policy and currency; calculation or recommendation creates no loan, funding or settlement.

Revision 41 source observation at 2187ba166dcc (blob 6f12426771a31a62e644ba2540980a5b1ba318e0): The compiled Finance crate exposes valuation, investment monitoring and decision tools.

Proposed protected behavior: Keep recommendation distinct from authority approval, accounting recognition and external transaction observation. Do not change legacy output labels.

Revision 36 source observation at 2187ba166dcc (blob 6f12426771a31a62e644ba2540980a5b1ba318e0): Finance exposes file, list and process functions through insurance_claims; its recorded approval is a local status update.
Proposed protected behavior: Continue to serve legacy records without migrating approved status into a protected insurer decision. Unknown commit status recovers by original operation identity.

Observed pinned source `rust/crates/domains/finance/src/personal_finance.rs:114` (`pub fn list_recurring(`): The personal finance module provides a separate listing entry point for recurring records.

Reconciliation rule: Distinguish recurring administrative plan metadata from observed occurrence evidence and preserve the plan revision independently when listing.

# Integration

```text
authorized policy, plan and financial evidence
   ↓
scoped insurance or pension authority
   ↓
authorized readers and financial consumers
```

# Scalability

No semantic limit is imposed on eligible participants, effects or exact amount precision. Set per-scope resource budgets.

# Determinism

Freeze approved revisions and deterministic ordering at the entitled cut.

# Resource safety

Use Safe Rust with native bounded work. Never delete committed evidence to recover capacity.

# Errors

Distinguish missing, refused, conflict and unknown effect.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

Preserve original claim ID, legacy string amounts and raw status in a provenance-tagged import record.

# Testing

File-specific proposed acceptance (NotRun): List synthetic recurring item R1 with three proposed scheduled dates and one observed occurrence reference; return plan and occurrence counts separately, never mark the remaining two as executed.

Proposed acceptance IDs LQX07, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IV03, IV06, IV14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IP02, IP04, IP05, IP06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]


### Revision 77: Advice and forecast qualification

**Status:** implementation design; acceptance BT77-13–14, BT77-16 NotRun. Preserve Legacy result shapes without presenting a legacy projection as newly qualified observation.

- Forecast states preserve actual opening, expected and settled separately. Match dated cashflow occurrences to the specific financial source and stable schedule identity, and suppress only witnessed duplicate representation. Explicitly disclose scope gaps, stale evidence and missing costs. Revisions preserve old scenario outputs and bind each to calendar, term, calculation, assumption, currency and source-cut revisions.
- In debt planning Finance advises. It neither grants credit, mutates liabilities, accepts offers nor transmits funds. Implicit zero fees, assumed settlement and float-derived approximations cannot qualify as exact financial outcomes. Delegated calculations return native values plus computation-basis evidence. Compare offers only on compatible dates, currency and basis, or present incomparable options with limitations. Model fees at exact times: up-front fees are not identical to end-of-term costs. Require real owner evidence before reporting actual payment, liability closure or increased current cash.
- Implementation order: introduce compatibility fixtures and typed read-only inputs; add source/terms qualification and numerical-profile contracts; validate scenario assembly with fixed clocks and authorized source fixtures; then expose explicit compatibility versions. Output errors and statuses before activation; additive migration with reversible reads; no historic projection rewrite.

## Rev166: Finance file-level implementation readiness

The pinned map contains 896 Rust paths. This overlay adds the remaining 832 colocated contracts and preserves original source and design content. [Acceptance and compatibility](FINANCE-ACCEPTANCE-166.md) documents the qualified boundary; new acceptance is NotRun. Legacy implementation remains unchanged. No source or workflow changed.
