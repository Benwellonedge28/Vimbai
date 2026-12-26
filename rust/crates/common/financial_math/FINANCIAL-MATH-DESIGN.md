**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Financial Mathematics Infrastructure

### Comprehensive design document for `common/financial_math/`

The proposed `vimbai_financial_math` crate shall become the authoritative foundation for reusable financial mathematics throughout Vimbai.

It shall provide mathematically correct, deterministic, precision-controlled and independently verifiable financial calculations, supporting individuals, households, communities, businesses, financial institutions, governments and international organisations.

It must operate from a single offline mobile device to distributed institutional infrastructure without arbitrary hardcoded business limits, mandatory external services or duplicated calculation engines.

Financial Mathematics shall own how financial quantities are calculated. Valuation shall own how those calculations are applied to economic measurement. Accounting shall own recognition and reporting. Ledger Core shall protect authoritative financial recording.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Repository Manager and inspected its common foundation directory.

| Property                 | Details                                                                 |
| ------------------------ | ----------------------------------------------------------------------- |
| Repository               | Benwellonedge28/Vimbai                                                  |
| Inspected commit         | 7b5bbffc4e7bee61ebca07a0147e31514d971de9                                |
| Proposed directory       | rust/crates/common/financial_math/                                      |
| Proposed package         | vimbai_financial_math                                                   |
| Proposed design document | FINANCIAL-MATH-DESIGN.md                                                |
| Architecture layer       | Common foundation                                                       |
| Language                 | Safe Rust                                                               |
| Target design readiness  | D4                                                                      |
| Deployment               | Offline, mobile, desktop, self-hosted, cloud, distributed and federated |

### 1.1 Verified existing common structure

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

* All ten previously discussed common foundation design documents, including Valuation, are now present in the repository.

* The `common/financial_math/` directory does not yet exist at the inspected commit.

* The ten specialist common directories contain design documents rather than independent Rust implementations.

* Existing shared monetary, numerical, foreign-exchange and date calculations must be reconciled with Financial Mathematics.

* The new crate must consolidate reusable financial mathematics already implemented elsewhere in Vimbai, rather than introduce competing algorithms.

[Inspect the actual common directory at the pinned commit](https://github.com/Benwellonedge28/Vimbai/tree/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/common).

### 1.2 Existing financial mathematics implementations

Vimbai already contains several financial calculation implementations that must be consolidated and strengthened.

### Existing Capital Valuation crate

```text
rust/crates/calculations/capital_valuation/
├── Cargo.toml
└── src/
    ├── acquisition_financing.rs
    ├── allocation.rs
    ├── appraisal.rs
    ├── capital_budgeting.rs
    ├── capital_returns.rs
    ├── corporate_events.rs
    ├── dcf.rs
    ├── growth.rs
    ├── irr.rs
    ├── lib.rs
    ├── merger.rs
    ├── payback.rs
    ├── queued.rs
    ├── risk_return.rs
    ├── time_value.rs
    └── valuation.rs
```

### Existing Finance domain

```text
rust/crates/domains/finance/
├── Cargo.toml
└── src/
    ├── continue_shutdown.rs
    ├── discounting.rs
    ├── insurance_claims.rs
    ├── internal_rate_return.rs
    ├── investment_monitoring.rs
    ├── lib.rs
    ├── net_present_value.rs
    ├── payback_period.rs
    ├── personal_dates.rs
    ├── personal_finance.rs
    ├── personal_money.rs
    └── trade_finance.rs
```

### Existing shared mathematical foundations

```text
rust/crates/common/src/
├── money.rs
├── numbers.rs
├── normal.rs
├── fx.rs
└── dates.rs
```

The existing Finance domain already attempts to centralise discounting across four capital-budgeting services. This is a useful architectural precedent that should be expanded across the entire Vimbai workspace.

### 1.3 Verified implementation weaknesses

The following findings come from the actual source portions inspected at the pinned commit.

| Existing implementation             | Verified behaviour                                                   | Required improvement                                   |
| ----------------------------------- | -------------------------------------------------------------------- | ------------------------------------------------------ |
| common/src/numbers.rs               | Currency rounding fixed at two decimal places                        | Currency-aware, explicit rounding policies             |
| common/src/numbers.rs               | Non-finite floating-point values are returned unchanged              | Reject invalid authoritative calculation inputs        |
| capital_valuation/src/time_value.rs | Unknown compounding convention defaults to annual                    | Typed compounding conventions                          |
| capital_valuation/src/time_value.rs | Monetary calculations use f64                                        | Reuse authoritative Money representation               |
| capital_valuation/src/time_value.rs | Monetary outputs rounded to two decimal places                       | Separate internal precision from publication precision |
| capital_valuation/src/time_value.rs | Period multiplication and integer conversions                        | Checked arithmetic and representation validation       |
| capital_valuation/src/irr.rs        | Negative IRR percentage conversion is inconsistent                   | Correct signed percentage conversion                   |
| capital_valuation/src/irr.rs        | Fixed fallback iteration count                                       | Explicit execution policy                              |
| capital_valuation/src/irr.rs        | Failed root search can produce NaN                                   | Typed non-convergence outcome                          |
| finance/src/discounting.rs          | Missing discount rate defaults to zero                               | Distinguish missing from explicitly zero               |
| finance/src/discounting.rs          | Zero growth denominator returns zero                                 | Reject invalid discounting domain                      |
| finance/src/discounting.rs          | Negative periods are silently clamped to zero                        | Explicit temporal semantics                            |
| finance/src/discounting.rs          | Negative residual values excluded                                    | Support signed terminal cash flows                     |
| finance/src/internal_rate_return.rs | Root search uses fixed rate resets and floating-point approximations | Validated search domains and numerical policies        |
| finance/src/internal_rate_return.rs | Negative percentage conversion preserves inherited inconsistency     | Correct rate conversion                                |
| finance/src/net_present_value.rs    | Zero discount rate rejected in certain comparisons                   | Accept mathematically valid zero rates                 |
| finance/src/net_present_value.rs    | Zero investment produces zero profitability index                    | Represent undefined ratios explicitly                  |
| common/src/normal.rs                | Combines normal-distribution mathematics and Black-Scholes pricing   | Separate Statistics from Valuation ownership           |

The existing Finance implementation has already corrected some inherited IRR convergence problems and uses the shared Money type for discounting. Those improvements must be preserved.

The new foundation must not simply migrate every existing behaviour unchanged.

### 1.4 Repository evidence

* [Existing time-value mathematics](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/calculations/capital_valuation/src/time_value.rs)

* [Existing IRR implementation](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/calculations/capital_valuation/src/irr.rs)

* [Existing shared discounting engine](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/domains/finance/src/discounting.rs)

* [Finance IRR implementation](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/domains/finance/src/internal_rate_return.rs)

* [Existing Money implementation](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/common/src/money.rs)

* [Existing numerical helpers](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/common/src/numbers.rs)

* [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/rust/crates/kernel/ledger-core/src/lib.rs)

* [Repository engineering constitution](https://github.com/Benwellonedge28/Vimbai/blob/7b5bbffc4e7bee61ebca07a0147e31514d971de9/AGENTS.md)

### 2\. Institutional purpose

Financial Mathematics shall provide a universal mathematical foundation capable of calculating financial quantities regardless of currency, jurisdiction, industry, organisation, financial instrument, accounting framework or deployment environment.

The same mathematical engine shall support:

* Personal savings and borrowing.

* Household financial planning.

* Community contributions.

* Business financing.

* Commercial banking.

* Government debt.

* International financial obligations.

* Capital investment.

* Islamic finance.

* Pension and insurance calculations through Actuarial.

* Financial instrument cash flows.

* Historical and prospective financial analysis.

* Hyperinflationary economic environments.

* Multi-currency financial calculations.

* Existing and future economic arrangements.

Adding a new currency, Book, jurisdiction or financial instrument shall not require rewriting fundamental financial mathematics.

### 3\. Fundamental engineering objectives

| Objective                | Mandatory requirement                                        |
| ------------------------ | ------------------------------------------------------------ |
| Mathematical correctness | Verified formulas and algorithms                             |
| Monetary correctness     | Authoritative Money integration                              |
| Determinism              | Reproducible calculations under declared execution contracts |
| Precision                | Explicit exactness and approximation semantics               |
| Universality             | Independent of industry and jurisdiction                     |
| Extensibility            | New financial algorithms without architectural redesign      |
| Offline-first            | No mandatory internet dependency                             |
| Sovereignty              | No mandatory external calculation provider                   |
| Scalability              | Resource-aware processing                                    |
| Transparency             | Explainable calculation results                              |
| Historical integrity     | Versioned calculation methodologies                          |
| Security                 | Validated inputs and bounded execution                       |
| Modularity               | One authoritative implementation per mathematical operation  |
| Interoperability         | Canonical financial calculation contracts                    |
| Resilience               | Typed failures and recoverable execution                     |
| Portability              | Supported mobile, desktop and server environments            |
| Safety                   | Safe Rust                                                    |
| Longevity                | Preserve historical calculation semantics                    |

### 4\. Authoritative responsibility boundaries

### 4.1 Component ownership

| Responsibility                               | Authoritative component               |
| -------------------------------------------- | ------------------------------------- |
| Exact monetary representation                | Existing vimbai_common::Money         |
| Currency identity and minor units            | Currency                              |
| Financial rate semantics                     | Financial Mathematics                 |
| Interest calculations                        | Financial Mathematics                 |
| Discounting arithmetic                       | Financial Mathematics                 |
| Annuity mathematics                          | Financial Mathematics                 |
| Amortisation mathematics                     | Financial Mathematics                 |
| Financial root-solving contracts             | Financial Mathematics                 |
| Generic numerical solvers                    | Approved shared numerical foundation  |
| Probability distributions                    | Statistics                            |
| Statistical estimation                       | Statistics                            |
| Mortality and survival mathematics           | Actuarial                             |
| Date and day-count calculations              | Calendar                              |
| Financial instrument contractual definitions | Financial Instruments                 |
| Observed interest and exchange rates         | Market Data                           |
| Economic valuation methodologies             | Valuation                             |
| Financial contract administration            | Contracts                             |
| Loan administration                          | Owning lending or liability component |
| Portfolio management                         | Investment                            |
| Treasury operations                          | Treasury                              |
| Risk modelling                               | Risk                                  |
| Accounting recognition                       | Accounting                            |
| Accounting depreciation policy               | Accounting and Assets                 |
| Tax rules and obligations                    | Taxation                              |
| Authoritative financial recording            | Ledger Core and Ledger infrastructure |
| Security enforcement                         | Security                              |
| Persistence                                  | Storage                               |
| Background execution                         | Runtime                               |

### 4.2 Architectural dependency model

Money and decimal primitives

Currency

Calendar

Units

Approved numerical primitives

Statistics — where required

### vimbai_financial_math

Rates

Interest

Compounding

Discounting

Cash flows

Annuities

Amortisation

Financial returns

Financial solvers

Debt mathematics

Currency arithmetic

Precision policies

Valuation

Accounting

Actuarial

Investment

Treasury

Risk

Finance

Assets and Liabilities

Application orchestration

Authorised financial decisions and recording through existing Ledger infrastructure

Financial Mathematics must not depend directly on Accounting, Valuation, Treasury, Investment or Ledger Core.

The final dependency graph must remain acyclic.

Where the existing `vimbai_common` crate requires compatibility wrappers that would create a circular dependency, the foundational monetary primitives must first be separated or otherwise reconciled through an approved architectural decision.

### 5\. Comprehensive proposed directory structure

The following structure is proposed for implementation. None of these files currently exists under `common/financial_math/` at the inspected commit.

```text
rust/crates/common/financial_math/
│
├── Cargo.toml
├── README.md
├── FINANCIAL-MATH-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── calculation.rs
│   │   ├── calculation_request.rs
│   │   ├── calculation_result.rs
│   │   ├── calculation_context.rs
│   │   ├── calculation_status.rs
│   │   ├── calculation_method.rs
│   │   ├── calculation_version.rs
│   │   ├── calculation_constraints.rs
│   │   ├── calculation_capabilities.rs
│   │   ├── calculation_policy.rs
│   │   └── calculation_limitations.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── calculation_id.rs
│   │   ├── method_id.rs
│   │   ├── method_version.rs
│   │   ├── policy_id.rs
│   │   ├── input_snapshot_id.rs
│   │   └── evidence_reference.rs
│   │
│   ├── primitives/
│   │   ├── mod.rs
│   │   ├── rate.rs
│   │   ├── ratio.rs
│   │   ├── percentage.rs
│   │   ├── basis_points.rs
│   │   ├── factor.rs
│   │   ├── weight.rs
│   │   ├── spread.rs
│   │   ├── monetary_amount.rs
│   │   ├── currency_amount.rs
│   │   ├── financial_period.rs
│   │   ├── period_fraction.rs
│   │   ├── signed_amount.rs
│   │   ├── bounded_value.rs
│   │   └── optional_value.rs
│   │
│   ├── precision/
│   │   ├── mod.rs
│   │   ├── precision_policy.rs
│   │   ├── decimal_context.rs
│   │   ├── significant_digits.rs
│   │   ├── working_precision.rs
│   │   ├── output_precision.rs
│   │   ├── rounding_policy.rs
│   │   ├── rounding_boundary.rs
│   │   ├── currency_rounding.rs
│   │   ├── cash_rounding.rs
│   │   ├── rounding_residual.rs
│   │   ├── approximation.rs
│   │   ├── error_bound.rs
│   │   ├── exactness_status.rs
│   │   └── precision_validation.rs
│   │
│   ├── rates/
│   │   ├── mod.rs
│   │   ├── rate_definition.rs
│   │   ├── rate_basis.rs
│   │   ├── rate_period.rs
│   │   ├── rate_conversion.rs
│   │   ├── nominal_rate.rs
│   │   ├── effective_rate.rs
│   │   ├── periodic_rate.rs
│   │   ├── annualised_rate.rs
│   │   ├── continuously_compounded_rate.rs
│   │   ├── fixed_rate.rs
│   │   ├── floating_rate.rs
│   │   ├── variable_rate.rs
│   │   ├── stepped_rate.rs
│   │   ├── tiered_rate.rs
│   │   ├── negative_rate.rs
│   │   ├── zero_rate.rs
│   │   ├── rate_spread.rs
│   │   ├── rate_cap.rs
│   │   ├── rate_floor.rs
│   │   ├── rate_reset.rs
│   │   ├── real_rate.rs
│   │   ├── equivalent_rate.rs
│   │   └── rate_validation.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── financial_time.rs
│   │   ├── calculation_date.rs
│   │   ├── reference_date.rs
│   │   ├── period_reference.rs
│   │   ├── year_fraction_reference.rs
│   │   ├── day_count_reference.rs
│   │   ├── schedule_reference.rs
│   │   ├── payment_timing.rs
│   │   ├── accrual_interval.rs
│   │   ├── irregular_period.rs
│   │   └── temporal_validation.rs
│   │
│   ├── interest/
│   │   ├── mod.rs
│   │   ├── interest_context.rs
│   │   ├── interest_result.rs
│   │   ├── simple_interest.rs
│   │   ├── compound_interest.rs
│   │   ├── continuous_interest.rs
│   │   ├── accrued_interest.rs
│   │   ├── unpaid_interest.rs
│   │   ├── capitalised_interest.rs
│   │   ├── declining_balance_interest.rs
│   │   ├── daily_balance_interest.rs
│   │   ├── average_balance_interest.rs
│   │   ├── variable_rate_interest.rs
│   │   ├── tiered_interest.rs
│   │   ├── stepped_interest.rs
│   │   ├── interest_on_arrears.rs
│   │   ├── interest_adjustment.rs
│   │   └── interest_validation.rs
│   │
│   ├── compounding/
│   │   ├── mod.rs
│   │   ├── compounding_convention.rs
│   │   ├── compounding_frequency.rs
│   │   ├── compounding_factor.rs
│   │   ├── discrete_compounding.rs
│   │   ├── continuous_compounding.rs
│   │   ├── irregular_compounding.rs
│   │   ├── variable_compounding.rs
│   │   ├── compounding_schedule.rs
│   │   ├── equivalent_compounding.rs
│   │   └── compounding_validation.rs
│   │
│   ├── time_value/
│   │   ├── mod.rs
│   │   ├── present_value.rs
│   │   ├── future_value.rs
│   │   ├── accumulated_value.rs
│   │   ├── principal_solver.rs
│   │   ├── period_solver.rs
│   │   ├── rate_solver.rs
│   │   ├── time_value_equivalence.rs
│   │   └── time_value_result.rs
│   │
│   ├── discounting/
│   │   ├── mod.rs
│   │   ├── discount_context.rs
│   │   ├── discount_factor.rs
│   │   ├── simple_discount.rs
│   │   ├── compound_discount.rs
│   │   ├── continuous_discount.rs
│   │   ├── periodic_discount.rs
│   │   ├── dated_discount.rs
│   │   ├── variable_rate_discount.rs
│   │   ├── curve_based_discount.rs
│   │   ├── discount_factor_conversion.rs
│   │   ├── discount_schedule.rs
│   │   └── discount_validation.rs
│   │
│   ├── cash_flows/
│   │   ├── mod.rs
│   │   ├── cash_flow.rs
│   │   ├── cash_flow_series.rs
│   │   ├── cash_flow_direction.rs
│   │   ├── cash_flow_timing.rs
│   │   ├── periodic_cash_flow.rs
│   │   ├── dated_cash_flow.rs
│   │   ├── irregular_cash_flow.rs
│   │   ├── terminal_cash_flow.rs
│   │   ├── residual_cash_flow.rs
│   │   ├── conditional_cash_flow.rs
│   │   ├── cash_flow_aggregation.rs
│   │   ├── cash_flow_normalisation.rs
│   │   ├── cash_flow_equivalence.rs
│   │   ├── cash_flow_validation.rs
│   │   └── cash_flow_iterator.rs
│   │
│   ├── annuities/
│   │   ├── mod.rs
│   │   ├── annuity_context.rs
│   │   ├── annuity_result.rs
│   │   ├── ordinary_annuity.rs
│   │   ├── annuity_due.rs
│   │   ├── deferred_annuity.rs
│   │   ├── growing_annuity.rs
│   │   ├── declining_annuity.rs
│   │   ├── irregular_annuity.rs
│   │   ├── annuity_present_value.rs
│   │   ├── annuity_future_value.rs
│   │   ├── annuity_payment.rs
│   │   ├── annuity_rate_solver.rs
│   │   ├── annuity_period_solver.rs
│   │   └── annuity_validation.rs
│   │
│   ├── perpetuities/
│   │   ├── mod.rs
│   │   ├── level_perpetuity.rs
│   │   ├── growing_perpetuity.rs
│   │   ├── deferred_perpetuity.rs
│   │   ├── perpetuity_due.rs
│   │   ├── perpetuity_convergence.rs
│   │   └── perpetuity_validation.rs
│   │
│   ├── amortisation/
│   │   ├── mod.rs
│   │   ├── amortisation_context.rs
│   │   ├── amortisation_method.rs
│   │   ├── amortisation_schedule.rs
│   │   ├── amortisation_row.rs
│   │   ├── amortisation_result.rs
│   │   ├── outstanding_principal.rs
│   │   ├── principal_component.rs
│   │   ├── interest_component.rs
│   │   ├── payment_component.rs
│   │   ├── residual_balance.rs
│   │   ├── rounding_reconciliation.rs
│   │   │
│   │   ├── methods/
│   │   │   ├── mod.rs
│   │   │   ├── equal_payment.rs
│   │   │   ├── equal_principal.rs
│   │   │   ├── interest_only.rs
│   │   │   ├── bullet_payment.rs
│   │   │   ├── balloon_payment.rs
│   │   │   ├── negative_amortisation.rs
│   │   │   ├── graduated_payment.rs
│   │   │   ├── variable_payment.rs
│   │   │   └── custom_payment.rs
│   │   │
│   │   ├── adjustments/
│   │   │   ├── mod.rs
│   │   │   ├── additional_payment.rs
│   │   │   ├── partial_prepayment.rs
│   │   │   ├── early_settlement.rs
│   │   │   ├── payment_holiday.rs
│   │   │   ├── rate_change.rs
│   │   │   ├── payment_change.rs
│   │   │   ├── term_change.rs
│   │   │   └── schedule_recalculation.rs
│   │   │
│   │   └── validation/
│   │       ├── mod.rs
│   │       ├── balance_reconciliation.rs
│   │       ├── payment_reconciliation.rs
│   │       ├── interest_reconciliation.rs
│   │       └── schedule_validation.rs
│   │
│   ├── effective_interest/
│   │   ├── mod.rs
│   │   ├── effective_interest_rate.rs
│   │   ├── effective_interest_solver.rs
│   │   ├── effective_interest_schedule.rs
│   │   ├── initial_amount.rs
│   │   ├── transaction_cost_input.rs
│   │   ├── fee_cash_flow.rs
│   │   ├── premium_amortisation.rs
│   │   ├── discount_amortisation.rs
│   │   ├── revised_cash_flows.rs
│   │   ├── carrying_amount_rollforward.rs
│   │   └── effective_interest_validation.rs
│   │
│   ├── capital_budgeting_math/
│   │   ├── mod.rs
│   │   ├── net_present_value.rs
│   │   ├── dated_net_present_value.rs
│   │   ├── internal_rate_of_return.rs
│   │   ├── dated_internal_rate_of_return.rs
│   │   ├── modified_internal_rate_of_return.rs
│   │   ├── profitability_index.rs
│   │   ├── payback_period.rs
│   │   ├── discounted_payback_period.rs
│   │   ├── equivalent_annual_value.rs
│   │   ├── equivalent_annual_cost.rs
│   │   ├── incremental_cash_flow.rs
│   │   ├── incremental_return.rs
│   │   ├── crossover_rate.rs
│   │   └── capital_budgeting_validation.rs
│   │
│   ├── debt_math/
│   │   ├── mod.rs
│   │   ├── principal_math.rs
│   │   ├── coupon_amount.rs
│   │   ├── coupon_accrual.rs
│   │   ├── accrued_coupon.rs
│   │   ├── clean_dirty_conversion.rs
│   │   ├── redemption_amount.rs
│   │   ├── redemption_premium.rs
│   │   ├── issue_discount.rs
│   │   ├── sinking_fund.rs
│   │   ├── current_yield.rs
│   │   ├── yield_to_maturity_solver.rs
│   │   ├── yield_to_call_solver.rs
│   │   ├── yield_to_put_solver.rs
│   │   ├── discount_yield.rs
│   │   ├── money_market_yield.rs
│   │   ├── bond_equivalent_yield.rs
│   │   ├── zero_coupon_yield.rs
│   │   └── debt_math_validation.rs
│   │
│   ├── returns/
│   │   ├── mod.rs
│   │   ├── simple_return.rs
│   │   ├── total_return.rs
│   │   ├── holding_period_return.rs
│   │   ├── cumulative_return.rs
│   │   ├── compounded_return.rs
│   │   ├── annualised_return.rs
│   │   ├── logarithmic_return.rs
│   │   ├── money_weighted_return.rs
│   │   ├── time_weighted_return.rs
│   │   ├── modified_dietz_return.rs
│   │   ├── real_return.rs
│   │   ├── nominal_return.rs
│   │   ├── gross_net_return.rs
│   │   ├── return_chain.rs
│   │   └── return_validation.rs
│   │
│   ├── growth/
│   │   ├── mod.rs
│   │   ├── absolute_growth.rs
│   │   ├── percentage_growth.rs
│   │   ├── compound_growth.rs
│   │   ├── compound_annual_growth_rate.rs
│   │   ├── geometric_growth.rs
│   │   ├── declining_growth.rs
│   │   ├── doubling_time.rs
│   │   ├── growth_factor.rs
│   │   └── growth_validation.rs
│   │
│   ├── inflation/
│   │   ├── mod.rs
│   │   ├── inflation_factor.rs
│   │   ├── purchasing_power.rs
│   │   ├── nominal_real_conversion.rs
│   │   ├── fisher_equation.rs
│   │   ├── index_ratio.rs
│   │   ├── index_rebasing.rs
│   │   ├── indexed_principal.rs
│   │   ├── indexed_payment.rs
│   │   ├── cumulative_inflation.rs
│   │   ├── deflation_adjustment.rs
│   │   └── inflation_validation.rs
│   │
│   ├── currency_math/
│   │   ├── mod.rs
│   │   ├── currency_conversion.rs
│   │   ├── exchange_rate_direction.rs
│   │   ├── reciprocal_rate.rs
│   │   ├── cross_rate.rs
│   │   ├── triangulation.rs
│   │   ├── currency_spread.rs
│   │   ├── bid_ask_arithmetic.rs
│   │   ├── forward_points.rs
│   │   ├── forward_rate_arithmetic.rs
│   │   ├── interest_rate_parity.rs
│   │   ├── conversion_difference.rs
│   │   └── currency_math_validation.rs
│   │
│   ├── allocation/
│   │   ├── mod.rs
│   │   ├── proportional_allocation.rs
│   │   ├── weighted_allocation.rs
│   │   ├── equal_allocation.rs
│   │   ├── remainder_allocation.rs
│   │   ├── largest_remainder.rs
│   │   ├── constrained_allocation.rs
│   │   ├── allocation_reconciliation.rs
│   │   └── allocation_validation.rs
│   │
│   ├── ratios/
│   │   ├── mod.rs
│   │   ├── financial_ratio.rs
│   │   ├── percentage_change.rs
│   │   ├── percentage_difference.rs
│   │   ├── weighted_ratio.rs
│   │   ├── margin_arithmetic.rs
│   │   ├── markup_arithmetic.rs
│   │   ├── discount_arithmetic.rs
│   │   ├── coverage_arithmetic.rs
│   │   ├── leverage_arithmetic.rs
│   │   ├── break_even_arithmetic.rs
│   │   ├── undefined_ratio.rs
│   │   └── ratio_validation.rs
│   │
│   ├── capital_cost_math/
│   │   ├── mod.rs
│   │   ├── weighted_capital_cost.rs
│   │   ├── debt_cost_arithmetic.rs
│   │   ├── equity_cost_arithmetic.rs
│   │   ├── tax_adjustment_arithmetic.rs
│   │   ├── capital_weight.rs
│   │   └── capital_cost_validation.rs
│   │
│   ├── fees/
│   │   ├── mod.rs
│   │   ├── fixed_fee.rs
│   │   ├── proportional_fee.rs
│   │   ├── tiered_fee.rs
│   │   ├── minimum_fee.rs
│   │   ├── maximum_fee.rs
│   │   ├── recurring_fee.rs
│   │   ├── inclusive_fee.rs
│   │   ├── exclusive_fee.rs
│   │   ├── fee_allocation.rs
│   │   └── fee_validation.rs
│   │
│   ├── financial_curves/
│   │   ├── mod.rs
│   │   ├── curve_point.rs
│   │   ├── curve_reference.rs
│   │   ├── zero_rate_conversion.rs
│   │   ├── spot_forward_conversion.rs
│   │   ├── discount_factor_conversion.rs
│   │   ├── implied_forward_rate.rs
│   │   ├── curve_discounting.rs
│   │   ├── curve_interpolation_reference.rs
│   │   └── curve_math_validation.rs
│   │
│   ├── probability_weighted_math/
│   │   ├── mod.rs
│   │   ├── weighted_cash_flow.rs
│   │   ├── expected_monetary_amount.rs
│   │   ├── expected_present_value.rs
│   │   ├── probability_reference.rs
│   │   └── weighted_result_validation.rs
│   │
│   ├── depreciation_math/
│   │   ├── mod.rs
│   │   ├── straight_line_arithmetic.rs
│   │   ├── declining_balance_arithmetic.rs
│   │   ├── units_of_production_arithmetic.rs
│   │   ├── sum_of_years_digits_arithmetic.rs
│   │   ├── residual_floor.rs
│   │   └── depreciation_math_validation.rs
│   │
│   ├── contractual_math/
│   │   ├── mod.rs
│   │   ├── scheduled_payment.rs
│   │   ├── payment_adjustment.rs
│   │   ├── indexed_payment.rs
│   │   ├── deferred_payment.rs
│   │   ├── profit_rate_arithmetic.rs
│   │   ├── profit_sharing_arithmetic.rs
│   │   ├── lease_payment_arithmetic.rs
│   │   ├── rental_payment_arithmetic.rs
│   │   ├── settlement_arithmetic.rs
│   │   └── contractual_math_validation.rs
│   │
│   ├── solvers/
│   │   ├── mod.rs
│   │   ├── financial_equation.rs
│   │   ├── solver_request.rs
│   │   ├── solver_result.rs
│   │   ├── solver_policy.rs
│   │   ├── search_domain.rs
│   │   ├── root_bracket.rs
│   │   ├── initial_estimate.rs
│   │   ├── numerical_backend.rs
│   │   ├── convergence_policy.rs
│   │   ├── residual_validation.rs
│   │   ├── multiple_roots.rs
│   │   ├── no_root.rs
│   │   ├── root_isolation.rs
│   │   ├── root_selection.rs
│   │   ├── solver_diagnostics.rs
│   │   └── solver_validation.rs
│   │
│   ├── numerical/
│   │   ├── mod.rs
│   │   ├── checked_arithmetic.rs
│   │   ├── decimal_operations.rs
│   │   ├── rational_operations.rs
│   │   ├── power_reference.rs
│   │   ├── exponential_reference.rs
│   │   ├── logarithm_reference.rs
│   │   ├── summation_reference.rs
│   │   ├── interpolation_reference.rs
│   │   ├── numerical_tolerance.rs
│   │   ├── numerical_domain.rs
│   │   ├── numerical_stability.rs
│   │   └── approximation_evidence.rs
│   │
│   ├── execution/
│   │   ├── mod.rs
│   │   ├── calculation_engine.rs
│   │   ├── calculation_plan.rs
│   │   ├── execution_context.rs
│   │   ├── execution_budget.rs
│   │   ├── execution_status.rs
│   │   ├── cancellation_contract.rs
│   │   ├── batch_calculation.rs
│   │   ├── incremental_calculation.rs
│   │   ├── streaming_calculation.rs
│   │   └── execution_receipt.rs
│   │
│   ├── results/
│   │   ├── mod.rs
│   │   ├── calculation_value.rs
│   │   ├── monetary_result.rs
│   │   ├── rate_result.rs
│   │   ├── ratio_result.rs
│   │   ├── schedule_result.rs
│   │   ├── root_result.rs
│   │   ├── calculation_breakdown.rs
│   │   ├── calculation_warning.rs
│   │   ├── calculation_explanation.rs
│   │   └── result_validation.rs
│   │
│   ├── methods/
│   │   ├── mod.rs
│   │   ├── method_definition.rs
│   │   ├── method_registry.rs
│   │   ├── method_reference.rs
│   │   ├── method_lookup.rs
│   │   ├── method_versioning.rs
│   │   ├── method_capabilities.rs
│   │   ├── method_compatibility.rs
│   │   ├── method_deprecation.rs
│   │   └── approved_extension.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_calculation.rs
│   │   ├── historical_method.rs
│   │   ├── historical_precision_policy.rs
│   │   ├── historical_input_snapshot.rs
│   │   ├── calculation_reproduction.rs
│   │   └── calculation_revision.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── calculation_provenance.rs
│   │   ├── input_provenance.rs
│   │   ├── method_provenance.rs
│   │   ├── calculation_lineage.rs
│   │   ├── precision_evidence.rs
│   │   ├── convergence_evidence.rs
│   │   ├── rounding_evidence.rs
│   │   └── reproducibility_manifest.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── amount.rs
│   │   ├── rate.rs
│   │   ├── ratio.rs
│   │   ├── currency.rs
│   │   ├── period.rs
│   │   ├── cash_flow.rs
│   │   ├── schedule.rs
│   │   ├── denominator.rs
│   │   ├── mathematical_domain.rs
│   │   ├── precision.rs
│   │   ├── solver.rs
│   │   ├── resource_budget.rs
│   │   └── validation_report.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── decimal_serialisation.rs
│   │   ├── rate_serialisation.rs
│   │   ├── schedule_serialisation.rs
│   │   ├── calculation_exchange.rs
│   │   └── standards_reference.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_time_value.rs
│   │   ├── legacy_discounting.rs
│   │   ├── legacy_irr.rs
│   │   ├── legacy_npv.rs
│   │   ├── legacy_payback.rs
│   │   ├── legacy_rounding.rs
│   │   ├── legacy_fx.rs
│   │   ├── legacy_rate_conversion.rs
│   │   ├── legacy_result_mapping.rs
│   │   └── migration_report.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── invalid_input.rs
│       ├── missing_input.rs
│       ├── precision_loss.rs
│       ├── numerical_instability.rs
│       ├── invalid_domain.rs
│       ├── convergence_failure.rs
│       ├── ambiguous_root.rs
│       ├── rounding_difference.rs
│       ├── resource_exhaustion.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── schemas/
│   │   ├── requests/
│   │   ├── results/
│   │   ├── rates/
│   │   ├── cash_flows/
│   │   ├── schedules/
│   │   └── policies/
│   ├── method_definitions/
│   │   ├── interest/
│   │   ├── compounding/
│   │   ├── discounting/
│   │   ├── annuities/
│   │   ├── amortisation/
│   │   ├── returns/
│   │   └── financial_solvers/
│   ├── reference_calculations/
│   ├── numerical_policies/
│   ├── standards_references/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── monetary_precision/
│   ├── mathematical_foundations/
│   ├── rates/
│   ├── interest/
│   ├── compounding/
│   ├── discounting/
│   ├── cash_flows/
│   ├── annuities/
│   ├── perpetuities/
│   ├── amortisation/
│   ├── effective_interest/
│   ├── capital_budgeting/
│   ├── debt_mathematics/
│   ├── financial_returns/
│   ├── inflation/
│   ├── currency_mathematics/
│   ├── allocation/
│   ├── financial_curves/
│   ├── numerical_solvers/
│   ├── error_analysis/
│   ├── historical_reproduction/
│   ├── security/
│   ├── performance/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── foundation/
│   ├── primitives/
│   ├── precision/
│   ├── rates/
│   ├── temporal/
│   ├── interest/
│   ├── compounding/
│   ├── time_value/
│   ├── discounting/
│   ├── cash_flows/
│   ├── annuities/
│   ├── perpetuities/
│   ├── amortisation/
│   ├── effective_interest/
│   ├── capital_budgeting/
│   ├── debt_math/
│   ├── returns/
│   ├── growth/
│   ├── inflation/
│   ├── currency_math/
│   ├── allocation/
│   ├── ratios/
│   ├── capital_cost_math/
│   ├── fees/
│   ├── financial_curves/
│   ├── probability_weighted_math/
│   ├── depreciation_math/
│   ├── contractual_math/
│   ├── solvers/
│   ├── numerical/
│   ├── execution/
│   ├── historical/
│   ├── provenance/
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
    ├── decimal_arithmetic.rs
    ├── rate_conversion.rs
    ├── compound_interest.rs
    ├── discounting.rs
    ├── annuity_calculation.rs
    ├── amortisation_schedule.rs
    ├── net_present_value.rs
    ├── internal_rate_of_return.rs
    ├── irregular_cash_flows.rs
    ├── currency_conversion.rs
    ├── proportional_allocation.rs
    ├── large_amounts.rs
    ├── batch_calculation.rs
    └── concurrent_calculation.rs
```

### 5.1 Structural requirements

This structure represents proposed logical ownership, not a requirement to duplicate types or formulas in separate files.

For example:

| Module                                      | Responsibility                       |
| ------------------------------------------- | ------------------------------------ |
| primitives/rate.rs                          | Validated rate representation        |
| rates/rate_conversion.rs                    | Conversion between rate conventions  |
| interest/compound_interest.rs               | Compound-interest calculation        |
| compounding/compounding_factor.rs           | Reusable accumulation factor         |
| time_value/future_value.rs                  | Application of accumulation factors  |
| discounting/discount_factor.rs              | Reusable discount factor             |
| capital_budgeting_math/net_present_value.rs | Aggregation of discounted cash flows |

All these modules shall compose shared mathematical primitives.

The crate shall not contain several implementations of compound interest simply because different financial products use it.

### 6\. Canonical financial primitives

Financial quantities must carry explicit mathematical meaning.

| Primitive                  | Meaning                                             |
| -------------------------- | --------------------------------------------------- |
| Rate                       | Validated financial rate                            |
| Percentage                 | Percentage representation                           |
| BasisPoints                | Rate expressed in basis points                      |
| Ratio                      | Relationship between compatible quantities          |
| Factor                     | Multiplicative mathematical factor                  |
| Weight                     | Allocation or aggregation weight                    |
| Spread                     | Difference between compatible rates                 |
| FinancialPeriod            | Financial calculation interval                      |
| PeriodFraction             | Fraction of an applicable financial period          |
| CurrencyAmount             | Existing Money associated with a currency reference |
| CashFlow                   | Signed monetary movement at an explicit time        |
| PrecisionPolicy            | Working and output precision requirements           |
| CalculationMethodReference | Immutable mathematical method reference             |

The system must distinguish:

5\\%=0.05=500\\text{ basis points}

It must never interpret the number `5` as five percent without an explicit rate representation.

### 7\. Canonical calculation contracts

The following Rust interfaces illustrate proposed contracts, not existing repository APIs.

```rust
#![forbid(unsafe_code)]

pub struct CalculationContext {
    method: CalculationMethodReference,
    precision: PrecisionPolicy,
    temporal: TemporalContext,
    budget: ExecutionBudget,
}

pub struct CalculationResult<T> {
    value: T,
    exactness: ExactnessStatus,
    evidence: CalculationEvidence,
    diagnostics: Vec<CalculationDiagnostic>,
}

pub trait FinancialCalculation {
    type Input;
    type Output;

    fn validate(
        &self,
        input: &Self::Input,
        context: &CalculationContext,
    ) -> Result<(), FinancialMathError>;

    fn calculate(
        &self,
        input: &Self::Input,
        context: &CalculationContext,
    ) -> Result<
        CalculationResult<Self::Output>,
        FinancialMathError,
    >;
}
```

Production contracts shall use validated constructors and immutable inputs.

Calculations must not silently access the current clock, fetch changing market data or depend on mutable global financial configuration.

### 8\. Monetary precision architecture

The actual repository contains:

```rust
pub struct Money(BigDecimal);
```

Financial Mathematics shall reuse this existing authoritative monetary representation.

It shall not introduce an independent `FinancialMoney`, `DecimalMoney` or alternative monetary engine.

### 8.1 Precision layers

| Layer                        | Requirement                                     |
| ---------------------------- | ----------------------------------------------- |
| Input precision              | Preserve all valid supplied digits              |
| Internal monetary arithmetic | Use authoritative decimal representation        |
| Rational arithmetic          | Preserve exact fractions where practical        |
| Working precision            | Explicit numerical calculation context          |
| Approximation precision      | Declared tolerance and error bounds             |
| Monetary wire precision      | Follow Vimbai's existing approved wire contract |
| Currency display precision   | Currency-specific                               |
| Cash settlement precision    | Applicable cash denomination                    |
| Reporting precision          | Consumer-selected presentation requirements     |

Vimbai's six-decimal monetary wire boundary must not become a universal six-decimal internal calculation limit.

A currency with two minor-unit decimal places may still require considerably greater precision for interest accrual, exchange rates, discount factors and intermediate calculations.

### 8.2 Exactness classification

| Classification          | Meaning                                              |
| ----------------------- | ---------------------------------------------------- |
| Exact                   | No mathematical approximation introduced             |
| Rounded                 | Exact or higher-precision value rounded under policy |
| Bounded approximation   | Approximation with established error bound           |
| Estimated approximation | Numerical estimate with documented limitations       |
| Indeterminate           | Reliable result could not be established             |

Arbitrary-precision decimal arithmetic does not make irrational numbers, logarithms, exponential functions or repeating decimal divisions mathematically exact.

The crate must communicate this distinction.

### 9\. Rounding architecture

Rounding must occur only at explicitly defined boundaries.

Supported rounding policies shall include half-even, half-up, half-down, toward zero, away from zero, floor, ceiling and increment-based rounding.

The applicable policy must be supplied by the authorised consumer or resolved from an approved convention.

For example, allocating $100 equally among three recipients:

| Recipient   | Allocated amount |
| ----------- | ---------------- |
| Recipient A | $33.34           |
| Recipient B | $33.33           |
| Recipient C | $33.33           |
| Total       | $100.00          |

The remaining cent shall be assigned according to an explicit deterministic allocation policy.

It must not disappear through independent rounding.

Financial Mathematics shall provide the arithmetic. Accounting, Payroll, Equity or other owning components shall decide who is entitled to receive the allocation.

### 10\. Universal financial rate architecture

The crate shall support all applicable rate conventions, including fixed, floating, variable, stepped, tiered, nominal, effective, periodic, annualised, real, negative, zero and continuously compounded rates.

### 10.1 Nominal and effective rates

EAR=\\left(1+\\frac{r}{m}\\right)^m-1

Where is the nominal annual rate and is the number of compounding periods per year.

### Nominal-to-effective rate conversion

Nominal annual rate

12%

Compounding convention

Annual

Semiannual

Quarterly

Monthly

Daily — illustrative 365-day basis

Continuous

Effective annual rate

### 12.682503%

Illustrative calculation. Production conventions and precision must be explicitly defined.

Unknown compounding conventions must be rejected, not silently interpreted as annual compounding.

### 11\. Interest mathematics

### 11.1 Simple interest

I=Prt

### 11.2 Compound interest

A=P\\left(1+\\frac{r}{m}\\right)^{mt}

### 11.3 Continuous compounding

A=Pe^{rt}

The crate shall support signed principal where meaningful, zero rates, negative rates within the applicable mathematical domain, irregular accrual periods, changing rates, tiered balances and capitalised interest.

### Simple versus compound interest

Principal (USD)

Annual interest rate

10%

Years

10

Simple interest balance

### $2,000.00

Compound interest balance

### $2,593.74

● Simple● Compound annually

These calculations must not independently create interest obligations.

The owning contract, lending or accounting component shall determine whether interest is legally and contractually applicable.

### 12\. Time value of money

The foundation shall support solving for principal, future value, present value, rate and duration.

| Calculation           | Formula under regular periodic compounding |
| --------------------- | ------------------------------------------ |
| Future value          |                                            |
| Present value         |                                            |
| Interest earned       |                                            |
| Implied periodic rate |                                            |
| Implied duration      |                                            |

Every formula must validate its mathematical domain.

For example, duration calculations involving logarithms require appropriate positive ratios and nonzero logarithmic denominators.

Zero interest is a legitimate financial condition and must be handled through the applicable limiting formula.

### 13\. Calendar and temporal integration

Financial Mathematics shall not independently calculate calendar dates or maintain a holiday registry.

Calendar shall supply the applicable temporal conventions.

| Convention               | Financial Mathematics contribution   |
| ------------------------ | ------------------------------------ |
| Actual/360               | Apply supplied year fraction         |
| Actual/365 Fixed         | Apply supplied year fraction         |
| Actual/Actual            | Apply convention-specific fraction   |
| 30/360                   | Apply supplied fraction              |
| Business/252             | Apply supplied business-day fraction |
| Irregular coupon periods | Apply supplied accrual interval      |
| Leap-year periods        | Consume Calendar results             |
| Payment-date adjustment  | Consume adjusted schedule            |

The same mathematical operation shall work across Gregorian, Islamic, Hebrew, Ethiopian, historical and custom calendar environments where the required financial intervals can be resolved.

Financial Mathematics must not assume that every month has 30 days or every year has 365 days.

### 14\. Cash-flow mathematics

The crate shall provide canonical mathematical cash-flow series.

```rust
pub struct DatedCashFlow {
    amount: CurrencyAmount,
    effective_at: FinancialDateReference,
}

pub struct CashFlowSeries {
    currency: CurrencyReference,
    flows: Vec<DatedCashFlow>,
}
```

The actual representation must support streaming and large series without requiring all data to reside in memory.

Supported cash flows shall include positive, negative, zero, regular, irregular, deferred, terminal, residual and explicitly probability-weighted amounts.

Negative terminal cash flows must be supported.

For example, a mining project may have a substantial decommissioning obligation at the end of its economic life. That amount must not disappear because the legacy discounting implementation only includes positive residual values.

Cash-flow mathematical records are not ledger entries.

### 15\. Discounting architecture

The discounting foundation shall support fixed-rate, variable-rate, simple, compound, continuous, dated and curve-based discounting.

For periodic discounting:

DF_t=\\frac{1}{(1+r)^t}PV_t=CF_t\\times DF_t

For continuously compounded discounting:

DF_t=e^{-rt}

For varying periodic rates:

DF_n=\\prod_{t=1}^{n}\\frac{1}{1+r_t}

The existing `domains/finance/src/discounting.rs` is an important migration source.

Its pure financial arithmetic shall be extracted from JSON payload parsing, `StoreError`, service-specific defaults and database-related dependencies.

The new foundation shall not depend on `vimbai_store`.

### 16\. Annuity mathematics

Annuities represent recurring financial payments.

| Annuity type | Supported behaviour                             |
| ------------ | ----------------------------------------------- |
| Ordinary     | Payments at period end                          |
| Annuity due  | Payments at period beginning                    |
| Deferred     | Payments begin after a specified interval       |
| Growing      | Payments increase under an explicit growth rule |
| Declining    | Payments decrease                               |
| Irregular    | Payment dates or amounts vary                   |
| Fixed-term   | Payments end after a defined duration           |

For an ordinary annuity:

PV=PMT\\frac{1-(1+r)^{-n}}{r}FV=PMT\\frac{(1+r)^n-1}{r}

For an annuity due, the corresponding regular annuity factor is multiplied by .

At zero interest:

PV=FV=PMT\\times n

This limiting case must be implemented explicitly.

Life-contingent annuities shall use Actuarial probabilities rather than introducing mortality calculations into Financial Mathematics.

### 17\. Perpetuity mathematics

The crate shall support level, growing and deferred perpetuities.

For a conventional level perpetuity:

PV=\\frac{C}{r}

For a conventional growing perpetuity:

PV=\\frac{C_1}{r-g}

The growing-perpetuity formula requires the applicable convergence conditions, including under the conventional model.

If those conditions are not satisfied, the crate shall return an invalid-domain or non-convergent result.

It must not fabricate a terminal value.

Valuation shall determine whether a perpetuity model is economically appropriate.

### 18\. Loan and amortisation mathematics

The crate shall provide reusable mathematical schedules for financing arrangements.

Supported repayment structures shall include equal instalments, equal principal, interest-only, bullet, balloon, graduated, variable, irregular and negative-amortisation arrangements.

### 18.1 Equal-payment formula

PMT=\\frac{Pr}{1-(1+r)^{-n}}

Where is principal, is the periodic interest rate and is the number of payments.

For zero interest:

PMT=\\frac{P}{n}

### Illustrative amortisation calculator

Loan principal (USD)

Nominal annual interest rate

12%

Repayment period

36 months

Monthly payment

### $332.14

Total interest

$1,957.15

Total repayments

$11,957.15

● Principal● Interest

| Month | Principal | Interest | Balance  |
| ----- | --------- | -------- | -------- |
| 1     | $232.14   | $100.00  | $9767.86 |
| 2     | $234.46   | $97.68   | $9533.39 |
| 3     | $236.81   | $95.33   | $9296.58 |
| 36    | $328.85   | $3.29    | $0.00    |

First three and final payments shown. Excludes fees and contractual rounding adjustments.

Production amortisation shall preserve principal, interest, fees, additional payments, residual balances and rounding adjustments independently.

### 19\. Amortisation schedule invariants

Every successful schedule must satisfy its declared financial relationships.

B_{\\text{close}}=
B_{\\text{open}}+
A+C-P

Where represents additional principal advances, represents capitalised amounts and represents principal repayments.

| Invariant            | Requirement                                   |
| -------------------- | --------------------------------------------- |
| Opening balance      | Matches previous closing balance              |
| Payment composition  | Reconciles to total payment                   |
| Principal repayment  | Reconciles to principal movement              |
| Capitalised interest | Explicitly identified                         |
| Additional advances  | Explicitly identified                         |
| Residual balance     | Preserved                                     |
| Rounding difference  | Explicitly reconciled                         |
| Schedule dates       | Consistent with supplied temporal conventions |
| Historical payments  | Never silently rewritten                      |

The crate shall not own actual loan balances or payment records.

A calculated repayment schedule is a mathematical projection, not evidence that payments have occurred.

### 20\. Effective-interest mathematics

The crate shall support calculating the rate that equates an initial monetary amount with a specified series of future cash flows.

P=\\sum_{t=1}^{n}\\frac{CF_t}{(1+r)^t}

Supported calculations shall include effective-interest rate solving, premium amortisation, discount amortisation, transaction-cost inputs, fee cash flows, revised cash-flow arithmetic and carrying-amount roll-forward mathematics.

Accounting shall determine which fees and transaction costs belong in the effective-interest calculation.

Financial Mathematics shall not independently classify financial instruments under IFRS 9 or IPSAS 41.

### 21\. Net present value

The foundation shall provide one authoritative NPV implementation.

NPV=\\sum_{t=0}^{n}\\frac{CF_t}{(1+r)^t}

The initial investment is normally represented as a negative cash flow at time zero.

The architecture shall support regular and irregular dates, zero discount rates, negative rates within the valid domain, multiple initial investments, negative terminal cash flows and changing discount curves.

### 21.1 Illustrative NPV calculation

Assume an initial investment of $10,000 and five annual cash inflows of $3,000 at a 10% discount rate.

| Period  | Cash flow | Present value |
| ------- | --------- | ------------- |
| Initial | −$10,000  | −$10,000.00   |
| Year 1  | $3,000    | $2,727.27     |
| Year 2  | $3,000    | $2,479.34     |
| Year 3  | $3,000    | $2,253.94     |
| Year 4  | $3,000    | $2,049.04     |
| Year 5  | $3,000    | $1,862.76     |
| NPV     |           | $1,372.36     |

The total is calculated before display rounding.

The Finance or Capital Budgeting component may use the result in an investment decision.

Financial Mathematics must not independently approve the investment.

### 22\. Internal rate of return

IRR shall be defined as a rate satisfying the relevant cash-flow equation:

0=\\sum_{t=0}^{n}\\frac{CF_t}{(1+r)^t}

The existing IRR implementations shall be reconciled into one authoritative financial equation and root-solving contract.

### 22.1 Multiple-root handling

IRR does not always have exactly one solution.

Consider:

| Period | Cash flow |
| ------ | --------- |
| 0      | −100      |
| 1      | +230      |
| 2      | −132      |

This series has two valid periodic IRRs: 10% and 20%.

### Multiple IRR solutions

NPV for the illustrative cash-flow seriesBoth roots are mathematically valid. Selecting one requires an explicit policy.

The solver must distinguish:

| Outcome                 | Meaning                                                    |
| ----------------------- | ---------------------------------------------------------- |
| Unique root established | One root established within the declared domain            |
| Multiple roots          | More than one valid solution found                         |
| No root established     | No solution established under the declared search contract |
| Indeterminate           | Search cannot establish the outcome                        |
| Non-convergent          | Numerical method failed                                    |
| Invalid equation        | Inputs do not define a valid financial equation            |

The crate must not silently return the first root and claim that it is the only valid IRR.

### 23\. XNPV and XIRR

Financial Mathematics shall support irregularly dated cash flows.

For an applicable year-fraction convention:

XNPV=\\sum_{i=0}^{n}\\frac{CF_i}{(1+r)^{\\tau_i}}

Where is the applicable year fraction from the reference date.

XIRR solves the corresponding equation for the rate at which XNPV equals zero.

Calendar shall supply year fractions.

Spreadsheet compatibility modes may implement explicitly versioned conventions, such as a fixed 365-day denominator, without imposing those conventions on every Vimbai calculation.

### 24\. Modified internal rate of return

MIRR shall support separate financing and reinvestment rates.

MIRR=
\\left(
\\frac{FV_{\\text{positive flows}}}
{-PV_{\\text{negative flows}}}
\\right)^{1/n}-1

The crate must validate that the required positive and negative cash-flow components exist and that the duration and rates are mathematically appropriate.

Financing and reinvestment assumptions shall be explicit.

### 25\. Capital budgeting mathematics

Financial Mathematics shall provide the arithmetic required by existing capital-budgeting services.

| Method                  | Responsibility                             |
| ----------------------- | ------------------------------------------ |
| NPV                     | Discounted net cash-flow calculation       |
| IRR                     | Financial equation root solving            |
| MIRR                    | Financing and reinvestment-adjusted return |
| Profitability index     | Applicable present-value ratio             |
| Payback period          | Recovery of initial investment             |
| Discounted payback      | Recovery using discounted flows            |
| Equivalent annual cost  | Annualised cost comparison                 |
| Equivalent annual value | Annualised economic value                  |
| Incremental return      | Comparison of supplied incremental flows   |
| Crossover rate          | Rate at which two NPV profiles intersect   |

Project ranking, capital allocation, investment approval and strategic decision-making shall remain outside Financial Mathematics.

### 26\. Debt and bond mathematics

Financial Mathematics shall support reusable debt arithmetic without becoming a financial instrument registry or bond valuation engine.

| Calculation                     | Ownership                              |
| ------------------------------- | -------------------------------------- |
| Coupon amount                   | Financial Mathematics                  |
| Coupon accrual                  | Financial Mathematics                  |
| Coupon payment dates            | Calendar and instrument terms          |
| Face value and coupon terms     | Financial Instruments                  |
| Clean-to-dirty price conversion | Financial Mathematics                  |
| Market bond quotation           | Market Data                            |
| Bond valuation methodology      | Valuation                              |
| Yield equation solving          | Financial Mathematics                  |
| Credit-risk assumptions         | Risk                                   |
| Debt administration             | Treasury or owning liability component |

For a conventional bond quotation:

P_{\\text{dirty}}=P_{\\text{clean}}+AI

Where is accrued interest expressed in compatible quotation units.

The crate must validate whether prices are expressed as monetary amounts, percentages of par or another quotation convention.

### 27\. Financial return mathematics

The crate shall support reusable financial return calculations.

| Return                | Mathematical responsibility                   |
| --------------------- | --------------------------------------------- |
| Simple return         | Change relative to starting amount            |
| Holding-period return | Price change and supplied distributions       |
| Total return          | Applicable economic gains and distributions   |
| Cumulative return     | Compounded sequence of returns                |
| Annualised return     | Equivalent annual rate                        |
| Money-weighted return | Return considering cash-flow timing           |
| Time-weighted return  | Chain-linked subperiod returns                |
| Modified Dietz        | Weighted external cash-flow calculation       |
| Real return           | Inflation-adjusted return                     |
| Logarithmic return    | Logarithmic change where mathematically valid |

For time-weighted returns:

R=\\prod_{i=1}^{n}(1+r_i)-1

Investment shall determine portfolio boundaries, external cash flows and performance measurement policies.

Financial Mathematics shall calculate the return from those supplied inputs.

### 28\. Growth mathematics

The crate shall support absolute growth, percentage growth, compound growth, annualised growth, declining growth and doubling-time calculations.

For compound annual growth:

CAGR=
\\left(\\frac{V_{\\text{end}}}{V_{\\text{start}}}\\right)^{1/n}-1

The conventional formula requires an appropriate positive starting value, compatible ending value and positive duration.

A zero or negative starting amount must not silently produce a misleading growth percentage.

Forecasting and prediction shall remain with the appropriate specialist components.

### 29\. Inflation and purchasing-power mathematics

Vimbai must support economies experiencing inflation, deflation, currency redenomination and hyperinflation.

The exact conventional relationship between nominal return, real return and inflation is:

1+r_{\\text{real}}=
\\frac{1+r_{\\text{nominal}}}{1+\\pi}

### Real financial return

Nominal return

15%

Inflation rate

20%

Inflation-adjusted return

### -4.17%

A positive nominal return can still represent a loss of purchasing power.

Market Data shall own observed inflation indices.

Accounting shall own applicable hyperinflationary accounting treatment, including IAS 29 requirements.

Financial Mathematics shall provide index ratios, rebasing, purchasing-power arithmetic and nominal-to-real conversions.

### 30\. Multi-currency financial mathematics

Financial Mathematics shall provide reusable currency conversion arithmetic.

A_B=A_A\\times R_{A\\rightarrow B}

The crate must explicitly distinguish the base currency, quote currency, exchange-rate direction, amount, quotation basis and applicable rounding policy.

### 30.1 Responsibility boundaries

| Capability                       | Owner                                     |
| -------------------------------- | ----------------------------------------- |
| Currency identity                | Currency                                  |
| Historical currency definitions  | Currency                                  |
| Redenomination definition        | Currency                                  |
| Observed exchange rates          | Market Data                               |
| Rate multiplication and division | Financial Mathematics                     |
| Cross-rate arithmetic            | Financial Mathematics                     |
| Exchange-rate source selection   | Authorised consumer and applicable policy |
| Foreign-exchange accounting      | Accounting                                |
| Currency trading and hedging     | Treasury or external authorised systems   |

The existing `common/src/fx.rs` must be fully audited before its reusable arithmetic is migrated.

The crate must support every registered currency without a hardcoded currency enumeration.

### 31\. Allocation and distribution mathematics

The crate shall support mathematically correct allocation of monetary amounts across arbitrary numbers of recipients, accounts, resources or contractual interests.

Supported allocation methods shall include equal, proportional, weighted, constrained and deterministic remainder allocation.

For weighted allocation:

A_i=A\\frac{w_i}{\\sum_jw_j}

The denominator must be valid and nonzero.

The resulting allocations must reconcile to the original amount under the specified rounding policy.

Financial Mathematics shall not determine employee salaries, ownership rights, dividend entitlements, tax obligations or community distribution rules.

### 32\. Ratio mathematics

Financial Mathematics shall own reusable ratio and percentage arithmetic.

It shall not independently determine the accounting definitions of financial statement ratios.

| Calculation         | Mathematical contract                                |
| ------------------- | ---------------------------------------------------- |
| Percentage change   | Change divided by valid reference amount             |
| Margin              | Applicable difference divided by revenue             |
| Markup              | Applicable difference divided by cost                |
| Coverage            | Compatible numerator divided by obligation           |
| Leverage            | Compatible financing relationship                    |
| Weighted ratio      | Explicitly weighted compatible ratios                |
| Break-even quantity | Supplied fixed cost divided by contribution per unit |

A zero denominator must produce an undefined-ratio outcome rather than an invented zero result.

Accounting and financial analysis components shall own the interpretation and selection of financial statement measures.

### 33\. Cost of capital mathematics

Financial Mathematics shall provide reusable weighted cost arithmetic.

For example:

WACC=
\\frac{E}{D+E}R_e+
\\frac{D}{D+E}R_d(1-T)

The crate shall validate weights, amounts, rates and mathematical applicability.

Valuation shall determine whether WACC is an appropriate discount rate.

Taxation and Accounting shall determine the applicable tax treatment.

No universal tax rate, required return or capital structure shall be hardcoded.

### 34\. Fee and charge mathematics

The foundation shall support arithmetic for fixed, proportional, tiered, recurring, capped, minimum, inclusive and exclusive fees.

This functionality shall be reusable for loan fees, service charges, transaction costs, contractual charges, investment expenses and other economic arrangements.

The crate shall not own Vimbai's subscription prices or monetisation policies.

It shall calculate amounts from supplied, authorised fee definitions.

### 35\. Financial curve arithmetic

Financial Mathematics shall support mathematical relationships between spot rates, forward rates, zero rates and discount factors.

For example:

F_{t_1,t_2}=
\\frac{DF(t_1)}{DF(t_2)}

This represents an implied accumulation factor between two dates.

Converting that factor into a forward interest rate requires an explicit compounding and year-fraction convention.

| Component                     | Responsibility                                   |
| ----------------------------- | ------------------------------------------------ |
| Market Data                   | Published curves and observations                |
| Valuation                     | Curve construction and calibration methodology   |
| Financial Mathematics         | Financial curve arithmetic                       |
| Approved numerical foundation | Generic interpolation and numerical optimisation |
| Calendar                      | Applicable time fractions                        |

There must not be independent competing yield-curve engines in each crate.

### 36\. Probability-weighted financial mathematics

The crate shall calculate financial expectations from supplied probabilities and compatible monetary amounts.

E\[X\]=\\sum_{i=1}^{n}p_iX_i

It shall validate the probability representation and applicable normalisation policy.

Statistics shall own probability distributions and statistical estimation.

Risk shall own credit and market risk assumptions.

Actuarial shall own mortality, longevity and insurance-related probabilities.

Financial Mathematics shall calculate the monetary result without duplicating those models.

### 37\. Depreciation arithmetic

Reusable mathematical depreciation operations may be centralised in Financial Mathematics where repository-wide ownership is approved.

For example, straight-line arithmetic:

D=\\frac{C-R}{N}

Where is cost, is residual amount and is the applicable number of periods.

The foundation may supply declining-balance, units-of-production and sum-of-years-digits arithmetic.

However, Accounting and Assets shall retain responsibility for useful-life selection, depreciation policy, recognition, componentisation, impairment, revaluation, asset lifecycle and posting.

The existing asset and accounting implementations must be audited before any extraction.

### 38\. Islamic finance and alternative financial arrangements

Financial Mathematics must not assume that every financial arrangement involves interest-bearing debt.

It shall support reusable arithmetic for profit-sharing, deferred payments, instalment sales, rental payments, participation-based distributions and indexed contractual payments.

| Arrangement           | Mathematical contribution                    |
| --------------------- | -------------------------------------------- |
| Murabaha              | Supplied markup and payment arithmetic       |
| Ijara                 | Rental payment arithmetic                    |
| Mudarabah             | Supplied profit-sharing ratios               |
| Musharakah            | Contribution and distribution arithmetic     |
| Sukuk                 | Applicable contractual cash-flow mathematics |
| Interest-free lending | Principal repayment schedules                |
| Cooperative finance   | Contribution and distribution arithmetic     |

Financial Instruments and Contracts shall define the arrangements.

Applicable Accounting and Standards components shall determine their treatment.

Financial Mathematics must not independently certify religious or legal compliance.

### 39\. Numerical solver architecture

The crate shall define financial equations and financial-specific solving requirements.

Generic numerical algorithms shall be supplied by an approved reusable numerical foundation.

Supported solver strategies may include Newton-Raphson, bisection, secant, Brent-type methods, interval-based root isolation and approved arbitrary-precision methods.

### 39.1 Solver execution contract

```rust
pub struct SolverPolicy {
    search_domain: SearchDomain,
    absolute_tolerance: NumericalTolerance,
    relative_tolerance: NumericalTolerance,
    residual_tolerance: NumericalTolerance,
    execution_budget: ExecutionBudget,
    root_selection: RootSelectionPolicy,
}
```

Every successful solution shall preserve its root estimate, search domain, residual, convergence status, method version and applicable numerical limitations.

A small change between consecutive estimates is not sufficient proof that the underlying financial equation has been solved.

The result must also satisfy the applicable residual requirement.

### 40\. Numerical safety

| Condition                       | Required behaviour                       |
| ------------------------------- | ---------------------------------------- |
| Division by zero                | Typed error                              |
| Invalid logarithm domain        | Typed error                              |
| Invalid fractional exponent     | Typed error                              |
| Non-finite input                | Reject authoritative input               |
| Overflow                        | Explicit failure                         |
| Underflow affecting correctness | Explicit diagnostic or failure           |
| Loss of monetary precision      | Reject or disclose under approved policy |
| Non-convergence                 | Typed outcome                            |
| Multiple valid roots            | Preserve ambiguity                       |
| Unsupported precision           | Explicit failure                         |
| Execution budget exceeded       | Controlled termination                   |
| Invalid financial convention    | Reject rather than guess                 |

The crate shall not silently clamp invalid rates, periods or monetary amounts to convenient defaults.

Defensive numerical bounds may be used where justified by the algorithm, representation or execution budget. They must not be disguised as universal financial limits.

### 41\. Calculation outcomes

```text
CalculationOutcome
├── Exact
├── Rounded
├── Approximated
├── Conditional
├── MultipleSolutions
├── Undefined
├── Indeterminate
├── Unsupported
├── NonConvergent
├── Cancelled
└── Failed
```

A missing result must never be represented as zero merely to maintain compatibility with an old API.

Zero is a valid financial value.

Undefined, missing and failed calculations are different states.

### 42\. Historical reproducibility

Every calculation used as authoritative financial evidence shall be reproducible under its declared historical execution contract.

```text
CalculationReproducibilityManifest
├── Calculation identity
├── Mathematical method identity
├── Method version
├── Input values or immutable references
├── Currency references
├── Calendar convention references
├── Precision policy
├── Rounding policy
├── Numerical backend reference
├── Solver configuration
├── Execution result
├── Approximation evidence
├── Calculation lineage
└── Integrity references
```

An updated financial formula must not silently alter historical calculations.

Corrected calculations shall produce separately identifiable results.

Accounting shall determine whether those corrections require restatement or financial adjustment.

### 43\. Financial method registry

The crate shall support independently identifiable and versioned mathematical methods.

| Metadata                | Requirement                                     |
| ----------------------- | ----------------------------------------------- |
| Method identity         | Permanent reference                             |
| Version                 | Immutable method version                        |
| Mathematical formula    | Documented                                      |
| Input schema            | Validated                                       |
| Output schema           | Canonical                                       |
| Mathematical domain     | Explicit                                        |
| Precision requirements  | Documented                                      |
| Approximation behaviour | Documented                                      |
| Dependencies            | Approved                                        |
| Verification            | Reference tests                                 |
| Compatibility           | Existing consumer requirements                  |
| Status                  | Approved, experimental, deprecated or withdrawn |

Adding a new mathematical method shall not require rewriting unrelated methods.

Custom methods may compose approved mathematical operations through validated contracts.

Arbitrary untrusted executable code shall not be loaded into the financial calculation engine.

### 44\. End-to-end calculation execution

Calculation request

Financial amounts, rates, dates and requested method

Method resolution

Resolve the approved mathematical method and version

Input validation

Check currencies, dimensions and mathematical domains

Precision resolution

Determine working precision and rounding boundaries

Execution planning

Establish numerical and resource requirements

Mathematical execution

Perform the calculation using authoritative primitives

Verification

Validate residuals, invariants and approximation limits

Evidence generation

Preserve calculation lineage and diagnostics

Calculation result

Return the result to the authorised consumer

The calculation engine shall remain side-effect-free wherever practical.

Persistence, external service access and financial posting shall remain outside the mathematical execution path.

### 45\. Ledger Core non-duplication

The inspected Ledger Core public interface exposes double-entry validation, hash-chain functionality and reversal validation.

Financial Mathematics shall not duplicate these capabilities.

| Responsibility                            | Financial Mathematics ownership |
| ----------------------------------------- | ------------------------------- |
| Calculate interest                        | Yes                             |
| Calculate present value                   | Yes                             |
| Calculate amortisation                    | Yes                             |
| Calculate allocation amounts              | Yes                             |
| Calculate financial rates                 | Yes                             |
| Construct authoritative journal entries   | No                              |
| Validate double-entry journals            | No                              |
| Maintain account balances                 | No                              |
| Create ledger hash chains                 | No                              |
| Reverse ledger transactions               | No                              |
| Enforce ledger immutability               | No                              |
| Implement ledger recovery                 | No                              |
| Implement financial transaction atomicity | No                              |

Financial Mathematics calculates financial quantities. It does not record financial events.

### 46\. Accounting integration

Financial Mathematics shall support Accounting without becoming a second accounting engine.

| Accounting capability           | Mathematical contribution                      |
| ------------------------------- | ---------------------------------------------- |
| Interest accrual                | Interest arithmetic                            |
| Financial instrument accounting | Effective-interest mathematics                 |
| Lease accounting                | Payment discounting                            |
| Depreciation                    | Reusable depreciation arithmetic               |
| Provisions                      | Present-value arithmetic                       |
| Foreign currency                | Conversion arithmetic                          |
| Employee benefits               | Discounting and weighted monetary calculations |
| Revenue allocation              | Proportional allocation                        |
| Hyperinflation                  | Index adjustment arithmetic                    |
| Impairment                      | Supporting financial mathematics               |
| Financial ratios                | Validated ratio primitives                     |

Accounting shall determine recognition, measurement policy, classification, reporting, disclosures and authorised journal construction.

### 47\. Valuation integration

The previously designed Valuation crate shall consume Financial Mathematics.

| Financial Mathematics    | Valuation                        |
| ------------------------ | -------------------------------- |
| Present-value arithmetic | Discounted cash-flow valuation   |
| Annuity arithmetic       | Income-producing asset valuation |
| Coupon arithmetic        | Bond valuation                   |
| Yield solving            | Instrument valuation             |
| Discount factors         | Discounted economic measurement  |
| Weighted arithmetic      | Composite valuation              |
| Rate conversion          | Model consistency                |
| Inflation adjustment     | Real-value measurement           |

Black-Scholes, business valuation, property valuation and other economic pricing models belong in Valuation.

Generic normal-distribution functions currently found in `common/src/normal.rs` shall be reconciled with Statistics.

Financial Mathematics must not duplicate those models.

### 48\. Actuarial and Statistics integration

Statistics

Probability, distributions, estimation and statistical mathematics

Financial Mathematics

Discounting, interest, financial cash flows and monetary arithmetic

Actuarial

Life-contingent, insurance and pension calculations using approved foundations

This diagram illustrates composition rather than mandating that every Financial Mathematics module depend on Statistics.

Pure financial arithmetic shall remain usable independently of actuarial or statistical capabilities.

### 49\. Continuous financial calculation

Vimbai must support financial information at any supported instant without waiting for the end of an accounting period.

For example, interest accrued up to a requested time may be calculated immediately from an authorised principal history, contractual rate and applicable accrual convention.

New financial event

Requested as-of time

Resolve applicable inputs

Financial Mathematics calculation

Accounting and reporting

Apply recognition rules and distinguish posted from calculated amounts

Continuous calculation shall not bypass legitimate period controls or cause unauthorised ledger mutations.

### 50\. Offline-first architecture

All core mathematical operations shall be executable offline when their required inputs are available.

| Operation                                  | Internet required?                     |
| ------------------------------------------ | -------------------------------------- |
| Simple interest                            | No                                     |
| Compound interest                          | No                                     |
| Amortisation                               | No                                     |
| Present value                              | No                                     |
| Future value                               | No                                     |
| NPV                                        | No                                     |
| IRR                                        | No                                     |
| Currency conversion using supplied rate    | No                                     |
| Inflation adjustment using supplied index  | No                                     |
| Historical calculation reproduction        | No, if inputs and methods are retained |
| Obtaining new external market observations | Outside this crate                     |

The crate shall have no mandatory cloud service, external API, commercial calculator or subscription dependency.

### 51\. Scalability and resource management

Offline mobile

Personal savings, loans and lightweight calculations

Desktop

Business cash flows, investment analysis and amortisation schedules

Self-hosted server

Concurrent organisation-wide financial calculations

Institutional infrastructure

Large financial schedules and extensive instrument cash flows

Distributed infrastructure

Partitioned calculation workloads across independently administered organisations

The architecture must support configurable working precision, streaming cash-flow input, lazy schedule generation, incremental aggregation, cancellation and bounded execution.

No arbitrary hardcoded business limits shall restrict the number of cash flows, currencies, financial periods, organisations or calculation requests.

Physical memory, execution time and numerical representation constraints must still be respected.

### 52\. Concurrency and resilience

Financial calculations shall operate over immutable validated inputs.

| Condition                      | Required behaviour                         |
| ------------------------------ | ------------------------------------------ |
| Concurrent calculations        | Independent results                        |
| Input changes during execution | Continue using original snapshot           |
| Method update                  | Preserve selected method version           |
| Calculation cancellation       | Explicit cancellation outcome              |
| Resource exhaustion            | Controlled failure                         |
| Numerical failure              | Isolate failed calculation                 |
| Batch failure                  | Preserve unaffected successful results     |
| Worker interruption            | Recover through approved runtime contracts |
| Organisation failure           | No cross-organisation failure propagation  |

Financial Mathematics shall not implement its own distributed scheduler, database, general-purpose event bus or synchronisation engine.

### 53\. Security architecture

The crate shall enforce:

```rust
#![forbid(unsafe_code)]
```

Its principal security concerns are mathematical integrity, malicious input, resource exhaustion and calculation reproducibility.

| Threat                                 | Protection                                    |
| -------------------------------------- | --------------------------------------------- |
| Manipulated monetary input             | Validated monetary contracts                  |
| Maliciously large exponents            | Resource-aware arithmetic                     |
| Excessive precision requests           | Configurable precision budgets                |
| Invalid rates                          | Domain validation                             |
| Numerical denial of service            | Execution budgets                             |
| Malicious custom methods               | Approved operation registry                   |
| Calculation result tampering           | Canonical evidence and integrity references   |
| Hidden rounding manipulation           | Explicit rounding policy                      |
| Unauthorised financial decisions       | Existing application and security enforcement |
| Cross-organisation information leakage | Existing tenancy isolation                    |

The crate must not duplicate RBAC, ABAC, identity, cryptography, key management or zero-trust enforcement.

### 54\. Vimbai Intelligence integration

Financial Mathematics shall provide deterministic and explainable calculations to Vimbai Intelligence.

| Intelligence capability                   | Mathematical contribution   |
| ----------------------------------------- | --------------------------- |
| Identify unusual borrowing costs          | Effective-rate calculation  |
| Explain compound interest                 | Interest breakdown          |
| Detect inconsistent repayment schedules   | Amortisation reconciliation |
| Compare investment cash flows             | NPV and IRR                 |
| Explain purchasing-power changes          | Inflation arithmetic        |
| Detect invalid financial ratios           | Ratio diagnostics           |
| Identify incorrect currency conversions   | Conversion validation       |
| Detect excessive rounding differences     | Precision evidence          |
| Explain financial growth                  | Growth calculations         |
| Detect inconsistent financial projections | Cash-flow validation        |

Intelligence must not silently change financial inputs or invent missing assumptions.

### 55\. Multimodal and OCR+ integration

Multimodal and OCR+ may extract candidate financial inputs from loan agreements, bank statements, handwritten books, bond documents, invoices, repayment schedules and other financial evidence.

Financial Mathematics shall validate the extracted amounts, dates, rates and mathematical relationships.

For example, OCR+ may extract an interest rate of 12%.

The calculation engine must establish whether the rate is annual, monthly, nominal, effective or another convention before using it.

OCR and document recognition shall remain outside Financial Mathematics.

### 56\. Universal Book integration

| Vimbai Book                | Financial mathematics applications                            |
| -------------------------- | ------------------------------------------------------------- |
| Personal                   | Savings, loans and purchasing power                           |
| Household                  | Mortgages, instalments and household financing                |
| Community                  | Contribution allocation and shared obligations                |
| Sole Trader                | Financing, investment and cash-flow calculations              |
| Company                    | Capital budgeting, financing and financial analysis           |
| Government                 | Public debt, infrastructure financing and fiscal calculations |
| Nonprofit                  | Funding allocations and financial projections                 |
| Financial Institution      | Interest, amortisation, yield and rate calculations           |
| International Organisation | Multi-currency financial mathematics                          |
| Agricultural organisation  | Seasonal cash flows and financing                             |
| Future Books               | Reuse existing mathematical foundations                       |

Adding another Book must not require changing the financial mathematics engine.

Commercial feature entitlements shall remain outside this foundation.

### 57\. Error architecture

```text
FinancialMathError
├── InvalidAmount
├── InvalidRate
├── InvalidPercentage
├── InvalidRatio
├── InvalidWeight
├── InvalidSpread
├── InvalidCurrency
├── InvalidPeriod
├── InvalidDate
├── InvalidDayCountReference
├── InvalidCompoundingConvention
├── InvalidPaymentTiming
├── InvalidCashFlow
├── InvalidSchedule
├── InvalidPrecisionPolicy
├── InvalidRoundingPolicy
├── InvalidSolverPolicy
├── InvalidMathematicalDomain
├── MissingInput
├── MissingRate
├── MissingCurrency
├── MissingTemporalConvention
├── MissingCashFlow
├── CurrencyMismatch
├── UnitMismatch
├── TemporalMismatch
├── DivisionByZero
├── UndefinedRatio
├── InvalidLogarithm
├── InvalidExponent
├── ArithmeticOverflow
├── ArithmeticUnderflow
├── PrecisionLoss
├── ApproximationFailure
├── ApproximationToleranceExceeded
├── NumericalInstability
├── InvalidRootBracket
├── MultipleRoots
├── RootNotEstablished
├── ConvergenceFailure
├── ScheduleReconciliationFailure
├── AllocationReconciliationFailure
├── ResourceBudgetExceeded
├── ExecutionCancelled
├── UnsupportedMethod
├── UnknownMethodVersion
├── CompatibilityFailure
└── IntegrityFailure
```

Errors shall be typed, machine-readable, deterministic and localisable.

The foundation shall not expose database-specific errors as its primary mathematical error contract.

### 58\. Existing implementation migration

### 58.1 Capital Valuation reconciliation

| Existing file        | Proposed migration                                                      |
| -------------------- | ----------------------------------------------------------------------- |
| time_value.rs        | Extract reusable interest, annuity and time-value mathematics           |
| irr.rs               | Consolidate financial equation and root-solving contracts               |
| dcf.rs               | Extract reusable discounting; retain valuation methodology in Valuation |
| payback.rs           | Extract mathematical payback operations                                 |
| growth.rs            | Extract reusable growth arithmetic                                      |
| capital_budgeting.rs | Retain specialist capital-budgeting workflows                           |
| capital_returns.rs   | Reconcile mathematical return calculations                              |
| allocation.rs        | Extract reusable allocation arithmetic where applicable                 |
| risk_return.rs       | Reconcile with Statistics, Risk and return mathematics                  |
| valuation.rs         | Retain valuation methodology under Valuation                            |
| merger.rs            | Retain corporate finance responsibilities                               |

### 58.2 Finance domain reconciliation

```text
domains/finance/src/
├── discounting.rs
├── internal_rate_return.rs
├── net_present_value.rs
├── payback_period.rs
├── continue_shutdown.rs
├── personal_money.rs
└── personal_finance.rs
```

The existing services shall retain application-level decisions, payload validation, financial workflows and response compatibility.

Reusable financial calculations shall delegate to the authoritative foundation.

### 58.3 Shared common reconciliation

| Existing file     | Required direction                                      |
| ----------------- | ------------------------------------------------------- |
| money.rs          | Preserve authoritative Money                            |
| numbers.rs        | Reconcile generic numerical helpers and legacy rounding |
| normal.rs         | Separate Statistics and Valuation responsibilities      |
| fx.rs             | Audit and consolidate applicable conversion arithmetic  |
| dates.rs          | Reconcile temporal operations with Calendar             |
| document_money.rs | Preserve document-specific monetary semantics           |

The final extraction destinations require complete source and dependency inspection.

No existing working functionality shall be removed merely because the proposed crate contains a similarly named module.

### 59\. Mandatory regression cases

The verified inherited behaviours shall receive dedicated regression tests.

| Test case                               | Required result                       |
| --------------------------------------- | ------------------------------------- |
| Unknown compounding convention          | Explicit validation failure           |
| Missing interest rate                   | Missing-input error                   |
| Explicit zero interest rate             | Valid calculation                     |
| Invalid discount rate                   | Domain error                          |
| Negative IRR                            | Correct signed percentage             |
| Multiple IRRs                           | Ambiguity preserved                   |
| No established IRR                      | Explicit outcome                      |
| Negative terminal cash flow             | Included                              |
| Invalid negative duration               | Explicit error where unsupported      |
| Zero profitability denominator          | Undefined ratio                       |
| Monetary amount beyond f64 precision    | Preserve authoritative decimal amount |
| Invalid floating-point input            | Rejected                              |
| Currency with non-two-decimal precision | Correct applicable rounding           |
| Very large period count                 | Checked execution or resource failure |
| Non-convergent solver                   | No fabricated successful result       |

### 60\. Fundamental mathematical invariants

| Invariant               | Guarantee                                               |
| ----------------------- | ------------------------------------------------------- |
| Monetary integrity      | No unintended monetary precision loss                   |
| Rate integrity          | Explicit rate convention                                |
| Currency integrity      | No addition of incompatible currencies                  |
| Temporal integrity      | Correct supplied period semantics                       |
| Allocation conservation | Allocations reconcile to original amount                |
| Schedule reconciliation | Balance relationships hold                              |
| Discounting consistency | Compatible rate and period conventions                  |
| Root validity           | Successful roots satisfy declared residual requirements |
| Numerical integrity     | Approximation limits are respected                      |
| Missing-input integrity | Missing values are not silently invented                |
| Determinism             | Reproducible declared execution                         |
| Historical integrity    | Method versions preserved                               |
| Security                | Validated input and controlled execution                |
| Modularity              | One authoritative implementation per operation          |
| Ledger isolation        | Calculations cannot directly mutate financial records   |

### 61\. Testing and verification architecture

| Test category          | Required coverage                            |
| ---------------------- | -------------------------------------------- |
| Unit testing           | Every mathematical operation                 |
| Reference testing      | Independently calculated examples            |
| Differential testing   | Approved independent implementations         |
| Property testing       | Mathematical invariants                      |
| Regression testing     | Existing inherited defects                   |
| Boundary testing       | Zero, negative and extreme values            |
| Precision testing      | High-precision monetary amounts              |
| Solver testing         | Unique, multiple and absent roots            |
| Schedule testing       | Irregular and changing payments              |
| Currency testing       | Multiple precision and quotation conventions |
| Calendar integration   | Different day-count conventions              |
| Fuzz testing           | Malformed and malicious inputs               |
| Concurrency testing    | Independent deterministic execution          |
| Offline testing        | No external dependencies                     |
| Recovery testing       | Interrupted and cancelled calculations       |
| Scale testing          | Large schedules and cash-flow series         |
| Integration testing    | Existing Vimbai consumers                    |
| Cross-platform testing | Declared numerical reproducibility           |

Financial correctness must be established through mathematical verification, not merely successful compilation.

### 62\. Proposed implementation sequence

| Phase | Required work                                   |
| ----- | ----------------------------------------------- |
| FM1   | Complete repository governance inspection       |
| FM2   | Audit existing financial calculation sources    |
| FM3   | Audit all mathematical consumers                |
| FM4   | Reconcile common foundation dependencies        |
| FM5   | Approve Money and numerical primitive ownership |
| FM6   | Define canonical rate and ratio types           |
| FM7   | Define precision and rounding contracts         |
| FM8   | Establish temporal integration                  |
| FM9   | Consolidate rate conversions                    |
| FM10  | Consolidate interest mathematics                |
| FM11  | Consolidate compounding                         |
| FM12  | Implement time-value contracts                  |
| FM13  | Consolidate discounting                         |
| FM14  | Define cash-flow contracts                      |
| FM15  | Implement annuity mathematics                   |
| FM16  | Implement perpetuity mathematics                |
| FM17  | Implement amortisation                          |
| FM18  | Implement effective-interest mathematics        |
| FM19  | Consolidate NPV                                 |
| FM20  | Consolidate IRR and financial solvers           |
| FM21  | Implement dated cash-flow calculations          |
| FM22  | Implement MIRR and payback mathematics          |
| FM23  | Implement debt mathematics                      |
| FM24  | Implement return and growth mathematics         |
| FM25  | Implement inflation mathematics                 |
| FM26  | Reconcile currency mathematics                  |
| FM27  | Consolidate allocation and ratio arithmetic     |
| FM28  | Implement fee and contractual arithmetic        |
| FM29  | Implement financial curve arithmetic            |
| FM30  | Establish method versioning                     |
| FM31  | Implement historical reproducibility            |
| FM32  | Establish execution and resource contracts      |
| FM33  | Migrate Capital Valuation consumers             |
| FM34  | Migrate Finance consumers                       |
| FM35  | Reconcile Accounting consumers                  |
| FM36  | Integrate Valuation and Actuarial               |
| FM37  | Verify Ledger Core isolation                    |
| FM38  | Complete numerical conformance verification     |
| FM39  | Complete concurrency and scale verification     |
| FM40  | Complete independent acceptance assessment      |

Migration shall proceed dependency-first.

### 63\. Acceptance targets

| Metric                                     | Target       |
| ------------------------------------------ | ------------ |
| Approved mathematical contract coverage    | 100%         |
| Applicable reference tests                 | 100% passing |
| Monetary precision compliance              | 100%         |
| Successful solver residual compliance      | 100%         |
| Historical method identification           | 100%         |
| Allocation reconciliation                  | 100%         |
| Amortisation schedule reconciliation       | 100%         |
| Supported offline calculations             | 100%         |
| Silent invalid-input substitutions         | 0            |
| Fabricated successful calculations         | 0            |
| Undocumented rounding policies             | 0            |
| Duplicate authoritative financial formulas | 0            |
| Duplicate Money implementations            | 0            |
| Duplicate accounting engines               | 0            |
| Duplicate Ledger Core implementations      | 0            |
| Unsafe crate-owned Rust                    | 0            |
| Arbitrary hardcoded business limits        | 0            |
| Mandatory external calculation providers   | 0            |

These are future acceptance targets, not achieved implementation results.

### 64\. Individual file design requirements

Every proposed file shall receive its own comprehensive design contract before implementation readiness is declared.

| Section             | Required information                |
| ------------------- | ----------------------------------- |
| PURPOSE             | Reason for existence                |
| STATUS              | Design and implementation readiness |
| SCOPE               | Owned responsibilities              |
| NON_SCOPE           | Excluded responsibilities           |
| PUBLIC_CONTRACTS    | Types and interfaces                |
| DEPENDENCIES        | Approved dependencies               |
| INVARIANTS          | Mathematical guarantees             |
| DATA_MODEL          | Canonical representations           |
| FORMULAE            | Complete mathematical definitions   |
| ALGORITHMS          | Execution behaviour                 |
| MATHEMATICAL_DOMAIN | Valid input conditions              |
| NUMERICAL_SEMANTICS | Exactness and approximation         |
| PRECISION_POLICY    | Working and output precision        |
| ROUNDING_POLICY     | Permitted rounding boundaries       |
| TEMPORAL_SEMANTICS  | Applicable financial intervals      |
| ERROR_SEMANTICS     | Explicit failure conditions         |
| SECURITY            | Trust boundaries                    |
| CONCURRENCY         | Concurrent execution guarantees     |
| RESOURCE_MANAGEMENT | Execution budgets                   |
| PROVENANCE          | Calculation evidence                |
| INTEROPERABILITY    | External representations            |
| COMPATIBILITY       | Existing consumer requirements      |
| VERIFICATION        | Reference and property tests        |
| ACCEPTANCE_CRITERIA | Completion requirements             |
| FREEZE_CRITERIA     | Conditions for stable contracts     |

Empty modules, placeholder algorithms, fabricated outputs and unverified mathematical approximations shall not satisfy acceptance.

### 65\. D4 design readiness checklist

### Financial Mathematics design acceptance

0/31

### 0%

Complete repository governance inspection

Complete existing mathematical source audit

Complete consumer audit

Approve acyclic dependency graph

Authoritative Money integration

Canonical rate and ratio contracts

Precision and rounding architecture

Calendar integration

Interest and compounding specifications

Time-value specifications

Discounting specifications

Cash-flow contracts

Annuity and perpetuity specifications

Amortisation specifications

Effective-interest specifications

NPV and IRR specifications

Multiple-root and convergence contracts

Debt mathematics specifications

Return and growth specifications

Inflation mathematics specifications

Currency mathematics specifications

Allocation and ratio specifications

Financial curve arithmetic

Statistics and Actuarial integration

Historical reproducibility

Security and resource management

Existing calculation migration plan

Accounting and Valuation integration

Ledger Core isolation

Individual file specifications

Independent D4 acceptance

Future verification checklist. Selecting an item manually does not constitute independent verification.

### 66\. Expanded common foundation architecture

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
│
├── financial_math/
│   ├── Cargo.toml
│   ├── README.md
│   ├── FINANCIAL-MATH-DESIGN.md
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

This represents the proposed expanded architecture, not the currently implemented repository structure.

### 67\. Progress across the 15 common foundations

Foundation design coverage, including this document

### 11 of 15 — 73.3%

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

Design drafted

Actuarial

Remaining

Economic Events

Remaining

Contracts

Remaining

Statistics

Remaining

Ten design documents are verified in the repository. Financial Mathematics is drafted here. This is design coverage, not implementation readiness.

### 68\. Repository verification and outstanding work

| Verification item                     | Status                      |
| ------------------------------------- | --------------------------- |
| Actual repository accessed            | Verified                    |
| Repository commit pinned              | Verified                    |
| Common directory                      | Complete directory listing  |
| Ten preceding design documents        | Verified present            |
| Financial Mathematics directory       | Not present                 |
| Capital Valuation directory           | Inspected directory entries |
| Finance directory                     | Complete directory listing  |
| Existing numerical helpers            | Fully inspected             |
| Existing normal-distribution source   | Partially inspected         |
| Existing Money source                 | Partially inspected         |
| Existing time-value source            | Partially inspected         |
| Existing Capital Valuation IRR        | Partially inspected         |
| Existing Finance discounting          | Partially inspected         |
| Existing Finance IRR                  | Partially inspected         |
| Existing Finance NPV                  | Partially inspected         |
| Ledger Core public interface          | Fully inspected             |
| Valuation design                      | Partially inspected         |
| Repository AGENTS.md                  | Partially inspected         |
| Complete mathematical source audit    | Outstanding                 |
| Complete consumer audit               | Outstanding                 |
| Numerical backend selection           | Outstanding                 |
| Final dependency reconciliation       | Outstanding                 |
| Individual file design specifications | Outstanding                 |
| D4 certification                      | Not achieved                |
| Repository modifications              | None                        |

A bulk source-reading request initially exceeded the Repository Manager's output budget. Smaller requests succeeded, but the complete contents of every relevant source file have not yet been inspected.

The proposed directory structure, package name, mathematical contracts, module boundaries and migration destinations are architectural decisions introduced in this document. They require reconciliation with the complete existing implementation before being frozen.

### 69\. Ultimate institutional architecture

Currency

What monetary denomination exists?

Units

How is the quantity measured?

Calendar

What financial interval applies?

Financial Instruments

What contractual instrument exists?

Market Data

What financial conditions were observed?

Financial Mathematics

How are financial quantities calculated?

Statistics

How are statistical quantities and probabilities calculated?

Actuarial

How are life-contingent and insurance quantities calculated?

Valuation

What is the economic resource or obligation worth?

Accounting

How should the result be recognised and reported?

Ledger Core

How is authoritative financial recording protected?

### 70\. Ultimate objective

The `vimbai_financial_math` crate shall become the mathematical backbone of Vimbai.

Every supported financial calculation shall use validated inputs, authoritative monetary primitives, documented formulas, explicit numerical policies and reproducible mathematical methods.

The architecture shall support financial calculations from the smallest personal savings contribution to enormous sovereign obligations, across existing and future currencies, financial instruments, jurisdictions and economic systems.

It shall remain offline-first, sovereign, modular, extensible, secure, resource-aware and independently verifiable.

Vimbai must not maintain separate versions of the same financial formula for Personal, Household, Company, Government, Accounting, Investment, Treasury and Valuation.

One authoritative mathematical foundation. Many independent consumers. No duplicated financial engines. No silent mathematical errors. No compromise to Ledger Core integrity.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md#L2900). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: An exact rate operand retains the rate convention and distinguishes explicit zero from absence; unsupported precision is not an exact result. See [D143-A](FINANCIAL-MATH-ACCEPTANCE-143.md#d143-a) (proposed NotRun).

File-specific proposed acceptance (NotRun): D143-A: synthetic 100 basis points remains fraction 1/100 and explicit zero remains present; missing basis reports incomplete input rather than defaulting to a period.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev143: Financial Math file-level contracts

[Acceptance and implementation gates](FINANCIAL-MATH-ACCEPTANCE-143.md): all 519 mapped Rust targets have colocated companion designs. Existing Common, Calculations and Treasury behavior is preserved; runtime acceptance is NotRun.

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
| FC-310 | `cash_flows/present_value.rs` | `time_value/present_value.rs`, `cash_flows/dated_cash_flow.rs`, `capital_budgeting_math/dated_net_present_value.rs` |
| FC-311 | `curves/interpolation.rs` | `financial_curves/curve_interpolation_reference.rs`, `financial_curves/curve_math_validation.rs` |
| FC-314 | `rates/conventions.rs` | `rates/rate_basis.rs`, `rates/nominal_rate.rs`, `rates/effective_rate.rs`, `compounding/compounding_convention.rs` |
| FC-317 | `results/quantisation.rs` | `precision/rounding_boundary.rs`, `precision/rounding_policy.rs`, `precision/rounding_residual.rs`, `provenance/rounding_evidence.rs` |
| FC-318 | `schedules/amortisation.rs` | `amortisation/amortisation_schedule.rs`, `amortisation/rounding_reconciliation.rs` |
| FC-320 | `sensitivity/derivatives.rs` | `sensitivity.rs` (new file) |
| FC-322 | `solvers/irr.rs` | `capital_budgeting_math/internal_rate_of_return.rs`, `solvers/root_isolation.rs`, `solvers/root_selection.rs`, `solvers/multiple_roots.rs` |
| FC-324 | `time_value/discounting.rs` | `discounting/discount_factor.rs`, `compounding/compounding_factor.rs`, `discounting/dated_discount.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Converting currencies | `currency_math/` owns the arithmetic of a given rate, including its direction and its inverse. It takes FC-160 and FC-162 from Currency. It never chooses a rate |
| Splitting an amount | `allocation/` chooses weights and calls Common. It has no splitting method of its own |
| Solving for a rate | Common finds one root inside a bracket. `solvers/` here looks for the brackets, reports every root found and says what range was searched. Flows of -100, 230, -132 have two answers, 10% and 20% |
| `numerical/` and `precision/` | They name Common's types and policies for this crate. No arithmetic of their own |
| Sensitivity | FC-320 had no file. [sensitivity.rs](src/sensitivity.rs.md) is added |
| Direction of dependency | Section 4.2 considers wrappers in Common that call this crate. ADR-019 forbids that |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `discounting/discount_factor_conversion.rs` | `financial_curves/discount_factor_conversion.rs` |
| `inflation/indexed_payment.rs` | `contractual_math/indexed_payment.rs` |

### Still open

- `domains/finance` and `calculations/capital_valuation` calculate the same things in floating point today. Moving them needs side-by-side results.

No test named in this design has been run.
