Worked for 50s

### VIMBAI — Universal Budgeting, Financial Planning, Forecasting and Resource Control Infrastructure

### BUDGETING-DESIGN.md

| Property                | Specification                                                        |
| ----------------------- | -------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                               |
| Crate directory         | rust/crates/domains/budgeting/                                       |
| Architecture layer      | Domain                                                               |
| Implementation language | Safe Rust                                                            |
| Target design readiness | D4                                                                   |
| Design approach         | Expand and strengthen the existing crate                             |
| Deployment              | Offline-first, self-hosted, cloud, distributed and federated         |
| Intended scale          | Individuals to sovereign governments and international organisations |
| Financial processing    | Continuous                                                           |
| Design status           | Proposed expansion of existing implementation                        |

### 1\. Actual repository inspection

I have accessed the repository again through the Repository Manager rather than relying solely on the previous inspection.

The current inspection is pinned to commit:

```text
cc68b53b8c4487ecce5f3bbdb22547d80caf8dbe
```

[View the actual Budgeting crate at this commit](https://github.com/Benwellonedge28/Vimbai/tree/cc68b53b8c4487ecce5f3bbdb22547d80caf8dbe/rust/crates/domains/budgeting?utm_source=chatgpt.com).

### 1.1 Verified existing directory structure

```text
rust/crates/domains/budgeting/
├── Cargo.toml
└── src/
    ├── activity_based_budget.rs
    ├── appropriation_control.rs
    ├── budget_register.rs
    ├── figures.rs
    ├── lib.rs
    ├── master_budget.rs
    ├── profit_loss.rs
    ├── rolling_forecast.rs
    ├── scenario_analysis.rs
    ├── scenario_budget.rs
    ├── scenario_modeling.rs
    ├── sensitivity_analysis.rs
    └── zero_based_budget.rs
```

The current crate contains 13 Rust source files, including `lib.rs`, and approximately 190 KB of source code.

There is no `BUDGETING-DESIGN.md` in the inspected directory.

Vimbai already possesses a substantial budgeting implementation. It shall be expanded and corrected rather than discarded or replaced by a separate V2 crate.

### 1.2 Verified Cargo manifest

```toml
[package]
name = "vimbai_service_budgeting"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Budgeting services: appropriation control, which holds the appropriations and the commitments and expenditure charged against them."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde = { workspace = true }
serde_json = { workspace = true }
```

The existing package identity, `vimbai_service_budgeting`, shall be retained.

The existing `lib.rs` enforces `#![forbid(unsafe_code)]` and explicitly establishes one crate per business domain rather than one crate per service. This architectural decision shall be preserved.

### 1.3 Verified critical weaknesses

The current source confirms the following issues:

| Existing behaviour                                            | Required correction                                 |
| ------------------------------------------------------------- | --------------------------------------------------- |
| Excess commitment liquidation can create negative commitments | Enforce commitment invariants                       |
| Exhausted appropriations remain exhausted permanently         | Recalculate availability under applicable authority |
| Missing monetary inputs become zero                           | Explicit missing-value handling                     |
| Monetary JSON inputs pass through floating-point conversion   | Exact decimal parsing                               |
| Zero budget lines are prohibited                              | Support intentional zero allocations                |
| Multiple lines for one account are prohibited                 | Multidimensional budget-line identities             |
| Malformed stored line JSON defaults to an empty collection    | Explicit corruption detection                       |
| Missing actuals are represented as 95% of budget              | Never fabricate authoritative actuals               |
| Variance thresholds fixed at 5% and 10%                       | Versioned, configurable materiality policies        |
| Zero budget produces zero percentage variance                 | Explicit undefined result                           |
| Forecast confidence band fixed at ±10%                        | Evidence-based uncertainty estimation               |
| Rolling forecast contains placeholder figures                 | Real forecasting models                             |

Sources: [appropriation_control.rs](https://github.com/Benwellonedge28/Vimbai/blob/cc68b53b8c4487ecce5f3bbdb22547d80caf8dbe/rust/crates/domains/budgeting/src/appropriation_control.rs?utm_source=chatgpt.com), [budget_register.rs](https://github.com/Benwellonedge28/Vimbai/blob/cc68b53b8c4487ecce5f3bbdb22547d80caf8dbe/rust/crates/domains/budgeting/src/budget_register.rs?utm_source=chatgpt.com), [master_budget.rs](https://github.com/Benwellonedge28/Vimbai/blob/cc68b53b8c4487ecce5f3bbdb22547d80caf8dbe/rust/crates/domains/budgeting/src/master_budget.rs?utm_source=chatgpt.com).

The existing Budget Register already correctly establishes that Accounting determines what was actually spent, while Budgeting compares actual expenditure against the plan.

That boundary is fundamental and shall not change.

### 1.4 Remaining existing modules inspected

| Existing module          | Verified behaviour requiring attention                                                                                  |
| ------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| scenario_modeling.rs     | Infers financial meaning from variable names, ignores rule priority and produces synthetic affected-account allocations |
| sensitivity_analysis.rs  | Uses fixed coefficients instead of model execution and calculates reciprocal elasticity                                 |
| figures.rs               | Invalid rates become zero, floating-point conversion and premature two-decimal rounding                                 |
| rolling_forecast.rs      | Fixed frequencies, whole-record updates and silent handling of unknown periods                                          |
| profit_loss.rs           | Default tax rate of 25%, undefined comparative percentages represented as zero                                          |
| activity_based_budget.rs | Correctly preserves historical driver rates; requires expansion into multidimensional resource planning                 |
| zero_based_budget.rs     | Fixed priority scale and whole-package updates                                                                          |
| scenario_analysis.rs     | Hardcoded growth, interest and tax assumptions; misleading sensitivity calculations                                     |
| scenario_budget.rs       | Hardcoded expense multipliers and risk classification that cannot produce High                                          |

These are documented legacy behaviours in the actual source, not hypothetical weaknesses.

### 2\. Institutional purpose

Vimbai Budgeting shall provide universal financial planning, resource allocation, expenditure control, forecasting and budget-performance infrastructure.

It shall support:

* Individuals and households.

* Communities and cooperatives.

* Sole traders and businesses.

* Companies and multinational groups.

* Charitable and religious organisations.

* Educational and healthcare institutions.

* Banks and financial institutions.

* Insurance companies and pension funds.

* Municipalities and sovereign governments.

* International organisations.

The same fundamental engine shall support a person budgeting $5 and a government managing billions in appropriations.

Budgeting shall remain fully operational without artificial intelligence.

### 3\. Fundamental responsibilities

| Responsibility                       | Budgeting ownership        |
| ------------------------------------ | -------------------------- |
| Financial planning                   | Yes                        |
| Budget preparation                   | Yes                        |
| Budget methodologies                 | Yes                        |
| Resource allocation                  | Yes                        |
| Budget approvals and lifecycle       | Domain-specific            |
| Appropriation control                | Yes                        |
| Budget commitments                   | Yes                        |
| Budget reservations                  | Yes                        |
| Expenditure control                  | Yes                        |
| Budget amendments                    | Yes                        |
| Budget-to-actual comparison          | Yes                        |
| Budget performance                   | Yes                        |
| Forecasting orchestration            | Yes                        |
| Financial planning scenarios         | Yes                        |
| Budget-specific sensitivity analysis | Yes                        |
| Budget optimisation                  | Yes                        |
| Projected financial statements       | Yes                        |
| Actual financial statements          | No — Accounting            |
| Financial transaction posting        | No — Ledger infrastructure |
| Statistical algorithms               | No — Statistics            |
| Actuarial calculations               | No — Actuarial             |
| Cash and liquidity management        | No — Treasury              |

Budgeting determines what resources are planned, allocated and authorised. Accounting determines what has financially occurred.

### 4\. Comprehensive budgeting methodologies

Vimbai shall accommodate existing, international, institutional and future budgeting methodologies.

| Methodology              | Purpose                                      |
| ------------------------ | -------------------------------------------- |
| Fixed budgeting          | Approved fixed expenditure and revenue plans |
| Flexible budgeting       | Adjustment to actual activity levels         |
| Incremental budgeting    | Adjustments to previous budgets              |
| Zero-based budgeting     | Independent expenditure justification        |
| Activity-based budgeting | Activities and resource drivers              |
| Driver-based budgeting   | Financial and operational relationships      |
| Rolling budgeting        | Continuously extended planning horizons      |
| Envelope budgeting       | Spending allocations                         |
| Goal-based budgeting     | Financial objectives                         |
| Performance budgeting    | Resources linked to outcomes                 |
| Programme budgeting      | Programme-level allocation                   |
| Participatory budgeting  | Stakeholder participation                    |
| Capital budgeting        | Capital expenditure                          |
| Operating budgeting      | Operational expenditure                      |
| Cash budgeting           | Planned receipts and payments                |
| Master budgeting         | Integrated financial plans                   |
| Project budgeting        | Project-specific resources                   |
| Grant budgeting          | Restricted funding                           |
| Public-sector budgeting  | Legislative expenditure authority            |
| Multi-year budgeting     | Long-term financial plans                    |
| Contingency budgeting    | Emergency and uncertain expenditure          |
| Scenario budgeting       | Alternative financial outcomes               |
| Resource budgeting       | Monetary and non-monetary resources          |
| Custom budgeting         | Extensible methodologies                     |

Introducing another budgeting methodology shall not require rewriting the entire crate.

### 5\. Comprehensive expanded directory structure

All structures below are proposed implementation targets. Existing modules shall be migrated into their corresponding expanded directories.

### 5.1 Crate root

```text
rust/crates/domains/budgeting/
├── Cargo.toml
├── README.md
├── BUDGETING-DESIGN.md
├── CHANGELOG.md
├── SECURITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── CONFORMANCE.md
├── src/
├── contracts/
├── schemas/
├── data/
├── docs/
├── examples/
├── tests/
└── benches/
```

### 5.2 Main source architecture

```text
src/
├── lib.rs
├── error.rs
├── foundation/
├── context/
├── configuration/
├── budget_register/
├── budget_definition/
├── dimensions/
├── periods/
├── assumptions/
├── methodologies/
├── planning/
├── income_budget/
├── expenditure_budget/
├── operating_budget/
├── capital_budget/
├── cash_budget/
├── financing_budget/
├── resource_budget/
├── master_budget/
├── profit_loss/
├── projected_balance_sheet/
├── projected_cash_flow/
├── activity_based_budget/
├── zero_based_budget/
├── driver_based_budget/
├── flexible_budget/
├── incremental_budget/
├── envelope_budget/
├── goal_budget/
├── programme_budget/
├── project_budget/
├── grant_budget/
├── performance_budget/
├── participatory_budget/
├── public_sector_budget/
├── appropriation_control/
├── allocations/
├── commitments/
├── encumbrances/
├── reservations/
├── expenditure_control/
├── funding/
├── restrictions/
├── contingencies/
├── budget_transfers/
├── amendments/
├── supplementary_budgets/
├── carry_forward/
├── budget_versions/
├── workflow/
├── approvals/
├── actuals/
├── variance/
├── budget_execution/
├── budget_performance/
├── forecasting/
├── rolling_forecast/
├── scenario_budget/
├── scenario_analysis/
├── scenario_modeling/
├── sensitivity_analysis/
├── stress_testing/
├── uncertainty/
├── optimisation/
├── consolidation/
├── intercompany/
├── multicurrency/
├── figures/
├── monitoring/
├── notifications/
├── integration/
├── economic_events/
├── evidence/
├── history/
├── validation/
├── privacy/
├── persistence/
├── concurrency/
├── idempotency/
├── recovery/
├── resources/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── interoperability/
├── imports/
├── exports/
├── migration/
├── compatibility/
└── diagnostics/
```

### 6\. Foundation and identities

```text
src/foundation/
├── mod.rs
├── budget_id.rs
├── budget_line_id.rs
├── budget_version_id.rs
├── allocation_id.rs
├── appropriation_id.rs
├── commitment_id.rs
├── reservation_id.rs
├── forecast_id.rs
├── scenario_id.rs
├── assumption_id.rs
├── planning_model_id.rs
├── budget_reference.rs
├── revision.rs
├── effective_time.rs
├── budget_status.rs
├── invariants.rs
└── extensions.rs
```

Responsibilities:

* Stable budget identities.

* Independently addressable budget lines.

* Historical version references.

* Budget-specific lifecycle invariants.

* Typed references to shared identities.

* Extensible domain metadata.

Shared identity generation shall not be reimplemented.

### 7\. Context and configuration

```text
src/context/
├── mod.rs
├── budgeting_context.rs
├── book_context.rs
├── organisation_context.rs
├── planning_context.rs
├── fiscal_context.rs
├── currency_context.rs
├── jurisdiction_context.rs
├── dimension_context.rs
├── authority_context.rs
└── resource_context.rs

src/configuration/
├── mod.rs
├── budgeting_configuration.rs
├── methodology_configuration.rs
├── period_configuration.rs
├── control_configuration.rs
├── variance_configuration.rs
├── forecast_configuration.rs
├── approval_configuration.rs
├── materiality_configuration.rs
├── retention_configuration.rs
├── resource_configuration.rs
├── configuration_validation.rs
└── configuration_revision.rs
```

Configuration shall be versioned and appropriately scoped.

No universal growth rate, tax rate, expenditure tolerance, forecast horizon or materiality threshold shall be hardcoded.

### 8\. Budget register

Expand the existing `budget_register.rs`.

```text
src/budget_register/
├── mod.rs
├── budget_register.rs
├── budget_registration.rs
├── budget_lookup.rs
├── budget_index.rs
├── budget_query.rs
├── budget_listing.rs
├── budget_search.rs
├── budget_relationship.rs
├── budget_hierarchy.rs
├── budget_archive.rs
└── register_validation.rs
```

The register shall support multiple budgets within one Book, multiple budgets for the same period, original budgets, revised budgets, alternative scenarios, departmental budgets and restricted budgets.

Overlapping budgets shall not automatically be aggregated.

### 9\. Budget definitions

```text
src/budget_definition/
├── mod.rs
├── budget.rs
├── budget_header.rs
├── budget_line.rs
├── budget_category.rs
├── budget_objective.rs
├── budget_owner.rs
├── budget_scope.rs
├── budget_basis.rs
├── budget_currency.rs
├── budget_amount.rs
├── budget_quantity.rs
├── budget_rate.rs
├── budget_metadata.rs
│
├── lines/
│   ├── mod.rs
│   ├── monetary_line.rs
│   ├── quantity_line.rs
│   ├── rate_based_line.rs
│   ├── formula_based_line.rs
│   ├── allocation_line.rs
│   ├── restricted_line.rs
│   ├── zero_budget_line.rs
│   └── derived_line.rs
│
└── lifecycle/
    ├── mod.rs
    ├── budget_creation.rs
    ├── budget_activation.rs
    ├── budget_suspension.rs
    ├── budget_expiry.rs
    ├── budget_closure.rs
    └── budget_archival.rs
```

An intentional zero budget shall be distinguishable from a missing budget.

A zero budget may explicitly prohibit expenditure.

### 10\. Multidimensional budgeting

```text
src/dimensions/
├── mod.rs
├── budget_dimension.rs
├── dimension_registry.rs
├── dimension_member_reference.rs
├── dimension_combination.rs
├── dimension_hierarchy.rs
├── dimension_filter.rs
├── dimension_mapping.rs
├── dimension_validation.rs
│
├── standard/
│   ├── mod.rs
│   ├── account_dimension.rs
│   ├── organisation_dimension.rs
│   ├── department_dimension.rs
│   ├── cost_centre_dimension.rs
│   ├── profit_centre_dimension.rs
│   ├── project_dimension.rs
│   ├── programme_dimension.rs
│   ├── fund_dimension.rs
│   ├── location_dimension.rs
│   ├── product_dimension.rs
│   ├── activity_dimension.rs
│   ├── currency_dimension.rs
│   └── scenario_dimension.rs
│
└── custom/
    ├── mod.rs
    ├── custom_dimension.rs
    ├── custom_dimension_profile.rs
    └── custom_dimension_validation.rs
```

The same accounting account may have independent budgets across different departments, projects, funds, locations and periods.

Composite budget identity with extensible dimensions.

### 11\. Continuous budget periods

```text
src/periods/
├── mod.rs
├── budget_period.rs
├── planning_horizon.rs
├── fiscal_period_reference.rs
├── calendar_reference.rs
├── period_boundary.rs
├── period_alignment.rs
├── period_mapping.rs
├── overlapping_period.rs
├── partial_period.rs
├── custom_period.rs
├── period_distribution.rs
├── cumulative_period.rs
└── period_validation.rs
```

Supported periods shall include any valid interval supported by the authoritative Calendar infrastructure.

Users shall be able to view budget performance by minute, hour, day, week, month, quarter, year or custom interval, subject to the available data resolution.

Closing an accounting period shall not be required to obtain current budget information.

### 12\. Assumptions

```text
src/assumptions/
├── mod.rs
├── assumption.rs
├── assumption_registry.rs
├── assumption_set.rs
├── assumption_value.rs
├── assumption_source.rs
├── assumption_version.rs
├── assumption_effective_period.rs
├── assumption_dependency.rs
├── assumption_validation.rs
│
├── financial/
│   ├── mod.rs
│   ├── revenue_growth.rs
│   ├── cost_growth.rs
│   ├── inflation_reference.rs
│   ├── interest_rate_reference.rs
│   ├── exchange_rate_reference.rs
│   ├── tax_assumption.rs
│   └── funding_assumption.rs
│
├── operational/
│   ├── mod.rs
│   ├── production_volume.rs
│   ├── sales_volume.rs
│   ├── workforce_capacity.rs
│   ├── resource_consumption.rs
│   ├── utilisation_rate.rs
│   └── productivity_assumption.rs
│
└── uncertainty/
    ├── mod.rs
    ├── assumption_range.rs
    ├── probability_reference.rs
    ├── confidence_reference.rs
    └── assumption_uncertainty.rs
```

Every assumption shall preserve its source, effective period, version, uncertainty and supporting evidence.

Missing assumptions shall produce explicit incomplete-model results rather than fabricated defaults.

### 13\. Methodology registry

```text
src/methodologies/
├── mod.rs
├── methodology.rs
├── methodology_id.rs
├── methodology_registry.rs
├── methodology_descriptor.rs
├── methodology_capabilities.rs
├── methodology_configuration.rs
├── methodology_version.rs
├── methodology_validation.rs
├── methodology_execution.rs
├── methodology_result.rs
└── custom_methodology.rs
```

Custom budgeting methodologies shall use validated model contracts with declared inputs, outputs, constraints and resource requirements.

### 14\. Financial planning

```text
src/planning/
├── mod.rs
├── financial_plan.rs
├── planning_objective.rs
├── planning_cycle.rs
├── planning_horizon.rs
├── planning_baseline.rs
├── planning_constraint.rs
├── planning_dependency.rs
├── planning_milestone.rs
│
├── strategic/
│   ├── mod.rs
│   ├── strategic_financial_plan.rs
│   ├── long_term_plan.rs
│   └── strategic_target.rs
│
├── tactical/
│   ├── mod.rs
│   ├── departmental_plan.rs
│   ├── annual_operating_plan.rs
│   └── medium_term_plan.rs
│
└── operational/
    ├── mod.rs
    ├── operational_plan.rs
    ├── short_term_plan.rs
    ├── spending_plan.rs
    └── resource_plan.rs
```

Budgeting owns financial planning, not general organisational strategy or project administration.

### 15\. Income and expenditure budgeting

```text
src/income_budget/
├── mod.rs
├── income_budget.rs
├── revenue_budget.rs
├── salary_income.rs
├── business_income.rs
├── investment_income_reference.rs
├── rental_income.rs
├── grant_income_reference.rs
├── tax_revenue_reference.rs
├── recurring_income.rs
├── irregular_income.rs
└── income_projection.rs

src/expenditure_budget/
├── mod.rs
├── expenditure_budget.rs
├── expenditure_category.rs
├── fixed_expenditure.rs
├── variable_expenditure.rs
├── discretionary_expenditure.rs
├── essential_expenditure.rs
├── recurring_expenditure.rs
├── exceptional_expenditure.rs
├── expenditure_schedule.rs
└── expenditure_projection.rs
```

### 16\. Operating and capital budgets

```text
src/operating_budget/
├── mod.rs
├── operating_budget.rs
├── sales_budget.rs
├── production_budget.rs
├── materials_budget.rs
├── labour_budget.rs
├── overhead_budget.rs
├── administration_budget.rs
├── distribution_budget.rs
├── maintenance_budget.rs
└── operating_budget_summary.rs

src/capital_budget/
├── mod.rs
├── capital_budget.rs
├── capital_project_reference.rs
├── capital_expenditure_plan.rs
├── asset_acquisition_plan.rs
├── asset_replacement_plan.rs
├── infrastructure_plan.rs
├── capital_commitment.rs
├── capital_funding_reference.rs
├── investment_appraisal_reference.rs
├── capital_budget_schedule.rs
└── capital_budget_performance.rs
```

Capital budgeting shall consume NPV, IRR, payback and discounted cash-flow calculations from the appropriate shared mathematical and valuation infrastructure.

It shall not duplicate those algorithms.

### 17\. Cash and financing budgets

```text
src/cash_budget/
├── mod.rs
├── cash_budget.rs
├── opening_cash_reference.rs
├── expected_cash_receipt.rs
├── expected_cash_payment.rs
├── cash_timing_assumption.rs
├── cash_budget_schedule.rs
├── cash_surplus_projection.rs
├── cash_deficit_projection.rs
└── closing_cash_projection.rs

src/financing_budget/
├── mod.rs
├── financing_budget.rs
├── borrowing_plan_reference.rs
├── debt_repayment_plan.rs
├── interest_payment_plan.rs
├── equity_funding_plan.rs
├── grant_funding_plan.rs
├── financing_requirement.rs
└── financing_budget_summary.rs
```

Treasury shall own actual liquidity management and operational cash forecasting. Budgeting shall own the cash plan within an approved or proposed budget.

Neither shall maintain competing authoritative cash balances.

### 18\. Non-monetary resource budgeting

```text
src/resource_budget/
├── mod.rs
├── resource_budget.rs
├── resource_requirement.rs
├── resource_capacity.rs
├── resource_allocation.rs
├── resource_quantity.rs
├── resource_consumption.rs
├── resource_shortage.rs
├── resource_surplus.rs
│
├── categories/
│   ├── mod.rs
│   ├── workforce_budget.rs
│   ├── time_budget.rs
│   ├── energy_budget.rs
│   ├── water_budget.rs
│   ├── materials_budget.rs
│   ├── computing_budget.rs
│   ├── land_use_budget.rs
│   ├── emissions_budget.rs
│   └── custom_resource_budget.rs
│
└── conversion/
    ├── mod.rs
    ├── unit_reference.rs
    ├── monetary_cost_reference.rs
    └── resource_cost_mapping.rs
```

Vimbai shall support budgets for resources beyond money.

| Resource         | Example allocation     |
| ---------------- | ---------------------- |
| Electricity      | 50,000 kWh             |
| Water            | 100,000 litres         |
| Labour           | 5,000 hours            |
| Fuel             | 2,000 litres           |
| Computing        | 10,000 processor-hours |
| Carbon emissions | 500 tonnes CO₂e        |
| Land             | 100 hectares           |

Common Units shall own measurement definitions. Environmental shall own environmental measurements and methodologies.

### 19\. Master budgeting

Expand the existing `master_budget.rs`.

```text
src/master_budget/
├── mod.rs
├── master_budget.rs
├── master_budget_definition.rs
├── component_budget.rs
├── component_registry.rs
├── component_dependency.rs
├── budget_dependency_graph.rs
├── dependency_cycle_detection.rs
├── master_budget_execution.rs
│
├── operating/
│   ├── mod.rs
│   ├── sales_component.rs
│   ├── production_component.rs
│   ├── materials_component.rs
│   ├── labour_component.rs
│   └── overhead_component.rs
│
├── financial/
│   ├── mod.rs
│   ├── cash_component.rs
│   ├── capital_component.rs
│   ├── financing_component.rs
│   ├── profit_loss_component.rs
│   └── balance_sheet_component.rs
│
└── reconciliation/
    ├── mod.rs
    ├── component_reconciliation.rs
    ├── dependency_reconciliation.rs
    ├── master_budget_validation.rs
    └── master_budget_summary.rs
```

### Integrated master budget

Strategic objectives and assumptions

Sales

Production

Materials

Labour

Operating expenditure

Capital expenditure

Cash and financing budgets

Projected income statement

Projected balance sheet

Projected cash flow

Integrated master budget

All derived results shall preserve their component dependencies.

### 20\. Projected profit and loss

Expand the existing `profit_loss.rs`.

```text
src/profit_loss/
├── mod.rs
├── budgeted_profit_loss.rs
├── projected_profit_loss.rs
├── revenue_projection.rs
├── cost_of_sales_projection.rs
├── gross_profit_projection.rs
├── operating_expense_projection.rs
├── operating_profit_projection.rs
├── depreciation_reference.rs
├── financing_cost_reference.rs
├── tax_projection_reference.rs
├── net_profit_projection.rs
├── margin_projection.rs
├── profit_loss_comparison.rs
└── legacy_profit_loss_adapter.rs
```

Authoritative actual profit-and-loss statements shall remain in Accounting.

The existing universal 25% tax assumption shall be removed from authoritative projection defaults.

### 21\. Projected balance sheet and cash flow

```text
src/projected_balance_sheet/
├── mod.rs
├── projected_balance_sheet.rs
├── opening_position_reference.rs
├── projected_assets.rs
├── projected_liabilities.rs
├── projected_equity.rs
├── working_capital_projection.rs
├── retained_earnings_projection.rs
├── balance_sheet_consistency.rs
└── projected_position_evidence.rs

src/projected_cash_flow/
├── mod.rs
├── projected_cash_flow.rs
├── operating_cash_flow_projection.rs
├── investing_cash_flow_projection.rs
├── financing_cash_flow_projection.rs
├── non_cash_adjustment_reference.rs
├── cash_flow_consistency.rs
└── cash_flow_projection_evidence.rs
```

Projected statements shall satisfy applicable financial consistency requirements.

A_p=L_p+E_p

Projected transactions shall never automatically become authoritative financial transactions.

### 22\. Activity-based budgeting

```text
src/activity_based_budget/
├── mod.rs
├── activity_budget.rs
├── activity_reference.rs
├── activity_registry.rs
├── activity_hierarchy.rs
├── cost_pool_reference.rs
├── activity_cost_rate.rs
│
├── drivers/
│   ├── mod.rs
│   ├── activity_driver.rs
│   ├── driver_quantity.rs
│   ├── driver_rate.rs
│   ├── driver_unit_reference.rs
│   ├── multiple_drivers.rs
│   └── driver_dependency.rs
│
├── capacity/
│   ├── mod.rs
│   ├── practical_capacity.rs
│   ├── planned_capacity.rs
│   ├── unused_capacity.rs
│   └── capacity_constraint.rs
│
└── calculation/
    ├── mod.rs
    ├── activity_cost_projection.rs
    ├── resource_requirement.rs
    ├── activity_budget_total.rs
    └── calculation_evidence.rs
```

For simple activity-based budgeting:

C=\\sum_{i=1}^{n}q_i r_i

The existing behaviour of preserving the driver rate used when a budget was created shall be retained.

Actual costing shall remain with its authoritative domain owner.

### 23\. Zero-based budgeting

```text
src/zero_based_budget/
├── mod.rs
├── zero_based_budget.rs
├── decision_package.rs
├── decision_package_item.rs
├── expenditure_justification.rs
├── service_level.rs
├── alternative_option.rs
├── minimum_service_requirement.rs
│
├── prioritisation/
│   ├── mod.rs
│   ├── priority_profile.rs
│   ├── priority_criterion.rs
│   ├── weighted_criterion.rs
│   ├── package_ranking.rs
│   ├── dependency_constraint.rs
│   └── ranking_explanation.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── package_evaluation.rs
│   ├── cost_benefit_reference.rs
│   ├── impact_if_reduced.rs
│   ├── impact_if_rejected.rs
│   └── evaluation_evidence.rs
│
└── selection/
    ├── mod.rs
    ├── package_selection.rs
    ├── funding_constraint.rs
    ├── selected_package.rs
    └── rejected_package.rs
```

The existing fixed one-to-five priority scale shall become configurable.

Decision-package items shall become independently addressable.

### 24\. Driver-based, flexible and incremental budgeting

```text
src/driver_based_budget/
├── mod.rs
├── driver_based_budget.rs
├── financial_driver.rs
├── operational_driver.rs
├── driver_relationship.rs
├── driver_formula.rs
├── driver_dependency_graph.rs
├── driver_projection.rs
└── driver_validation.rs

src/flexible_budget/
├── mod.rs
├── flexible_budget.rs
├── activity_level.rs
├── fixed_cost_component.rs
├── variable_cost_component.rs
├── mixed_cost_component.rs
├── step_cost_component.rs
├── flexible_budget_calculation.rs
├── activity_adjusted_budget.rs
└── flexible_budget_variance.rs

src/incremental_budget/
├── mod.rs
├── incremental_budget.rs
├── prior_budget_reference.rs
├── baseline_adjustment.rs
├── inflation_adjustment.rs
├── growth_adjustment.rs
├── structural_adjustment.rs
├── exceptional_adjustment.rs
└── incremental_budget_evidence.rs
```

Flexible budgeting shall distinguish increased expenditure caused by higher production from genuine cost inefficiency.

### 25\. Envelope and goal budgeting

```text
src/envelope_budget/
├── mod.rs
├── envelope_budget.rs
├── spending_envelope.rs
├── envelope_allocation.rs
├── envelope_balance.rs
├── envelope_consumption.rs
├── envelope_transfer.rs
├── envelope_replenishment.rs
├── envelope_rollover.rs
└── envelope_exhaustion.rs

src/goal_budget/
├── mod.rs
├── financial_goal_reference.rs
├── goal_budget.rs
├── target_amount.rs
├── target_date.rs
├── planned_contribution.rs
├── contribution_schedule.rs
├── goal_progress.rs
├── funding_shortfall.rs
├── goal_priority.rs
└── goal_budget_revision.rs
```

An envelope is an allocation of spending authority, not a separate financial asset or bank account.

### 26\. Programme, project and grant budgeting

```text
src/programme_budget/
├── mod.rs
├── programme_budget.rs
├── programme_reference.rs
├── programme_objective.rs
├── programme_allocation.rs
├── programme_resource_plan.rs
├── programme_expenditure_plan.rs
└── programme_budget_performance.rs

src/project_budget/
├── mod.rs
├── project_budget.rs
├── project_reference.rs
├── work_package_reference.rs
├── project_cost_baseline.rs
├── milestone_budget.rs
├── project_contingency.rs
├── cost_to_complete_projection.rs
├── estimate_at_completion.rs
└── project_budget_performance.rs

src/grant_budget/
├── mod.rs
├── grant_budget.rs
├── grant_reference.rs
├── donor_reference.rs
├── funding_agreement_reference.rs
├── eligible_expenditure_profile.rs
├── restricted_allocation.rs
├── cofunding_requirement.rs
├── grant_budget_amendment.rs
├── unspent_grant_allocation.rs
└── grant_budget_performance.rs
```

Contractual restrictions shall originate from authoritative agreements.

Budgeting shall enforce their financial allocation implications.

### 27\. Performance and participatory budgeting

```text
src/performance_budget/
├── mod.rs
├── performance_budget.rs
├── performance_objective.rs
├── outcome_reference.rs
├── output_reference.rs
├── performance_indicator_reference.rs
├── performance_target.rs
├── unit_cost_target.rs
├── resource_outcome_mapping.rs
└── performance_budget_evaluation.rs

src/participatory_budget/
├── mod.rs
├── participatory_budget.rs
├── participation_scope.rs
├── stakeholder_reference.rs
├── allocation_proposal.rs
├── proposal_evaluation.rs
├── voting_result_reference.rs
├── selected_proposal.rs
├── participation_evidence.rs
└── participatory_allocation.rs
```

Participatory budgeting shall support communities, cooperatives, municipalities and other organisations without implementing another voting or identity system.

### 28\. Public-sector budgeting

```text
src/public_sector_budget/
├── mod.rs
├── public_budget.rs
├── government_budget_reference.rs
├── budget_authority.rs
├── fiscal_framework_reference.rs
├── public_resource_plan.rs
│
├── classifications/
│   ├── mod.rs
│   ├── administrative_classification.rs
│   ├── economic_classification.rs
│   ├── functional_classification.rs
│   ├── programme_classification.rs
│   └── funding_classification.rs
│
├── planning/
│   ├── mod.rs
│   ├── annual_public_budget.rs
│   ├── medium_term_expenditure_framework.rs
│   ├── multi_year_public_budget.rs
│   ├── public_investment_plan.rs
│   └── expenditure_ceiling.rs
│
├── authority/
│   ├── mod.rs
│   ├── legislative_approval_reference.rs
│   ├── appropriation_authority.rs
│   ├── expenditure_warrant_reference.rs
│   ├── delegated_budget_authority.rs
│   └── authority_expiry.rs
│
└── execution/
    ├── mod.rs
    ├── public_budget_execution.rs
    ├── departmental_allocation.rs
    ├── programme_allocation.rs
    ├── budget_execution_statement.rs
    └── public_budget_comparison.rs
```

Public-sector budgeting shall accommodate different national constitutions, fiscal frameworks, legislative procedures and expenditure-control systems.

No country's legislation shall be treated as universally applicable.

### 29\. Appropriation control

This is one of the most important existing modules requiring correction.

```text
src/appropriation_control/
├── mod.rs
├── appropriation.rs
├── appropriation_definition.rs
├── appropriation_registry.rs
├── appropriation_authority.rs
├── appropriation_scope.rs
├── appropriation_period.rs
├── appropriation_currency.rs
├── appropriation_status.rs
│
├── balances/
│   ├── mod.rs
│   ├── original_appropriation.rs
│   ├── revised_appropriation.rs
│   ├── allocated_appropriation.rs
│   ├── reserved_appropriation.rs
│   ├── committed_appropriation.rs
│   ├── actual_expenditure.rs
│   ├── available_appropriation.rs
│   └── appropriation_balance.rs
│
├── operations/
│   ├── mod.rs
│   ├── appropriation_creation.rs
│   ├── appropriation_increase.rs
│   ├── appropriation_reduction.rs
│   ├── appropriation_transfer.rs
│   ├── appropriation_reservation.rs
│   ├── appropriation_commitment.rs
│   ├── commitment_liquidation.rs
│   ├── appropriation_release.rs
│   ├── expenditure_refund.rs
│   └── appropriation_expiry.rs
│
├── controls/
│   ├── mod.rs
│   ├── appropriation_limit.rs
│   ├── availability_check.rs
│   ├── overspending_policy.rs
│   ├── commitment_validation.rs
│   ├── expenditure_authorisation.rs
│   ├── exception_authority.rs
│   └── control_decision.rs
│
└── history/
    ├── mod.rs
    ├── appropriation_event.rs
    ├── appropriation_revision.rs
    ├── appropriation_snapshot.rs
    └── appropriation_reconstruction.rs
```

### 29.1 Appropriation mathematics

For a control profile using mutually exclusive reservation, commitment and expenditure balances:

V=A-R-C-E

Where:

* : authorised appropriation.

* : outstanding reservations.

* : outstanding commitments.

* : recognised expenditure under the budget basis.

* : available authority.

### Appropriation control example

Authorised appropriation

Reservations

Commitments

Expenditure

Remaining authority

### $300,000.00

Remaining authority is subject to applicable restrictions.Illustrative calculator only. Production calculations shall use exact monetary arithmetic.

When a commitment becomes expenditure, the corresponding commitment shall be liquidated without double counting.

For example:

| Operation                        | Outstanding commitment | Expenditure |
| -------------------------------- | ---------------------- | ----------- |
| Purchase order approved          | $10,000                | $0          |
| Partial expenditure recognised   | $6,000                 | $4,000      |
| Remaining expenditure recognised | $0                     | $10,000     |

Expenditure exceeding a commitment must either consume additional valid authority or be rejected under the applicable control policy.

### 30\. Allocations

```text
src/allocations/
├── mod.rs
├── budget_allocation.rs
├── allocation_definition.rs
├── allocation_source.rs
├── allocation_destination.rs
├── allocation_amount.rs
├── allocation_hierarchy.rs
├── allocation_constraint.rs
│
├── methods/
│   ├── mod.rs
│   ├── direct_allocation.rs
│   ├── proportional_allocation.rs
│   ├── weighted_allocation.rs
│   ├── formula_allocation.rs
│   ├── priority_allocation.rs
│   ├── needs_based_allocation.rs
│   └── custom_allocation.rs
│
└── validation/
    ├── mod.rs
    ├── allocation_conservation.rs
    ├── allocation_limit.rs
    ├── allocation_rounding.rs
    └── allocation_evidence.rs
```

Allocation hierarchies shall preserve authorised totals.

A parent allocation and its distributed child allocations shall not be counted as independent additional resources.

### 31\. Commitments, encumbrances and reservations

```text
src/commitments/
├── mod.rs
├── budget_commitment.rs
├── commitment_reference.rs
├── commitment_amount.rs
├── commitment_source.rs
├── commitment_status.rs
├── commitment_schedule.rs
├── partial_commitment.rs
├── commitment_amendment.rs
├── commitment_liquidation.rs
├── commitment_release.rs
├── commitment_expiry.rs
└── commitment_history.rs

src/encumbrances/
├── mod.rs
├── encumbrance.rs
├── encumbrance_policy.rs
├── purchase_order_reference.rs
├── contract_reference.rs
├── encumbrance_creation.rs
├── encumbrance_liquidation.rs
├── encumbrance_release.rs
└── encumbrance_history.rs

src/reservations/
├── mod.rs
├── budget_reservation.rs
├── reservation_request.rs
├── reservation_authority.rs
├── reservation_amount.rs
├── reservation_expiry.rs
├── reservation_confirmation.rs
├── reservation_conversion.rs
├── reservation_release.rs
└── reservation_history.rs
```

These concepts shall use a common budget-control model where their meanings overlap.

They must not become three independent systems that count the same expenditure multiple times.

### 32\. Expenditure control

```text
src/expenditure_control/
├── mod.rs
├── expenditure_control_request.rs
├── expenditure_control_context.rs
├── expenditure_control_policy.rs
├── expenditure_control_decision.rs
├── budget_availability_check.rs
├── commitment_requirement.rs
├── expenditure_limit.rs
├── restricted_expenditure_check.rs
├── cumulative_expenditure_check.rs
├── multi_budget_control.rs
├── exception_request.rs
├── exception_approval_reference.rs
├── control_receipt.rs
└── control_evidence.rs
```

Supported decisions:

| Decision             | Meaning                                  |
| -------------------- | ---------------------------------------- |
| Permit               | Applicable budget requirements satisfied |
| Deny                 | Mandatory budget requirement violated    |
| Warning              | Advisory threshold exceeded              |
| Approval required    | Additional approval necessary            |
| Reservation required | Budget authority must be reserved        |
| Indeterminate        | Required information unavailable         |
| Not applicable       | No applicable budget-control requirement |

A Budgeting permit shall never replace Security authorisation.

### 33\. Funding, restrictions and contingencies

```text
src/funding/
├── mod.rs
├── funding_source_reference.rs
├── funding_allocation.rs
├── funding_availability.rs
├── funding_condition.rs
├── funding_schedule.rs
├── funding_gap.rs
└── funding_evidence.rs

src/restrictions/
├── mod.rs
├── budget_restriction.rs
├── restricted_fund_reference.rs
├── eligible_expenditure.rs
├── prohibited_expenditure.rs
├── purpose_restriction.rs
├── period_restriction.rs
├── jurisdiction_restriction.rs
└── restriction_validation.rs

src/contingencies/
├── mod.rs
├── contingency_budget.rs
├── contingency_reserve.rs
├── emergency_allocation.rs
├── contingency_trigger.rs
├── contingency_release.rs
├── contingency_approval_reference.rs
└── contingency_history.rs
```

The following shall remain distinct:

* Budget authority.

* Available cash.

* Committed funding.

* Expected future funding.

* Accounting provisions.

* Contingency allocations.

### 34\. Transfers, amendments and supplementary budgets

```text
src/budget_transfers/
├── mod.rs
├── budget_transfer.rs
├── transfer_source.rs
├── transfer_destination.rs
├── transfer_amount.rs
├── transfer_policy.rs
├── virement.rs
├── transfer_authority.rs
├── transfer_validation.rs
├── transfer_approval.rs
├── transfer_execution.rs
└── transfer_evidence.rs

src/amendments/
├── mod.rs
├── budget_amendment.rs
├── amendment_reason.rs
├── amendment_request.rs
├── amendment_difference.rs
├── amendment_effective_time.rs
├── amendment_authority.rs
├── amendment_approval.rs
├── amendment_execution.rs
└── amendment_history.rs

src/supplementary_budgets/
├── mod.rs
├── supplementary_budget.rs
├── additional_appropriation.rs
├── revised_funding_plan.rs
├── supplementary_authority.rs
├── supplementary_approval.rs
└── supplementary_budget_evidence.rs
```

Transfers shall be atomic.

Amendments shall preserve original approved budgets and identify their authorising decisions.

### 35\. Carry-forward

```text
src/carry_forward/
├── mod.rs
├── carry_forward_policy.rs
├── unspent_allocation.rs
├── outstanding_commitment_reference.rs
├── restricted_balance_reference.rs
├── carry_forward_eligibility.rs
├── carry_forward_calculation.rs
├── carry_forward_authority.rs
├── carry_forward_execution.rs
├── expired_budget_authority.rs
└── carry_forward_evidence.rs
```

Unused appropriations shall not automatically roll into another fiscal year unless applicable authority permits it.

### 36\. Budget versions

```text
src/budget_versions/
├── mod.rs
├── budget_version.rs
├── original_budget.rs
├── approved_budget.rs
├── revised_budget.rs
├── working_budget.rs
├── forecast_budget.rs
├── scenario_budget_reference.rs
├── baseline_snapshot.rs
├── version_comparison.rs
├── version_dependency.rs
├── version_publication.rs
├── version_supersession.rs
└── version_history.rs
```

| Version  | Meaning                       |
| -------- | ----------------------------- |
| Original | Initially approved plan       |
| Revised  | Current authorised plan       |
| Working  | Proposed changes              |
| Forecast | Expected future outcome       |
| Scenario | Hypothetical alternative      |
| Actual   | Authoritative observed result |

Forecasts shall not silently replace approved budgets.

### 37\. Workflow and approvals

```text
src/workflow/
├── mod.rs
├── budget_workflow_reference.rs
├── budget_preparation.rs
├── budget_submission.rs
├── budget_review.rs
├── budget_negotiation.rs
├── budget_revision.rs
├── budget_publication.rs
├── budget_activation.rs
├── budget_reopening.rs
└── budget_closure.rs

src/approvals/
├── mod.rs
├── budget_approval_request.rs
├── approval_scope.rs
├── approval_authority_reference.rs
├── approval_policy_reference.rs
├── approval_threshold_reference.rs
├── segregation_of_duties_reference.rs
├── approval_decision.rs
├── approval_revocation.rs
└── approval_evidence.rs
```

Budgeting shall define valid domain lifecycle transitions.

Automation shall coordinate general workflows. Security shall establish authority.

### 38\. Authoritative actuals

```text
src/actuals/
├── mod.rs
├── actual_observation.rs
├── actual_amount.rs
├── actual_quantity.rs
├── actual_source.rs
├── actual_basis.rs
├── actual_snapshot.rs
├── actual_watermark.rs
├── actual_dimension_mapping.rs
├── actual_period_mapping.rs
│
├── sources/
│   ├── mod.rs
│   ├── accounting_actual_reference.rs
│   ├── ledger_actual_reference.rs
│   ├── operational_actual_reference.rs
│   ├── resource_actual_reference.rs
│   └── external_actual_reference.rs
│
└── reconciliation/
    ├── mod.rs
    ├── actual_completeness.rs
    ├── actual_currency_validation.rs
    ├── actual_scope_validation.rs
    ├── actual_correction.rs
    └── actual_reconciliation_evidence.rs
```

The existing fabricated actual of 95% of budget shall be eliminated.

An actual shall identify its authoritative source, accounting basis, effective period, currency, dimensions and completeness.

### 39\. Variance analysis

```text
src/variance/
├── mod.rs
├── budget_variance.rs
├── variance_definition.rs
├── variance_context.rs
├── variance_basis.rs
├── absolute_variance.rs
├── percentage_variance.rs
├── favourable_variance.rs
├── unfavourable_variance.rs
├── variance_materiality.rs
├── variance_explanation.rs
│
├── categories/
│   ├── mod.rs
│   ├── revenue_variance.rs
│   ├── expenditure_variance.rs
│   ├── price_variance.rs
│   ├── volume_variance.rs
│   ├── quantity_variance.rs
│   ├── efficiency_variance.rs
│   ├── rate_variance.rs
│   ├── mix_variance.rs
│   ├── yield_variance.rs
│   ├── capacity_variance.rs
│   ├── timing_variance.rs
│   ├── exchange_rate_variance.rs
│   └── structural_variance.rs
│
├── decomposition/
│   ├── mod.rs
│   ├── variance_bridge.rs
│   ├── variance_attribution.rs
│   ├── interaction_effect.rs
│   └── unexplained_residual.rs
│
└── evaluation/
    ├── mod.rs
    ├── variance_policy.rs
    ├── metric_direction.rs
    ├── variance_threshold.rs
    ├── variance_classification.rs
    └── variance_evidence.rs
```

Absolute variance:

V=A-B

One supported percentage convention:

V_{\\%}=\\frac{A-B}{|B|}\\times100

Percentage variance against zero shall be explicitly undefined.

Illustrative variance comparison. Higher revenue and higher expenditure require different interpretations.

Favourability shall depend on the metric, objective and applicable policy, not merely the sign.

### 40\. Continuous budget execution

```text
src/budget_execution/
├── mod.rs
├── budget_execution.rs
├── execution_context.rs
├── execution_snapshot.rs
├── execution_position.rs
├── execution_watermark.rs
├── budget_consumption.rs
├── budget_availability.rs
├── incremental_execution.rs
├── historical_execution.rs
├── execution_reconciliation.rs
└── execution_evidence.rs
```

### End-to-end financial processing

Transaction proposed

Application orchestration

Authority and budget controls evaluated

Security and Budgeting

Budget authority reserved where necessary

Budgeting

Accounting treatment determined

Accounting

Authoritative financial transaction committed

Ledger infrastructure

Actual expenditure and commitment reconciled

Budgeting

Reports, variance and projections updated

Budgeting and Reporting

Users shall not wait until the end of the month to discover that a budget has been exceeded.

Strict expenditure controls require atomic authority reservation before financial commitment. Reporting projections may update asynchronously where their freshness and completeness are explicitly disclosed.

### 41\. Budget performance

```text
src/budget_performance/
├── mod.rs
├── budget_performance.rs
├── budget_utilisation.rs
├── expenditure_rate.rs
├── revenue_achievement.rs
├── commitment_utilisation.rs
├── budget_absorption.rs
├── budget_execution_ratio.rs
├── burn_rate.rs
├── remaining_budget.rs
├── expected_completion.rs
├── performance_indicator.rs
├── performance_target_comparison.rs
└── performance_evidence.rs
```

Budget performance shall include financial, operational and resource performance.

Low expenditure does not necessarily indicate good performance. It may indicate delayed delivery, underinvestment or failure to achieve planned objectives.

### 42\. Forecasting

```text
src/forecasting/
├── mod.rs
├── forecast.rs
├── forecast_definition.rs
├── forecast_request.rs
├── forecast_context.rs
├── forecast_target.rs
├── forecast_horizon.rs
├── forecast_model_reference.rs
├── forecast_assumptions.rs
├── forecast_input_snapshot.rs
├── forecast_result.rs
├── forecast_version.rs
│
├── methods/
│   ├── mod.rs
│   ├── historical_trend.rs
│   ├── growth_projection.rs
│   ├── seasonal_projection.rs
│   ├── driver_based_projection.rs
│   ├── moving_average_reference.rs
│   ├── exponential_smoothing_reference.rs
│   ├── regression_reference.rs
│   ├── time_series_reference.rs
│   └── custom_forecast_model.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── forecast_accuracy.rs
│   ├── forecast_bias.rs
│   ├── forecast_error_reference.rs
│   ├── backtesting.rs
│   ├── model_comparison.rs
│   └── forecast_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── forecast_creation.rs
    ├── forecast_refresh.rs
    ├── forecast_revision.rs
    ├── forecast_publication.rs
    └── forecast_archival.rs
```

Common Statistics shall provide reusable regression, time-series, probability and estimation algorithms.

Budgeting shall apply them to financial planning.

### 43\. Rolling forecasts

```text
src/rolling_forecast/
├── mod.rs
├── rolling_forecast.rs
├── rolling_forecast_definition.rs
├── rolling_horizon.rs
├── rolling_frequency.rs
├── rolling_period.rs
├── rolling_policy.rs
├── period_append.rs
├── period_expiry.rs
├── actual_incorporation.rs
├── remaining_period_projection.rs
├── incremental_forecast_refresh.rs
├── forecast_baseline_comparison.rs
├── rolling_forecast_history.rs
└── rolling_forecast_evidence.rs
```

Illustrative rolling forecast with actual observations and future projections kept distinct.

Forecast periods shall become independently addressable rather than requiring whole-record rewrites.

### 44\. Scenario budgeting and analysis

```text
src/scenario_budget/
├── mod.rs
├── scenario_budget.rs
├── scenario_budget_definition.rs
├── scenario_budget_baseline.rs
├── scenario_assumption_set.rs
├── scenario_budget_line.rs
├── scenario_budget_execution.rs
├── scenario_budget_comparison.rs
│
├── profiles/
│   ├── mod.rs
│   ├── baseline_scenario.rs
│   ├── optimistic_scenario.rs
│   ├── pessimistic_scenario.rs
│   ├── severe_scenario.rs
│   ├── recovery_scenario.rs
│   └── custom_scenario.rs
│
└── results/
    ├── mod.rs
    ├── scenario_budget_result.rs
    ├── scenario_difference.rs
    └── scenario_budget_evidence.rs

src/scenario_analysis/
├── mod.rs
├── scenario_analysis.rs
├── scenario_analysis_request.rs
├── scenario_analysis_context.rs
├── scenario_comparison.rs
├── scenario_metric.rs
├── scenario_outcome.rs
├── scenario_difference.rs
├── scenario_tradeoff.rs
├── scenario_feasibility.rs
├── scenario_constraint_violation.rs
├── scenario_ranking_policy.rs
├── scenario_explanation.rs
└── scenario_analysis_evidence.rs
```

Scenario evaluation shall support arbitrary numbers of scenarios within available resource budgets.

Risk classifications shall originate from explicit policies and authoritative Risk assessments.

### 45\. Typed scenario modelling

```text
src/scenario_modeling/
├── mod.rs
├── scenario_model.rs
├── model_definition.rs
├── model_registry.rs
├── model_version.rs
├── model_context.rs
├── model_input.rs
├── model_output.rs
│
├── variables/
│   ├── mod.rs
│   ├── model_variable.rs
│   ├── variable_identity.rs
│   ├── variable_type.rs
│   ├── variable_unit.rs
│   ├── variable_currency.rs
│   ├── variable_constraint.rs
│   └── variable_dependency.rs
│
├── expressions/
│   ├── mod.rs
│   ├── expression_reference.rs
│   ├── expression_validation.rs
│   ├── dimensional_validation.rs
│   ├── expression_dependency.rs
│   └── expression_result.rs
│
├── rules/
│   ├── mod.rs
│   ├── modelling_rule.rs
│   ├── rule_condition.rs
│   ├── rule_action.rs
│   ├── rule_priority.rs
│   ├── rule_dependency.rs
│   ├── rule_conflict.rs
│   ├── rule_execution_order.rs
│   └── rule_evidence.rs
│
├── execution/
│   ├── mod.rs
│   ├── model_execution.rs
│   ├── dependency_graph.rs
│   ├── cycle_detection.rs
│   ├── incremental_execution.rs
│   ├── deterministic_execution.rs
│   └── execution_trace.rs
│
└── what_if/
    ├── mod.rs
    ├── what_if_request.rs
    ├── variable_override.rs
    ├── what_if_execution.rs
    ├── what_if_result.rs
    ├── affected_output.rs
    └── what_if_evidence.rs
```

Financial meaning shall be established through typed variables and explicit model definitions.

The engine shall not identify financial concepts by searching for words in variable names.

Synthetic affected-account allocations shall be eliminated.

### 46\. What-if financial planning

### Illustrative financial planning model

Baseline revenue$100,000.00

Baseline expenditure$70,000.00

Revenue change10%

Expenditure change5%

Projected revenue

### $110,000.00

Projected expenditure

### $73,500.00

Projected profit

### $36,500.00

Projected margin

### 33.18%

Simplified pre-tax scenario. Production models shall use authoritative financial inputs and exact monetary arithmetic.

The production engine shall support interconnected financial and operational variables, rather than being restricted to simple revenue and expense multipliers.

### 47\. Sensitivity analysis

```text
src/sensitivity_analysis/
├── mod.rs
├── sensitivity_analysis.rs
├── sensitivity_request.rs
├── sensitivity_target.rs
├── sensitivity_variable.rs
├── sensitivity_baseline.rs
├── sensitivity_range.rs
├── sensitivity_step.rs
│
├── methods/
│   ├── mod.rs
│   ├── one_way_sensitivity.rs
│   ├── two_way_sensitivity.rs
│   ├── multi_variable_sensitivity.rs
│   ├── local_sensitivity.rs
│   ├── global_sensitivity_reference.rs
│   ├── elasticity.rs
│   ├── break_even_sensitivity.rs
│   └── threshold_sensitivity.rs
│
└── results/
    ├── mod.rs
    ├── sensitivity_result.rs
    ├── sensitivity_ranking.rs
    ├── sensitivity_matrix.rs
    ├── sensitivity_curve.rs
    ├── sensitivity_explanation.rs
    └── sensitivity_evidence.rs
```

Correct conventional elasticity, where defined:

\\varepsilon=
\\frac{\\Delta Y/Y_0}{\\Delta X/X_0}

The existing reciprocal calculation shall be corrected.

Sensitivity shall be measured through actual model execution.

### 48\. Stress testing and uncertainty

```text
src/stress_testing/
├── mod.rs
├── budget_stress_test.rs
├── stress_scenario.rs
├── stress_variable.rs
├── combined_shock.rs
├── reverse_stress_test.rs
├── funding_shortfall_test.rs
├── revenue_shock.rs
├── cost_shock.rs
├── exchange_rate_shock.rs
├── stress_result.rs
└── stress_evidence.rs

src/uncertainty/
├── mod.rs
├── budget_uncertainty.rs
├── assumption_distribution_reference.rs
├── scenario_probability.rs
├── confidence_interval_reference.rs
├── prediction_interval_reference.rs
├── simulation_request.rs
├── simulation_result.rs
├── expected_budget_outcome.rs
├── outcome_quantile_reference.rs
└── uncertainty_evidence.rs
```

Statistics shall own reusable probability distributions and simulation algorithms.

Risk shall own enterprise risk governance.

Budgeting shall apply their results to financial plans.

### 49\. Budget optimisation

```text
src/optimisation/
├── mod.rs
├── budget_optimisation.rs
├── optimisation_objective.rs
├── decision_variable.rs
├── budget_constraint.rs
├── resource_constraint.rs
├── minimum_service_constraint.rs
├── funding_constraint.rs
├── legal_constraint_reference.rs
├── optimisation_solver_reference.rs
├── feasible_allocation.rs
├── infeasible_allocation.rs
├── optimisation_result.rs
├── tradeoff_analysis.rs
└── optimisation_evidence.rs
```

Optimisation shall support competing objectives, limited resources, mandatory expenditure, minimum service requirements and institutional constraints.

Reusable mathematical solvers shall not be duplicated.

### 50\. Consolidated and intercompany budgeting

```text
src/consolidation/
├── mod.rs
├── consolidated_budget.rs
├── consolidation_scope.rs
├── consolidation_hierarchy.rs
├── component_budget_reference.rs
├── consolidation_mapping.rs
├── consolidation_basis.rs
├── budget_aggregation.rs
├── elimination_reference.rs
├── consolidation_difference.rs
├── consolidated_budget_validation.rs
└── consolidation_evidence.rs

src/intercompany/
├── mod.rs
├── intercompany_budget_reference.rs
├── intercompany_revenue_plan.rs
├── intercompany_expense_plan.rs
├── intercompany_funding_plan.rs
├── reciprocal_budget_matching.rs
├── budget_elimination_request.rs
└── intercompany_budget_reconciliation.rs
```

Budgeting shall consolidate planned information.

Actual financial consolidation and accounting elimination rules shall remain with Accounting.

### 51\. Multicurrency budgeting

```text
src/multicurrency/
├── mod.rs
├── budget_currency_reference.rs
├── transaction_currency_budget.rs
├── functional_currency_budget.rs
├── presentation_currency_budget.rs
├── budget_exchange_rate_reference.rs
├── exchange_rate_assumption.rs
├── constant_currency_comparison.rs
├── currency_translation_request.rs
├── exchange_rate_variance.rs
├── currency_restatement_reference.rs
└── currency_translation_evidence.rs
```

Every currency supported by the Common Currency registry shall be usable where applicable.

Planned exchange rates and actual exchange rates shall remain distinct.

No implicit cross-currency addition shall be permitted.

### 52\. Monetary precision

Expand the existing `figures.rs` into budgeting-specific numerical semantics.

```text
src/figures/
├── mod.rs
├── budget_amount.rs
├── budget_ratio.rs
├── budget_percentage.rs
├── budget_quantity.rs
├── budget_rounding_policy.rs
├── allocation_residual.rs
├── undefined_ratio.rs
├── numerical_validation.rs
└── legacy_figures_adapter.rs
```

Mandatory requirements:

* Use authoritative `vimbai_common::Money`.

* Preserve supported arbitrary-precision internal monetary arithmetic.

* Respect the established six-decimal wire boundary where applicable.

* Never introduce another Money implementation.

* Never silently convert malformed amounts to zero.

* Never impose two-decimal internal rounding.

* Distinguish zero, missing, unavailable and undefined values.

* Declare statistical approximation and numerical error bounds.

### 53\. Monitoring and notifications

```text
src/monitoring/
├── mod.rs
├── budget_health.rs
├── budget_availability_monitor.rs
├── budget_threshold_monitor.rs
├── overspending_monitor.rs
├── underspending_monitor.rs
├── revenue_shortfall_monitor.rs
├── commitment_monitor.rs
├── forecast_deterioration_monitor.rs
├── funding_gap_monitor.rs
├── stale_actual_monitor.rs
└── monitoring_snapshot.rs

src/notifications/
├── mod.rs
├── budget_notification_request.rs
├── budget_threshold_alert.rs
├── budget_exhaustion_alert.rs
├── revenue_shortfall_alert.rs
├── forecast_change_alert.rs
├── approval_required_alert.rs
├── appropriation_expiry_alert.rs
└── notification_receipt_reference.rs
```

Budgeting shall identify financial conditions. Automation shall coordinate triggers. Communication infrastructure shall deliver notifications.

### 54\. Cross-domain integration architecture

Integration modules shall contain Budgeting-specific ports, requests, responses, references and evidence contracts.

They shall not introduce prohibited direct domain-to-domain dependencies.

```text
src/integration/
├── mod.rs
│
├── accounting/
│   ├── mod.rs
│   ├── accounting_account_reference.rs
│   ├── accounting_actual_query.rs
│   ├── accounting_actual_snapshot.rs
│   ├── accounting_basis_reference.rs
│   ├── budget_actual_mapping.rs
│   ├── accounting_correction_observation.rs
│   └── accounting_evidence.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_transaction_reference.rs
│   ├── ledger_entry_reference.rs
│   ├── ledger_snapshot_reference.rs
│   ├── ledger_watermark_reference.rs
│   ├── financial_commit_receipt.rs
│   ├── financial_reversal_observation.rs
│   └── budget_effect_correlation.rs
│
├── costing/
│   ├── mod.rs
│   ├── cost_pool_reference.rs
│   ├── cost_driver_reference.rs
│   ├── standard_cost_reference.rs
│   ├── actual_cost_reference.rs
│   └── costing_evidence.rs
│
├── treasury/
│   ├── mod.rs
│   ├── liquidity_position_reference.rs
│   ├── cash_forecast_reference.rs
│   ├── financing_plan_reference.rs
│   ├── funding_availability_reference.rs
│   ├── debt_service_reference.rs
│   └── treasury_evidence.rs
│
├── procurement/
│   ├── mod.rs
│   ├── requisition_reference.rs
│   ├── purchase_order_reference.rs
│   ├── procurement_commitment_request.rs
│   ├── purchase_order_amendment.rs
│   ├── commitment_liquidation_request.rs
│   └── procurement_evidence.rs
│
├── payroll/
│   ├── mod.rs
│   ├── workforce_plan_reference.rs
│   ├── salary_budget_input.rs
│   ├── benefits_budget_input.rs
│   ├── payroll_actual_reference.rs
│   └── payroll_budget_evidence.rs
│
├── assets/
│   ├── mod.rs
│   ├── asset_acquisition_reference.rs
│   ├── asset_replacement_reference.rs
│   ├── maintenance_cost_reference.rs
│   ├── depreciation_projection_reference.rs
│   └── asset_budget_evidence.rs
│
├── inventory/
│   ├── mod.rs
│   ├── inventory_requirement_reference.rs
│   ├── inventory_purchase_plan.rs
│   ├── inventory_consumption_reference.rs
│   ├── inventory_cost_reference.rs
│   └── inventory_budget_evidence.rs
│
├── investment/
│   ├── mod.rs
│   ├── investment_plan_reference.rs
│   ├── investment_income_projection.rs
│   ├── investment_appraisal_reference.rs
│   └── investment_budget_evidence.rs
│
├── banking/
│   ├── mod.rs
│   ├── bank_account_reference.rs
│   ├── bank_balance_reference.rs
│   ├── expected_payment_reference.rs
│   └── banking_evidence.rs
│
├── liabilities/
│   ├── mod.rs
│   ├── obligation_reference.rs
│   ├── settlement_schedule_reference.rs
│   └── liability_budget_evidence.rs
│
├── insurance/
│   ├── mod.rs
│   ├── premium_projection_reference.rs
│   ├── claims_projection_reference.rs
│   └── insurance_budget_evidence.rs
│
├── pensions/
│   ├── mod.rs
│   ├── contribution_projection_reference.rs
│   ├── benefit_payment_reference.rs
│   └── pension_budget_evidence.rs
│
├── environmental/
│   ├── mod.rs
│   ├── environmental_resource_reference.rs
│   ├── emissions_budget_input.rs
│   ├── restoration_expenditure_reference.rs
│   └── environmental_budget_evidence.rs
│
├── risk/
│   ├── mod.rs
│   ├── budget_risk_signal.rs
│   ├── financial_risk_reference.rs
│   ├── scenario_risk_reference.rs
│   └── risk_evidence.rs
│
├── actuarial/
│   ├── mod.rs
│   ├── actuarial_assumption_reference.rs
│   ├── actuarial_projection_reference.rs
│   ├── expected_claims_reference.rs
│   ├── pension_cash_flow_reference.rs
│   ├── demographic_projection_reference.rs
│   └── actuarial_budget_evidence.rs
│
├── tax/
│   ├── mod.rs
│   ├── tax_regime_reference.rs
│   ├── tax_projection_request.rs
│   ├── tax_projection_result.rs
│   └── tax_projection_evidence.rs
│
├── compliance/
│   ├── mod.rs
│   ├── budget_requirement_reference.rs
│   ├── appropriation_requirement_reference.rs
│   └── compliance_evidence.rs
│
├── analytics/
│   ├── mod.rs
│   ├── budget_metric_descriptor.rs
│   ├── budget_dataset.rs
│   ├── variance_dataset.rs
│   └── analytical_evidence.rs
│
├── audit/
│   ├── mod.rs
│   ├── budget_audit_event.rs
│   ├── approval_evidence_reference.rs
│   ├── amendment_evidence_reference.rs
│   ├── commitment_evidence_reference.rs
│   └── audit_procedure_request.rs
│
├── automation/
│   ├── mod.rs
│   ├── budgeting_action_descriptor.rs
│   ├── budgeting_trigger_descriptor.rs
│   ├── recurring_budget_request.rs
│   ├── forecast_refresh_request.rs
│   └── budget_action_receipt.rs
│
├── intelligence/
│   ├── mod.rs
│   ├── budgeting_signal.rs
│   ├── overspending_signal.rs
│   ├── revenue_shortfall_signal.rs
│   ├── unusual_assumption_signal.rs
│   ├── allocation_recommendation.rs
│   └── recommendation_explanation.rs
│
├── security/
│   ├── mod.rs
│   ├── budget_resource_descriptor.rs
│   ├── budget_access.rs
│   ├── budget_revision_authority.rs
│   ├── appropriation_authority.rs
│   ├── delegated_authority_reference.rs
│   ├── security_decision_reference.rs
│   └── security_evidence.rs
│
├── monetization/
│   ├── mod.rs
│   ├── budgeting_capability.rs
│   ├── entitlement_reference.rs
│   ├── book_capability_profile.rs
│   ├── entitlement_decision_reference.rs
│   └── offline_entitlement_reference.rs
│
└── reporting/
    ├── mod.rs
    ├── budget_report_request.rs
    ├── budget_summary_dataset.rs
    ├── budget_actual_comparison.rs
    ├── appropriation_report.rs
    ├── forecast_report.rs
    ├── scenario_comparison_report.rs
    └── report_snapshot_reference.rs
```

Grouping integrations under one directory is a proposed maintainability improvement over scattering integration modules throughout the crate.

### 55\. Actuarial integration

Budgeting shall consume actuarial results without duplicating actuarial mathematics.

| Actuarial capability          | Budgeting application                |
| ----------------------------- | ------------------------------------ |
| Mortality projections         | Long-term pension budgets            |
| Longevity projections         | Retirement benefit expenditure       |
| Morbidity projections         | Healthcare expenditure plans         |
| Claims frequency              | Insurance claims budgets             |
| Claims severity               | Expected insurance expenditure       |
| Pension cash-flow projections | Contribution and benefit budgets     |
| Demographic projections       | Government social protection budgets |
| Stochastic loss estimates     | Contingency planning                 |
| Reinsurance projections       | Insurance financial plans            |

Actuarial shall calculate the applicable actuarial estimates.

Budgeting shall allocate and plan financial resources using those estimates.

Accounting shall determine recognition. Ledger infrastructure shall record authoritative financial transactions.

### 56\. Analytics and Intelligence integration

Budgeting shall own the financial meaning of budget-specific metrics.

Analytics shall provide general analytical exploration, cross-domain analysis and reusable analytical infrastructure.

Intelligence shall identify patterns and recommendations, including repeated overruns, unrealistic assumptions, unused allocations, funding shortages and deteriorating forecasts.

No recommendation shall silently amend an approved budget.

### 57\. Monetization and universal Book support

In accordance with the previously established Personal Book policy, Personal Basic shall exclude budgeting, while applicable paid capabilities begin at the $3 subscription tier.

However, neither prices nor subscription tiers shall be hardcoded into Budgeting.

Monetization shall own entitlement decisions.

| Book                       | Applicable capabilities                        |
| -------------------------- | ---------------------------------------------- |
| Personal                   | Income, expenses, envelopes and goals          |
| Household                  | Shared resources and family spending           |
| Community                  | Contributions, programmes and shared resources |
| Sole trader                | Revenue, expenditure and operating budgets     |
| Company                    | Master budgets and consolidated planning       |
| Government                 | Appropriations and public expenditure          |
| International organisation | Multi-year, multicurrency programme budgets    |

Adding another Book shall require a capability profile and applicable integration, not rewriting the budgeting engine.

### 58\. Economic events

```text
src/economic_events/
├── mod.rs
├── budget_created.rs
├── budget_submitted.rs
├── budget_approved.rs
├── budget_revised.rs
├── allocation_created.rs
├── appropriation_authorised.rs
├── budget_reserved.rs
├── commitment_established.rs
├── commitment_liquidated.rs
├── commitment_released.rs
├── budget_transfer_completed.rs
├── budget_actual_updated.rs
├── budget_threshold_exceeded.rs
├── forecast_revised.rs
├── budget_expired.rs
├── event_correlation.rs
└── event_provenance.rs
```

Budgeting shall publish domain-specific events using the authoritative shared event contracts.

Budget-control events are not necessarily financial accounting entries.

### 59\. Evidence and historical reconstruction

```text
src/evidence/
├── mod.rs
├── budget_evidence.rs
├── assumption_evidence.rs
├── approval_evidence.rs
├── allocation_evidence.rs
├── commitment_evidence.rs
├── expenditure_evidence.rs
├── forecast_evidence.rs
├── model_execution_evidence.rs
└── evidence_manifest.rs

src/history/
├── mod.rs
├── budget_history.rs
├── budget_line_history.rs
├── allocation_history.rs
├── appropriation_history.rs
├── commitment_history.rs
├── forecast_history.rs
├── assumption_history.rs
├── effective_time_query.rs
├── recorded_time_query.rs
└── historical_reconstruction.rs
```

Vimbai shall distinguish:

| Temporal perspective | Meaning                              |
| -------------------- | ------------------------------------ |
| Effective time       | When a budget decision applies       |
| Recorded time        | When Vimbai learned about it         |
| Approval time        | When authority was granted           |
| Forecast time        | When an estimate was produced        |
| Observation time     | When actual information was measured |

Historical reconstruction shall support both what was known at a particular time and subsequently corrected information.

### 60\. Validation and privacy

```text
src/validation/
├── mod.rs
├── budget_validation.rs
├── budget_line_validation.rs
├── dimension_validation.rs
├── period_validation.rs
├── currency_validation.rs
├── amount_validation.rs
├── quantity_validation.rs
├── assumption_validation.rs
├── allocation_validation.rs
├── appropriation_validation.rs
├── commitment_validation.rs
├── expenditure_validation.rs
├── transfer_validation.rs
├── model_validation.rs
├── forecast_validation.rs
├── scenario_validation.rs
├── consolidation_validation.rs
├── evidence_validation.rs
└── validation_report.rs

src/privacy/
├── mod.rs
├── budgeting_privacy_context.rs
├── sensitive_budget_reference.rs
├── salary_budget_protection.rs
├── strategic_plan_protection.rs
├── budget_redaction.rs
├── data_minimisation.rs
└── privacy_evidence.rs
```

Invalid, incomplete or unauthorised financial information shall never be transformed into plausible-looking authoritative results.

### 61\. Persistence

```text
src/persistence/
├── mod.rs
├── budget_repository.rs
├── budget_line_repository.rs
├── budget_version_repository.rs
├── allocation_repository.rs
├── appropriation_repository.rs
├── commitment_repository.rs
├── reservation_repository.rs
├── assumption_repository.rs
├── forecast_repository.rs
├── forecast_period_repository.rs
├── scenario_repository.rs
├── model_repository.rs
├── evidence_repository.rs
├── query_contract.rs
├── pagination.rs
├── streaming_query.rs
├── atomic_operation_contract.rs
└── persistence_error.rs
```

The existing `vimbai_store` integration shall be preserved and strengthened.

Budgeting shall not implement another database engine.

Large budgets shall support incremental updates, indexed queries, pagination, streaming and snapshot-consistent retrieval.

### 62\. Concurrency

```text
src/concurrency/
├── mod.rs
├── budget_revision.rs
├── budget_line_revision.rs
├── allocation_revision.rs
├── appropriation_revision.rs
├── concurrent_budget_edit.rs
├── concurrent_reservation.rs
├── concurrent_commitment.rs
├── concurrent_expenditure.rs
├── concurrent_transfer.rs
├── expected_revision.rs
├── atomic_budget_control_contract.rs
└── concurrency_conflict.rs
```

Consider an appropriation with $100 remaining and two simultaneous requests for $80.

Under strict expenditure controls, both requests must not independently succeed using the same stale balance.

The authoritative reservation mechanism shall ensure that the first successful reservation leaves $20 and the competing request is evaluated against the remaining authority.

This shall apply across threads, processes, devices and distributed deployments.

### 63\. Idempotency and recovery

```text
src/idempotency/
├── mod.rs
├── budget_operation_identity.rs
├── allocation_operation_identity.rs
├── commitment_operation_identity.rs
├── reservation_operation_identity.rs
├── expenditure_operation_identity.rs
├── transfer_operation_identity.rs
├── forecast_execution_identity.rs
├── duplicate_request.rs
├── conflicting_payload.rs
└── operation_receipt.rs

src/recovery/
├── mod.rs
├── interrupted_budget_operation.rs
├── interrupted_allocation.rs
├── interrupted_transfer.rs
├── interrupted_commitment.rs
├── interrupted_forecast.rs
├── uncertain_financial_commit.rs
├── orphaned_reservation.rs
├── authoritative_receipt_lookup.rs
├── budget_effect_reconciliation.rs
├── recovery_checkpoint.rs
└── recovery_evidence.rs
```

If Ledger infrastructure commits a financial transaction but Budgeting fails before updating its execution position, recovery shall locate the authoritative financial commit receipt.

It shall not blindly repost the transaction.

### 64\. Offline-first budgeting

```text
src/offline/
├── mod.rs
├── offline_budget_context.rs
├── local_budget_registry.rs
├── local_budget_creation.rs
├── local_budget_revision.rs
├── local_budget_execution.rs
├── local_actual_snapshot.rs
├── local_forecast_execution.rs
├── local_scenario_execution.rs
├── offline_authority_reference.rs
├── offline_allocation_rights.rs
├── pending_remote_confirmation.rs
└── offline_recovery.rs
```

| Capability                          | Offline support target                             |
| ----------------------------------- | -------------------------------------------------- |
| Create budgets                      | Yes                                                |
| Edit authorised budgets             | Yes                                                |
| View historical budgets             | Yes                                                |
| Calculate local forecasts           | Yes                                                |
| Execute scenarios                   | Yes                                                |
| Perform sensitivity analysis        | Yes                                                |
| Compare available actuals           | Yes                                                |
| Generate budget reports             | Yes                                                |
| Enforce delegated spending rights   | Where provisioned                                  |
| Confirm current remote availability | Requires connectivity or valid delegated authority |

Disconnected devices must not each assume that they possess the entire remaining institutional appropriation.

Strict offline spending controls require bounded, pre-authorised spending rights or an equivalent approved mechanism.

### 65\. Synchronisation, distributed operation and federation

```text
src/synchronisation/
├── mod.rs
├── budget_sync_contract.rs
├── budget_change.rs
├── budget_line_change.rs
├── allocation_change.rs
├── commitment_change.rs
├── actual_snapshot_change.rs
├── forecast_change.rs
├── concurrent_revision_conflict.rs
├── approval_conflict.rs
├── allocation_conflict.rs
└── synchronisation_evidence.rs

src/distributed/
├── mod.rs
├── budget_partition.rs
├── organisation_partition.rs
├── appropriation_partition.rs
├── planning_execution_partition.rs
├── forecast_execution_partition.rs
├── worker_ownership_reference.rs
├── distributed_control_reference.rs
├── partition_recovery.rs
└── distributed_evidence.rs

src/federation/
├── mod.rs
├── federated_budget_context.rs
├── participating_organisation.rs
├── shared_programme_budget.rs
├── cross_organisation_allocation.rs
├── federated_budget_summary.rs
├── federated_authority_reference.rs
├── federated_evidence_reference.rs
└── federation_conflict.rs
```

Organisations shall be independently capable of operating their Budgeting infrastructure.

Failure in one organisation, forecast or scenario execution shall not bring down the entire Vimbai system.

General replication and consensus infrastructure shall remain outside Budgeting.

### 66\. Dynamic resource management

```text
src/resources/
├── mod.rs
├── budgeting_resource_profile.rs
├── budget_line_budget.rs
├── forecast_execution_budget.rs
├── scenario_execution_budget.rs
├── simulation_budget.rs
├── optimisation_budget.rs
├── memory_budget.rs
├── storage_budget.rs
├── computation_budget.rs
├── batch_policy.rs
├── streaming_policy.rs
├── execution_cancellation.rs
├── execution_checkpoint.rs
├── backpressure.rs
└── resource_exhaustion.rs
```

There shall be no arbitrary hardcoded architectural maximum for:

* Budget lines.

* Organisations.

* Departments.

* Accounts.

* Dimensions.

* Scenarios.

* Planning periods.

* Currencies.

* Forecast models.

* Appropriations.

Actual execution shall remain bounded by available hardware, configured resource policies and security constraints.

### 67\. International standards and interoperability

```text
src/interoperability/
├── mod.rs
├── budget_interchange_profile.rs
├── budget_classification_mapping.rs
├── account_mapping.rs
├── dimension_mapping.rs
├── fiscal_period_mapping.rs
├── currency_mapping.rs
├── public_budget_mapping.rs
├── standard_version_reference.rs
└── compatibility_assessment.rs
```

| Framework                 | Applicable purpose                                |
| ------------------------- | ------------------------------------------------- |
| IPSAS 24                  | Budget information presentation where applicable  |
| IFRS                      | Projected financial presentation references       |
| IMF GFS                   | Public financial classifications                  |
| COFOG                     | Government functional classification              |
| PEFA                      | Public financial management assessment references |
| OECD budgeting frameworks | Applicable budgeting practices                    |
| National legislation      | Appropriations and expenditure authority          |
| ISO 4217                  | Currency references                               |
| ISO 8601                  | Temporal interchange                              |
| XBRL                      | Applicable financial information interchange      |
| AAOIFI                    | Applicable Islamic financial planning references  |

Common Standards and Classification shall own their respective reference information.

Supporting a framework shall not automatically constitute certified compliance.

### 68\. Imports and exports

```text
src/imports/
├── mod.rs
├── budget_import_request.rs
├── import_profile.rs
├── import_mapping.rs
├── spreadsheet_budget_reference.rs
├── csv_budget_reference.rs
├── external_budget_reference.rs
├── scanned_budget_reference.rs
├── historical_budget_import.rs
├── import_validation.rs
└── import_receipt.rs

src/exports/
├── mod.rs
├── budget_export_request.rs
├── budget_export.rs
├── appropriation_export.rs
├── commitment_export.rs
├── forecast_export.rs
├── scenario_export.rs
├── historical_budget_export.rs
├── evidence_export.rs
├── export_manifest.rs
└── export_validation.rs
```

Multimodal and OCR+ shall extract information from physical budgets and documents.

Budgeting shall validate, map and interpret the extracted financial planning information.

### 69\. Migration and compatibility

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_budget_migration.rs
├── legacy_budget_line_migration.rs
├── legacy_appropriation_migration.rs
├── legacy_commitment_migration.rs
├── legacy_activity_budget_migration.rs
├── legacy_zero_based_budget_migration.rs
├── legacy_master_budget_migration.rs
├── legacy_profit_loss_migration.rs
├── legacy_rolling_forecast_migration.rs
├── legacy_scenario_migration.rs
├── legacy_model_migration.rs
├── legacy_sensitivity_migration.rs
├── synthetic_actual_detection.rs
├── placeholder_forecast_detection.rs
├── numerical_precision_migration.rs
├── historical_preservation.rs
├── migration_validation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs

src/compatibility/
├── mod.rs
├── legacy_budget_api.rs
├── legacy_appropriation_api.rs
├── legacy_activity_budget_api.rs
├── legacy_master_budget_api.rs
├── legacy_profit_loss_api.rs
├── legacy_forecast_api.rs
├── legacy_scenario_api.rs
├── legacy_sensitivity_api.rs
├── legacy_zero_based_api.rs
├── legacy_record_mapping.rs
├── schema_compatibility.rs
└── deprecation.rs
```

Incorrect historical calculations shall remain identifiable as legacy results.

Migration shall not silently invent replacement actuals or overwrite historical evidence.

### 70\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── budget_diagnostic.rs
├── appropriation_diagnostic.rs
├── allocation_diagnostic.rs
├── commitment_diagnostic.rs
├── forecast_diagnostic.rs
├── scenario_diagnostic.rs
├── model_diagnostic.rs
├── variance_diagnostic.rs
├── migration_diagnostic.rs
└── diagnostic_redaction.rs
```

Diagnostics shall be structured, actionable and privacy-preserving.

### 71\. Reference data

```text
data/
├── methodologies/
│   ├── fixed/
│   ├── flexible/
│   ├── incremental/
│   ├── zero_based/
│   ├── activity_based/
│   ├── driver_based/
│   ├── envelope/
│   ├── performance/
│   └── custom/
│
├── book-profiles/
│   ├── personal/
│   ├── household/
│   ├── community/
│   ├── sole_trader/
│   ├── company/
│   ├── government/
│   └── international/
│
├── budget-templates/
├── dimension-profiles/
├── classification-mappings/
├── public-sector-profiles/
├── appropriation-profiles/
├── allocation-profiles/
├── approval-profiles/
├── variance-profiles/
├── forecast-model-profiles/
├── scenario-templates/
├── synthetic-reference-budgets/
├── reference-calculations/
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

Reference templates shall be versioned and explicitly distinguished from production financial assumptions.

### 72\. Machine-readable contracts

```text
contracts/
├── crate-contract.toml
├── dependencies.toml
├── invariants.toml
├── budget-contract.toml
├── budget-line-contract.toml
├── dimension-contract.toml
├── period-contract.toml
├── assumption-contract.toml
├── methodology-contract.toml
├── allocation-contract.toml
├── appropriation-contract.toml
├── commitment-contract.toml
├── reservation-contract.toml
├── expenditure-control.toml
├── budget-transfer.toml
├── amendment-contract.toml
├── version-contract.toml
├── approval-contract.toml
├── actuals-contract.toml
├── variance-contract.toml
├── forecast-contract.toml
├── scenario-contract.toml
├── model-contract.toml
├── sensitivity-contract.toml
├── consolidation-contract.toml
├── accounting-integration.toml
├── ledger-integration.toml
├── actuarial-integration.toml
├── entitlement-integration.toml
├── concurrency-contract.toml
├── idempotency-contract.toml
├── security-contract.toml
├── offline-contract.toml
├── recovery-contract.toml
└── compatibility.toml
```

The final contract format shall be reconciled with Vimbai's authoritative repository conventions.

### 73\. Schemas

```text
schemas/
├── budget.schema.json
├── budget-line.schema.json
├── budget-dimension.schema.json
├── budget-period.schema.json
├── budget-assumption.schema.json
├── budget-version.schema.json
├── budget-allocation.schema.json
├── appropriation.schema.json
├── budget-reservation.schema.json
├── budget-commitment.schema.json
├── expenditure-control-request.schema.json
├── expenditure-control-decision.schema.json
├── budget-transfer.schema.json
├── budget-amendment.schema.json
├── budget-approval.schema.json
├── actual-snapshot.schema.json
├── variance-result.schema.json
├── forecast.schema.json
├── forecast-period.schema.json
├── scenario.schema.json
├── planning-model.schema.json
├── model-variable.schema.json
├── sensitivity-result.schema.json
├── consolidated-budget.schema.json
├── budget-evidence.schema.json
└── export-manifest.schema.json
```

Schemas shall not redefine authoritative Money, Currency, identity or shared event contracts.

### 74\. Proposed Rust public interface

The following is an illustrative target interface, not existing repository code.

```rust
#![forbid(unsafe_code)]

pub trait BudgetPlanning {
    fn create_budget(
        &self,
        request: CreateBudgetRequest,
        context: &BudgetingContext,
    ) -> Result<BudgetReceipt, BudgetError>;

    fn revise_budget(
        &self,
        request: ReviseBudgetRequest,
        context: &BudgetingContext,
    ) -> Result<BudgetReceipt, BudgetError>;

    fn query_budget(
        &self,
        request: BudgetQuery,
        context: &BudgetingContext,
    ) -> Result<BudgetSnapshot, BudgetError>;
}

pub trait BudgetControl {
    fn reserve_authority(
        &self,
        request: ReservationRequest,
        context: &BudgetingContext,
    ) -> Result<ReservationReceipt, BudgetError>;

    fn evaluate_expenditure(
        &self,
        request: ExpenditureControlRequest,
        context: &BudgetingContext,
    ) -> Result<ControlDecision, BudgetError>;

    fn reconcile_financial_commit(
        &self,
        receipt: FinancialCommitReceipt,
        context: &BudgetingContext,
    ) -> Result<BudgetEffectReceipt, BudgetError>;
}

pub trait BudgetForecasting {
    fn execute_forecast(
        &self,
        request: ForecastRequest,
        context: &BudgetingContext,
    ) -> Result<ForecastResult, BudgetError>;

    fn execute_scenario(
        &self,
        request: ScenarioRequest,
        context: &BudgetingContext,
    ) -> Result<ScenarioResult, BudgetError>;
}
```

The final interfaces shall be reconciled against actual storage, application orchestration, security and shared foundation contracts.

### 75\. Proposed error architecture

```text
BudgetError
├── InvalidBudget
├── InvalidBudgetLine
├── InvalidDimension
├── InvalidPeriod
├── InvalidCurrency
├── InvalidAmount
├── MissingAssumption
├── MissingActual
├── UnsupportedMethodology
├── InvalidAllocation
├── AllocationExceeded
├── AppropriationExceeded
├── InsufficientBudgetAuthority
├── InvalidCommitment
├── InvalidReservation
├── InvalidLiquidation
├── InvalidTransfer
├── ApprovalRequired
├── AuthorityExpired
├── AccessDenied
├── EntitlementUnavailable
├── ConcurrentModification
├── DuplicateOperation
├── ConflictingOperation
├── ModelDependencyCycle
├── InvalidModel
├── ForecastUnavailable
├── UndefinedRatio
├── ResourceExhausted
├── IncompleteSnapshot
├── SynchronisationConflict
├── RecoveryRequired
├── CorruptedRecord
├── PersistenceFailure
└── UnsupportedVersion
```

Errors shall preserve actionable context without exposing sensitive financial information.

### 76\. Fundamental financial guarantees

| Guarantee               | Mandatory requirement                                   |
| ----------------------- | ------------------------------------------------------- |
| Atomicity               | Budget-control operations complete consistently         |
| Consistency             | Budget invariants remain valid                          |
| Isolation               | Concurrent operations cannot consume the same authority |
| Durability              | Committed budget decisions survive failures             |
| Immutability            | Approved historical versions remain preserved           |
| Determinism             | Equivalent declared inputs produce equivalent results   |
| Idempotency             | Retries do not duplicate budget effects                 |
| Traceability            | Results preserve sources and authorising decisions      |
| Recoverability          | Interrupted operations can be reconciled                |
| Monetary exactness      | No authoritative floating-point money                   |
| Allocation conservation | No unexplained creation of budget authority             |
| Forecast integrity      | No fabricated model results                             |
| Scenario isolation      | Hypothetical results remain separate from actuals       |
| Completeness            | No silent truncation of budget records                  |
| Privacy                 | Sensitive plans remain protected                        |
| Sovereignty             | Independent self-hosting remains supported              |

### 77\. Proposed user experience

The graphical interface shall remain outside the Rust domain crate.

### Budgeting

Illustrative Personal Book

Monthly spending budget

### $1,500.00

Spent

### $1,080

Remaining

### $420

72% of budget used

Housing

$500 / $500

Food

$280 / $350

Transport

$140 / $200

Utilities

$110 / $150

Other

$50 / $300

Synthetic demonstration data.

Institutional Books shall expose additional views for departmental budgets, commitments, appropriations, restricted funds, consolidated budgets, scenario modelling and forecasts.

### 78\. Architectural relationship

### Vimbai Budgeting architecture

All applicable Vimbai Books

Application orchestration

Budgeting domain

Financial planning

Budget definitions

Resource allocations

Appropriation control

Commitments

Budget execution

Variance analysis

Forecasting

Scenario modelling

Sensitivity analysis

Budget optimisation

Historical versions

Authoritative integration contracts

Accounting

Ledger Core

Treasury

Risk

Actuarial

Analytics

Audit

Automation

Security

Procurement

Payroll

Monetization

Shared foundations

Money

Currency

Calendar

Units

Statistics

Financial Math

Valuation

Standards

Economic Events

This represents information flow and responsibility, not a verified direct Cargo dependency graph.

### 79\. Prohibited duplication across Vimbai

| Responsibility                    | Authoritative owner   |
| --------------------------------- | --------------------- |
| Exact monetary arithmetic         | Common Money          |
| Currency definitions              | Currency              |
| Measurement units                 | Units                 |
| Commodity definitions             | Commodities           |
| Jurisdiction definitions          | Jurisdiction          |
| Temporal arithmetic               | Calendar              |
| Economic classifications          | Classification        |
| Standards metadata                | Standards             |
| Market observations               | Market Data           |
| Valuation mathematics             | Valuation             |
| Interest and discount mathematics | Financial Math        |
| Actuarial estimation              | Actuarial             |
| Shared event definitions          | Economic Events       |
| Contractual terms                 | Contracts             |
| Statistical algorithms            | Statistics            |
| Financial instrument definitions  | Financial Instruments |
| Actual accounting recognition     | Accounting            |
| Actual financial statements       | Accounting            |
| Double-entry validation           | Ledger Core           |
| Ledger hash chains                | Ledger Core           |
| Authoritative financial posting   | Ledger infrastructure |
| Financial reversals               | Ledger infrastructure |
| Asset administration              | Assets                |
| Liability administration          | Liabilities           |
| Ownership administration          | Ownership             |
| Portfolio administration          | Investment            |
| Liquidity management              | Treasury              |
| Enterprise risk assessment        | Risk                  |
| Insurance administration          | Insurance             |
| Pension administration            | Pensions              |
| Environmental measurements        | Environmental         |
| General analytical infrastructure | Analytics             |
| Independent audit assessment      | Audit                 |
| General workflow execution        | Automation            |
| Bank account administration       | Banking               |
| Tax calculations                  | Tax                   |
| Payroll processing                | Payroll               |
| Stock administration              | Inventory             |
| Identity and access control       | Identity, RBAC, ABAC  |
| Zero-trust enforcement            | Security              |
| Subscription entitlements         | Monetization          |
| Intelligent recommendations       | Intelligence          |
| OCR and multimodal extraction     | Multimodal            |
| Database engines                  | Storage               |
| General replication               | Synchronisation       |
| Financial planning                | Budgeting             |
| Budget allocations                | Budgeting             |
| Appropriation control             | Budgeting             |
| Budget reservations               | Budgeting             |
| Budget commitments                | Budgeting             |
| Budget versions                   | Budgeting             |
| Budget variance                   | Budgeting             |
| Budget-specific forecasting       | Budgeting             |
| Financial planning scenarios      | Budgeting             |
| Budget performance                | Budgeting             |

These proposed ownership assignments require final cross-crate reconciliation.

### 80\. Testing architecture

```text
tests/
├── budgets/
│   ├── budget_creation.rs
│   ├── budget_line_identity.rs
│   ├── intentional_zero_budget.rs
│   ├── multidimensional_budget.rs
│   └── budget_validation.rs
│
├── methodologies/
│   ├── fixed_budget.rs
│   ├── flexible_budget.rs
│   ├── incremental_budget.rs
│   ├── activity_based_budget.rs
│   ├── zero_based_budget.rs
│   ├── driver_based_budget.rs
│   └── envelope_budget.rs
│
├── appropriations/
│   ├── appropriation_creation.rs
│   ├── appropriation_availability.rs
│   ├── appropriation_exhaustion.rs
│   ├── appropriation_recovery.rs
│   ├── supplementary_appropriation.rs
│   └── appropriation_expiry.rs
│
├── commitments/
│   ├── commitment_creation.rs
│   ├── partial_liquidation.rs
│   ├── excess_liquidation_rejection.rs
│   ├── commitment_release.rs
│   └── duplicate_commitment.rs
│
├── controls/
│   ├── overspending_rejection.rs
│   ├── restricted_expenditure.rs
│   ├── multi_budget_control.rs
│   ├── reservation_expiry.rs
│   └── authorised_exception.rs
│
├── actuals/
│   ├── authoritative_actual.rs
│   ├── missing_actual.rs
│   ├── synthetic_actual_rejection.rs
│   ├── actual_correction.rs
│   └── actual_watermark.rs
│
├── variance/
│   ├── revenue_variance.rs
│   ├── expense_variance.rs
│   ├── zero_budget_variance.rs
│   ├── price_volume_decomposition.rs
│   └── flexible_budget_variance.rs
│
├── forecasting/
│   ├── forecast_execution.rs
│   ├── rolling_forecast.rs
│   ├── forecast_accuracy.rs
│   ├── missing_assumption.rs
│   ├── forecast_versioning.rs
│   └── fabricated_confidence_rejection.rs
│
├── scenarios/
│   ├── scenario_isolation.rs
│   ├── typed_variables.rs
│   ├── model_dependencies.rs
│   ├── model_cycle_rejection.rs
│   ├── rule_priority.rs
│   ├── sensitivity_elasticity.rs
│   └── deterministic_execution.rs
│
├── concurrency/
│   ├── concurrent_reservations.rs
│   ├── concurrent_commitments.rs
│   ├── concurrent_transfers.rs
│   └── concurrent_budget_revisions.rs
│
├── recovery/
│   ├── interrupted_transfer.rs
│   ├── interrupted_forecast.rs
│   ├── uncertain_financial_commit.rs
│   └── duplicate_budget_effect.rs
│
├── security/
│   ├── cross_book_access.rs
│   ├── unauthorised_amendment.rs
│   ├── unauthorised_appropriation.rs
│   ├── segregation_of_duties.rs
│   └── expired_authority.rs
│
├── offline/
│   ├── offline_budget_creation.rs
│   ├── offline_forecast.rs
│   ├── delegated_spending_rights.rs
│   └── synchronisation_conflict.rs
│
├── integration/
│   ├── accounting_contract.rs
│   ├── ledger_contract.rs
│   ├── treasury_contract.rs
│   ├── procurement_contract.rs
│   ├── payroll_contract.rs
│   ├── actuarial_contract.rs
│   ├── monetization_contract.rs
│   └── automation_contract.rs
│
├── migration/
│   ├── legacy_budgets.rs
│   ├── legacy_appropriations.rs
│   ├── legacy_forecasts.rs
│   ├── legacy_scenarios.rs
│   └── legacy_sensitivity.rs
│
├── property/
│   ├── allocation_conservation.rs
│   ├── monetary_exactness.rs
│   ├── commitment_invariants.rs
│   ├── transfer_atomicity.rs
│   ├── deterministic_forecasts.rs
│   └── historical_reconstruction.rs
│
└── fixtures/
    ├── personal/
    ├── household/
    ├── company/
    ├── government/
    ├── international/
    ├── reference_models/
    └── legacy_records/
```

Cross-domain end-to-end tests shall execute at the appropriate application or workspace layer.

### 81\. Performance benchmarks

```text
benches/
├── budget_line_creation.rs
├── large_budget_query.rs
├── multidimensional_aggregation.rs
├── allocation_execution.rs
├── appropriation_control.rs
├── concurrent_reservations.rs
├── concurrent_commitments.rs
├── incremental_budget_execution.rs
├── variance_calculation.rs
├── rolling_forecast.rs
├── scenario_execution.rs
├── sensitivity_analysis.rs
├── consolidated_budget.rs
├── historical_reconstruction.rs
└── resource_constrained_budgeting.rs
```

Performance shall be verified on representative mobile, desktop, server and distributed hardware profiles.

No unsupported transaction-per-second or scalability claims shall be made.

### 82\. Documentation architecture

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── BUDGET-METHODOLOGIES.md
├── MULTIDIMENSIONAL-BUDGETING.md
├── FINANCIAL-PLANNING.md
├── MASTER-BUDGETING.md
├── ACTIVITY-BASED-BUDGETING.md
├── ZERO-BASED-BUDGETING.md
├── ENVELOPE-BUDGETING.md
├── PUBLIC-SECTOR-BUDGETING.md
├── APPROPRIATION-CONTROL.md
├── ALLOCATION-MATHEMATICS.md
├── COMMITMENT-CONTROL.md
├── EXPENDITURE-CONTROL.md
├── BUDGET-TRANSFERS.md
├── BUDGET-VERSIONING.md
├── BUDGET-APPROVALS.md
├── ACTUALS-INTEGRATION.md
├── VARIANCE-MATHEMATICS.md
├── CONTINUOUS-BUDGETING.md
├── FORECASTING.md
├── ROLLING-FORECASTS.md
├── SCENARIO-MODELLING.md
├── SENSITIVITY-MATHEMATICS.md
├── STRESS-TESTING.md
├── BUDGET-OPTIMISATION.md
├── CONSOLIDATED-BUDGETING.md
├── MULTICURRENCY-BUDGETING.md
├── MONETARY-PRECISION.md
├── ACCOUNTING-INTEGRATION.md
├── LEDGER-INTEGRATION.md
├── TREASURY-INTEGRATION.md
├── ACTUARIAL-INTEGRATION.md
├── ANALYTICS-INTEGRATION.md
├── MONETIZATION-INTEGRATION.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
├── CONCURRENCY-MODEL.md
├── IDEMPOTENCY.md
├── RECOVERY-MODEL.md
├── OFFLINE-MODEL.md
├── DISTRIBUTED-MODEL.md
├── FEDERATION.md
├── INTEROPERABILITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

Every source file shall receive a corresponding implementation contract defining its purpose, ownership, dependencies, inputs, outputs, algorithms, invariants, security, concurrency, precision, recovery, compatibility, resource requirements, testing and freeze criteria.

### 83\. Migration of every existing module

| Existing source file     | Expanded destination                                                                  |
| ------------------------ | ------------------------------------------------------------------------------------- |
| lib.rs                   | Public crate facade                                                                   |
| activity_based_budget.rs | activity_based_budget/                                                                |
| appropriation_control.rs | Appropriation, commitment, reservation and expenditure-control modules                |
| budget_register.rs       | Budget register, definitions and actuals                                              |
| figures.rs               | Budget-specific numerical semantics                                                   |
| master_budget.rs         | Master budgets, variance and forecasting                                              |
| profit_loss.rs           | Projected profit and loss; actual statement responsibility reconciled with Accounting |
| rolling_forecast.rs      | Versioned rolling forecasts                                                           |
| scenario_analysis.rs     | Scenario evaluation                                                                   |
| scenario_budget.rs       | Extensible scenario budgets                                                           |
| scenario_modeling.rs     | Typed financial model execution                                                       |
| sensitivity_analysis.rs  | Correct model-based sensitivity analysis                                              |
| zero_based_budget.rs     | Decision packages and expenditure justification                                       |

No existing functionality shall be removed without a documented migration or compatibility decision.

### 84\. Implementation sequence

| Phase | Required implementation                                   |
| ----- | --------------------------------------------------------- |
| 1     | Complete repository-wide source and dependency inspection |
| 2     | Reconcile authoritative domain ownership                  |
| 3     | Establish canonical budgeting identities                  |
| 4     | Correct monetary precision                                |
| 5     | Eliminate fabricated actuals                              |
| 6     | Implement multidimensional budget definitions             |
| 7     | Establish calendar and period contracts                   |
| 8     | Implement versioned assumptions                           |
| 9     | Implement independently addressable budget lines          |
| 10    | Implement complete paginated retrieval                    |
| 11    | Implement historical budget versions                      |
| 12    | Correct appropriation mathematics                         |
| 13    | Implement atomic reservations                             |
| 14    | Correct commitment liquidation                            |
| 15    | Implement expenditure controls                            |
| 16    | Implement atomic budget transfers                         |
| 17    | Implement amendments and supplementary budgets            |
| 18    | Integrate authoritative Accounting actuals                |
| 19    | Correct variance calculations                             |
| 20    | Implement continuous budget execution                     |
| 21    | Expand activity-based budgeting                           |
| 22    | Expand zero-based budgeting                               |
| 23    | Implement flexible and driver-based budgeting             |
| 24    | Implement envelope and goal budgeting                     |
| 25    | Implement programme, project and grant budgets            |
| 26    | Implement public-sector budgeting profiles                |
| 27    | Implement integrated master budgets                       |
| 28    | Reconcile projected financial statements                  |
| 29    | Establish forecasting contracts                           |
| 30    | Expand rolling forecasts                                  |
| 31    | Remove placeholder forecasts                              |
| 32    | Implement typed scenario modelling                        |
| 33    | Correct sensitivity mathematics                           |
| 34    | Implement uncertainty and stress testing                  |
| 35    | Integrate optimisation                                    |
| 36    | Implement consolidated budgeting                          |
| 37    | Implement multicurrency budgeting                         |
| 38    | Integrate Actuarial and Statistics                        |
| 39    | Integrate Analytics and Intelligence                      |
| 40    | Integrate Automation and Monetization                     |
| 41    | Implement security and privacy                            |
| 42    | Implement concurrency and idempotency                     |
| 43    | Implement failure recovery                                |
| 44    | Implement offline spending authority                      |
| 45    | Implement synchronisation conflict handling               |
| 46    | Implement distributed and federated operation             |
| 47    | Migrate existing records                                  |
| 48    | Complete compatibility verification                       |
| 49    | Execute financial correctness and security tests          |
| 50    | Validate production performance                           |

Every phase shall deliver working, tested functionality rather than placeholder files.

### 85\. Production acceptance requirements

### Acceptance checklist

0/30

Exact monetary arithmetic

No fabricated actuals

No placeholder forecasts

No fabricated confidence intervals

No universal hardcoded financial assumptions

Multidimensional budget lines

Intentional zero budgets

Complete record retrieval

Immutable original approved budgets

Correct appropriation availability

Correct commitment liquidation

Atomic reservations

Concurrent expenditure protection

Atomic budget transfers

Authoritative Accounting integration

Correct variance interpretation

Continuous budget execution

Extensible budgeting methodologies

Versioned rolling forecasts

Typed scenario models

Correct sensitivity mathematics

Scenario and actual isolation

Multicurrency support

Actuarial integration without duplication

Offline budgeting

Recoverable financial integration

Book-specific entitlements

No duplication of Ledger Core

Safe Rust enforcement

Passing financial and security tests

Proposed verification criteria. Unchecked items are not necessarily absent from the existing implementation; they have not been certified by this inspection.

### 86\. D4 design readiness assessment

| Requirement                              | Status                           |
| ---------------------------------------- | -------------------------------- |
| Actual repository accessed               | Completed                        |
| Current commit pinned                    | Completed                        |
| Complete crate directory inventory       | Completed                        |
| Cargo manifest inspection                | Completed                        |
| Public module inspection                 | Completed                        |
| All existing functional modules sampled  | Completed                        |
| Complete line-by-line source inspection  | Outstanding                      |
| Existing weaknesses identified           | Completed for inspected portions |
| Comprehensive architecture               | Drafted                          |
| Expanded nested directory structure      | Drafted                          |
| Domain boundaries                        | Drafted                          |
| Migration strategy                       | Drafted                          |
| Mathematical requirements                | Drafted                          |
| Full workspace dependency reconciliation | Outstanding                      |
| Storage atomicity verification           | Outstanding                      |
| Complete Ledger integration verification | Outstanding                      |
| Complete AGENTS.md reconciliation        | Outstanding                      |
| Formal individual file contracts         | Outstanding                      |
| Security threat modelling                | Outstanding                      |
| Mathematical conformance testing         | Outstanding                      |
| D4 freeze approval                       | Outstanding                      |

### 87\. Repository verification limitations

This design is grounded in the actual Budgeting crate at commit:

```text
cc68b53b8c4487ecce5f3bbdb22547d80caf8dbe
```

I retrieved the complete crate directory inventory, complete Cargo manifest, complete `lib.rs` and the first 1,900–2,200 characters of every remaining Rust source file.

The Repository Manager initially rejected the combined source request because of its output budget. Smaller requests succeeded.

The existing structure and documented legacy behaviours are therefore verified. However, full implementation bodies, every consumer, the complete workspace dependency graph and all repository governance documents have not been inspected in this turn.

The proposed expanded directories, interfaces and ownership boundaries are architectural recommendations, not claims of existing implementation.

No repository files have been modified, no tests have been executed, and D4 readiness has not yet been established.

### 88\. Final architectural decision

Retain and strengthen:

```text
rust/crates/domains/budgeting/
```

Retain the existing package:

```text
vimbai_service_budgeting
```

Do not create a separate Budgeting V2 crate.

The fundamental separation shall be:

| Component      | Fundamental responsibility                           |
| -------------- | ---------------------------------------------------- |
| Budgeting      | What resources are planned, allocated and authorised |
| Accounting     | What has financially occurred                        |
| Ledger Core    | Integrity of authoritative financial recording       |
| Treasury       | Cash, liquidity and funding management               |
| Financial Math | Reusable financial calculations                      |
| Statistics     | Statistical estimation                               |
| Actuarial      | Actuarial estimation                                 |
| Analytics      | Analytical exploration                               |
| Risk           | Financial uncertainty and exposure                   |
| Automation     | Workflow execution                                   |
| Security       | Authorisation and protection                         |
| Audit          | Independent examination of evidence                  |

Vimbai Budgeting shall become a universal, continuous financial planning and resource-control infrastructure, scalable from a single individual using an offline mobile device to sovereign governments and international organisations, without duplicating Ledger Core or other authoritative Vimbai crates.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 096 reconciliation.** A model projection, financed amount or fixed master-budget placeholder does not establish posted balance or authority to spend. See [xtask companion coverage](../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

**Batch 078 implementation handoff reconciliation.** Budgeting owns immutable proposed cash input revisions; existing mutable rolling forecast remains separate. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Restricted capacity, reservations, budget approval and qualified incurred use remain separate, even when numerical totals agree. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Separate the existing appropriation compatibility surface from a gated project encumbrance profile; advisory check is not serialized budget admission. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns approved budget revisions, commitments and planning evidence.

# Does not own

This file does not own financial posting, procurement, money movement, or source actuals.

# Invariants

Observed pinned source `rust/crates/domains/budgeting/src/budget_register.rs:198` (`pub fn list_budgets<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {`): Budgeting exposes a scoped budget collection independently from variance operations and forecast records.

Revision 70 source evidence: Pinned source rust/crates/domains/budgeting/BUDGETING-DESIGN.md (blob 22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b): The design prescribes mutually exclusive balances and concurrency protection; the pinned Budgeting crate has a legacy appropriation implementation.

Required behavior: Introduce a qualified control capability without replacing the existing endpoint or actuals reporting shape. Test against concurrent claims and retained historic versions.

Revision 55 source observation at 2187ba166dcc (blob 22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b): The owner design separates commitments, expenditure controls and actual integration.

Proposed qualified behavior: Use an immutable approved baseline, version-fenced reservations and separately attested actuals; Budgeting must never authorize payment or write ledger entries.

Revision 37 source observation at 2187ba166dcc (blob 22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b): Budgeting contains an internal budget register and appropriation-control services, not verified statutory enactment.

Proposed protected behavior: Keep forecast, budget and signed appropriation separate. Execute reservations under an enacted instrument and the effective allotment, not budget check or cash on hand.

Revision 26 source observation at 2187ba166dcc (blob 22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b): The existing design spans draft and monitoring capabilities; published code still has placeholder forecasts and user-entered actuals.
Proposed protected behavior: Define append-only approved plans, separately authorized budget reservations, consumption, release and carry-forward, and owner-backed actual cuts. Budgeting may authorize capacity only; it does not approve procurement, send funds or post journals. Scenario outputs remain isolated from all authority lanes.

Reconciliation rule: Preserve budget identity, approved edition and observed data cut independently of calculation results and display label; listing does not imply spending authority.

# Integration

```text
authorized budget facts, exact amounts and owner evidence
   ↓
scoped budgeting owner
   ↓
authorized plan and report consumers
```

# Scalability

No semantic limit is imposed on approved item counts or amount precision. Bound working sets by explicit per-scope policy.

# Determinism

Freeze input and policy versions; order equivalent effects by stable ID.

# Resource safety

Use Safe Rust with bounded native concurrency; release provisional resources on failure.

# Errors

Distinguish refused, incomplete, conflicting and unknown outcomes.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Protected representation: Retain source and destination controlled slice keys, version and amount for each authorized amendment.

Persist legal and Book scope, fiscal period, currency, approved plan revision, exact amounts, and immutable source receipts.

# Testing

File-specific proposed acceptance (NotRun): Provide synthetic budget B1 draft and B2 approved with identical title and amount; list both revisions, approval evidence distinct and no expenditure effect.

Proposed acceptance IDs BPX01, BPX02, BPX03, BPX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PF01, PF03, PF04, PF07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BF01, BF02, BF03, BF04, BF05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

PF70-02 (NotRun): A USD100 authority gets two concurrent valid USD70 and USD50 reservations. Expected: No more than USD100 is reserved. After the first reservation is committed or released the same demand is counted once. PF70-03 (NotRun): USD30 of a USD70 open commitment becomes verified budget-basis expenditure. Expected: Keep USD40 outstanding commitment plus USD30 actual, with no double deduction; accounting recognition remains qualified separately. PF70-12 (NotRun): A forecast predicts expense while authoritative ledger coverage is absent, then actual exact zero arrives. Expected: Forecast remains hypothetical, missing actual is not estimated or zero, and verified zero gets its own source and cut.


---

[Original pinned companion retained verbatim above.]
## Revision 26: approved plan, budget movements and actual evidence

1. Freeze each plan against Book, period calendar, currency, category/account
   mapping revision, approved line values and current authority. Approval
   captures immutable plan digest and scope; a replacement plan links its
   predecessor and explicitly carries outstanding reservations. It cannot
   silently clear or duplicate reservations or change posted history.
2. Use one operation key per scoped reservation, spend application, release
   or refund, and an expected budget balance revision. Match command
   fingerprints on replay. Reconstruct a missing summary from verified
   movements; never infer no commit from a missing projection or timeout.
3. In one durable boundary validate the positive typed amount and policy
   eligibility, compare available capacity and the original commitment
   remainder, then append exact movement and updated balance receipt.
   Define available = approved - outstanding commitments - recognized spend.
   Spending from a commitment reduces its unused part and records spend;
   release only affects the unused commitment. Approved refund or reversal
   reduces eligible spend, without silently reissuing a commitment.
   Reject stale revision, duplicate source effect or unsupported atomicity.
4. A capacity reservation is not acceptance, a supplier liability, a bank
   payment or a journal. Forecast scenarios can project metrics, not change
   approved authority. Verified actuals require independent owner cut
   and appropriate account/currency/basis mappings, with explicit coverage
   by period. Keep editable manual actuals in their own source class.
5. Before promoting a report verify its approved plan version, actual cut,
   complete expected accounts and currency, recurrence assumptions, and signs.
   Missing coverage cannot become zero, favorable variance or healthy
   liquidity. Calculate percentage only with a suitable nonzero denominator
   and keep displayed rounding separate. Historical reports remain immutable;
   changes create a superseding edition with named evidence.


## Revision 55 qualified budget, forecast and variance handoff

The new path is proposed, not a status upgrade of the legacy service. Retain compatibility defaults such as the old master-budget 95% stand-in for a missing actual on the legacy display path only. Keep public legacy shapes unchanged and do not map those values to recognized actuals.

### Required typed boundaries

- PlanRevision: tenant, Book, plan ID, predecessor, revision, fiscal calendar/version and immutable approved content digest. Each line carries purpose, currency/unit, exact approved amount and valid interval. Drafts never modify active headroom.
- BudgetCommand: original scoped operation ID, canonical request digest, expected active revision, command kind (reserve, consume, release or transfer) and exact signed/currency amounts. Consume names a parent reservation and unique independent owner evidence; transfer names both line IDs and a single policy-admitted amount.
- BudgetReceipt: scope, operation ID, committed plan/balance revision, input digest, amount, previous/new revision and authoritative transaction receipt. It proves only Budgeting state. There are no payment or ledger writes here.
- ActualObservation: source owner and ID, exact amount/currency, source revision, accounting period, recorded cut and evidence class (for example posted ledger versus external settlement). Source ownership validates evidence; Budgeting only projects it.
- ForecastEdition: calendar and ordered dated buckets, baseline revision, actuals cut, scenario parent/driver revisions, method version and exact values or declared approximations. Forecast, actual, missing, stale and projected fallback have distinct serialization states. Never overwrite published editions.
- VarianceObservation: comparable baseline and actual IDs, actual minus plan, optional signed ratio if the denominator is nonzero, direction-specific favorability, precision metadata and coverage. Explanation is separate. A proposed journal is not recognized correction.

### Mutation protocol

Authorize tenant, Book and purpose before lookups. Validate exact units, nonnegative command magnitudes and scope before opening a transaction. Compare active revision, authority epoch and expected balances within the storage write fence; count held and consumed in available headroom without counting the same dollars twice. For normal reserve and release, never create negative held amounts. Consume allocates verified actuals once and never exceeds the eligible reservation remainder. Preserve prior actuals on release. For transfer, validate both active line revisions and common unit/currency, lock in stable ID order or use equivalent atomic compare-and-swap, and commit both sides with one receipt. Reject insufficient headroom or stale authorization without a partial effect. Concurrent reservations for USD 70 under a USD 100 cap yield one success. After a lost response, look up the original scoped ID and digest; matching retries return the original receipt, different payloads conflict, and unknown is not an abort. Keep a durable recovery path; don't retry with a new ID.

### Comparison and migration

Do not compare amounts or quantities across currencies, calendar definitions, description-only aliases or source periods until explicitly mapped with an effective conversion policy. Keep original amounts, versioned conversions and rounding residuals. Page using a continuation tied to cut and authorization epoch, and require independent source coverage before releasing qualified aggregates. The expected total never proves page completeness. Migrate by one-to-one revision and commitment mappings, then reconcile exact amounts and independent receipts. Any unmapped historical authority or active commitment blocks cutover for that scope. Preserve source writer until the activation barrier commits.

Use native Safe Rust concurrency, checked arithmetic and configured resource budgets. Don't wait on a network read while holding a mutation lock. The BPX cases remain **NotRun** until exact implementation build, backend and owner evidence are observed.


### Revision 70: Fiscal control evidence

Pinned source rust/crates/domains/budgeting/BUDGETING-DESIGN.md (blob 22ee64f2ec6dda5d2d27c3ce2f20ac00dae50c5b): The design prescribes mutually exclusive balances and concurrency protection; the pinned Budgeting crate has a legacy appropriation implementation.

Proposed: Introduce a qualified control capability without replacing the existing endpoint or actuals reporting shape. Test against concurrent claims and retained historic versions.

Acceptance: PF70-02 (NotRun): A USD100 authority gets two concurrent valid USD70 and USD50 reservations. Expected: No more than USD100 is reserved. After the first reservation is committed or released the same demand is counted once. PF70-03 (NotRun): USD30 of a USD70 open commitment becomes verified budget-basis expenditure. Expected: Keep USD40 outstanding commitment plus USD30 actual, with no double deduction; accounting recognition remains qualified separately. PF70-12 (NotRun): A forecast predicts expense while authoritative ledger coverage is absent, then actual exact zero arrives. Expected: Forecast remains hypothetical, missing actual is not estimated or zero, and verified zero gets its own source and cut.

### Revision 70: Atomic public budget controls and recovery

Use one scoped logical demand identity bound to versioned `(tenant, book, appropriation, currency, fiscal_period, purpose, Money, operation_id, immutable_digest)`. Compute capacity on mutually exclusive state: authorised amount minus open reservations minus outstanding commitments minus owner-verified budget-basis actuals. A USD70 open commitment partly liquidated by USD30 becomes USD40 outstanding and USD30 actual, not USD70 outstanding plus USD30 actual. Expiry or release applies only to still-outstanding amounts.

Commit qualified financial control effects, expected-revision changes and idempotency receipt at one authoritative storage boundary; if the required capability is unsupported, return unsupported or an explicitly pending coordination result. Repeated identity and same digest returns original outcome; changed digest collides; transport failure does not imply rollback. For the existing legacy endpoint, transaction-row creation before balance update is a documented compatibility path, not proof of atomic protected control. On interrupted operations reconcile original record and independent owner receipt before retrying. Never post a new journal to fill a budget projection gap.

Keep legal permission, budget availability, restricted funding, cash and ledger posting independently evidenced. Freeze original and revised approved budgets, prohibit forecast replacing actuals, and expose source gaps rather than fabricating actuals. Start with isolated synthetic tests for concurrent claims, split liquidation, staged amendment, transfer rollback and migration with mismatched fiscal links. Existing tests validate baseline behavior only; they do not qualify the proposed protected protocol.

## Rev154: Budgeting file-level implementation readiness

The pinned map contains 1,557 Rust paths. This overlay adds 1,458 missing colocated contracts and preserves original source and design content. [Acceptance and compatibility](BUDGETING-ACCEPTANCE-154.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
