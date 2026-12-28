**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Investment Infrastructure

### INVESTMENT-DESIGN.md

Comprehensive architectural and engineering specification for `rust/crates/domains/investment/`

The proposed `vimbai_investment` crate shall become Vimbai's authoritative domain for investment management, investment portfolios, investment positions, investment lifecycle management, investment performance, investment strategies, investment allocation, investment mandates, investment monitoring and investment-related financial events.

It shall support everyone from an individual purchasing their first investment to households, communities, companies, investment funds, pension funds, insurance companies, financial institutions, governments, sovereign wealth funds and international organisations managing extensive investment portfolios.

The crate shall remain:

* Offline-first, sovereign and self-hostable.

* Implemented using Safe Rust.

* Deterministic under declared execution conditions.

* Independent of particular currencies, jurisdictions and accounting frameworks.

* Extensible without hardcoded business limits.

* Secure, resilient, concurrent and independently verifiable.

* Capable of continuous investment processing and historical reconstruction.

* Resource-aware, scaling from mobile devices to distributed institutional infrastructure.

Investment manages how capital is deployed, held, monitored, allocated and recovered. It must not become another Accounting, Assets, Ownership, Equity, Actuarial, Valuation, Market Data, Financial Instruments, Treasury or Ledger Core implementation.

### 1\. Repository verification

I inspected the actual Vimbai repository through the Mukandara Repository Manager, including a complete paginated enumeration of `rust/crates/`.

| Property                | Verified information                     |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Inspected commit        | 1f98734ee77ebe25b91dead85ce7393abd021ff1 |
| Proposed directory      | rust/crates/domains/investment/          |
| Proposed package        | vimbai_investment                        |
| Architecture layer      | Domain                                   |
| Target design readiness | D4                                       |
| Language                | Safe Rust                                |
| Design document         | INVESTMENT-DESIGN.md                     |

Not currently present

`domains/investment/`

There is no dedicated Investment crate in the inspected snapshot. However, investment-related functionality already exists across Finance, Assets, Equity, Advisory, Capital Valuation, Market Risk and Treasury.

The new Investment domain must consolidate appropriate existing functionality rather than create parallel investment systems.

[View the inspected repository snapshot](https://github.com/Benwellonedge28/Vimbai/tree/1f98734ee77ebe25b91dead85ce7393abd021ff1/rust/crates)

### 1.1 Existing investment-related files

| Existing path relative to rust/crates/                  | Relevant functionality                |
| ------------------------------------------------------- | ------------------------------------- |
| domains/finance/src/investment_monitoring.rs            | Investment monitoring                 |
| calculations/advisory/src/portfolios.rs                 | Portfolio calculations                |
| domains/assets/src/investment_property.rs               | Investment property                   |
| domains/equity/src/initial_investment.rs                | Initial investment and capital outlay |
| calculations/capital_valuation/src/allocation.rs        | Capital allocation                    |
| calculations/capital_valuation/src/appraisal.rs         | Investment appraisal                  |
| calculations/capital_valuation/src/capital_budgeting.rs | Capital budgeting                     |
| calculations/capital_valuation/src/capital_returns.rs   | Capital returns                       |
| calculations/capital_valuation/src/dcf.rs               | Discounted cash flow                  |
| calculations/capital_valuation/src/irr.rs               | Internal rate of return               |
| calculations/capital_valuation/src/payback.rs           | Payback calculations                  |
| calculations/capital_valuation/src/risk_return.rs       | Risk and return                       |
| calculations/capital_valuation/src/valuation.rs         | Valuation                             |
| calculations/market_risk/src/var.rs                     | Value at risk                         |
| calculations/market_risk/src/credit.rs                  | Credit risk                           |
| calculations/market_risk/src/options.rs                 | Options calculations                  |
| calculations/treasury_fx/src/derivatives.rs             | Derivatives calculations              |
| calculations/treasury_fx/src/hedging_analytics.rs       | Hedging analytics                     |
| domains/treasury/src/treasury_risk.rs                   | Treasury risk                         |
| domains/treasury/src/sovereign_treasury.rs              | Sovereign treasury                    |

### 1.2 Existing foundation designs

The repository also contains the following relevant design documents:

```text
rust/crates/
├── common/
│   ├── actuarial/
│   │   └── ACTUARIAL-DESIGN.md
│   ├── financial_instruments/
│   │   └── FINANCIAL-INSTRUMENTS.md
│   ├── market_data/
│   │   └── MARKET-DATA-DESIGN.md
│   └── valuation/
│       └── VALUATION-DESIGN.md
└── domains/
    └── ownership/
        └── OWNERSHIP-DESIGN.md
```

These directories contain design documents rather than implemented Rust packages in the inspected inventory.

The Investment architecture must respect their proposed responsibilities.

### 1.3 Verified existing implementation behaviour

I inspected selected source portions of the existing investment-related implementations.

### `domains/finance/src/investment_monitoring.rs`

The existing service already supports:

* Investment portfolio records.

* Investment holding records.

* Portfolio performance history.

* Holding price updates.

* Exact monetary valuation using `Money`.

* Gain and return percentage calculations.

* Book-scoped storage.

* Paginated performance history.

However, the existing implementation documents only four supported risk tolerances: `conservative`, `moderate`, `aggressive` and `very_aggressive`.

Its performance measurement is primarily based on current holding values compared with their costs. This is insufficient for comprehensive investment performance measurement involving contributions, withdrawals, distributions, fees, foreign exchange movements and historical cash flows.

This module should become a principal migration source for the Investment crate.

### `calculations/advisory/src/portfolios.rs`

The inspected source documents several inherited limitations.

| Existing behaviour                                   | Required improvement                         |
| ---------------------------------------------------- | -------------------------------------------- |
| Fund return fixed at 8%                              | Calculate from actual investment performance |
| Tracking error fixed at 2%                           | Calculate from benchmark-relative returns    |
| Portfolio volatility assumes independent investments | Use appropriate covariance models            |
| Holding weights rounded before aggregation           | Preserve precision until presentation        |
| Six fixed interest-rate buckets                      | Configurable maturity and repricing buckets  |
| Duration gap fixed at 1.5                            | Calculate from actual exposures              |
| Earnings-at-risk uses a fixed 10% assumption         | Evidence-based risk calculations             |

### `calculations/capital_valuation/src/risk_return.rs`

The source documents:

| Existing behaviour                                      | Required improvement                    |
| ------------------------------------------------------- | --------------------------------------- |
| Portfolio risk multiplied by a fixed 0.8 factor         | Actual portfolio risk methodology       |
| Efficient frontier contains four hardcoded points       | Real constrained portfolio optimisation |
| Information ratio uses a constant denominator of 0.1    | Actual tracking error                   |
| Undefined divisions return zero                         | Explicit undefined-result handling      |
| Sortino calculation uses inherited downside assumptions | Validated downside-risk methodology     |

General mathematical corrections belong in the appropriate shared calculation foundations, not duplicated inside Investment.

### `domains/assets/src/investment_property.rs`

The existing implementation uses exact `Money`, but documents several inherited accounting and measurement assumptions.

| Existing behaviour                                 | Required improvement                     |
| -------------------------------------------------- | ---------------------------------------- |
| Additions and disposals always zero                | Actual asset movements                   |
| Fair-value changes presented entirely in OCI       | Correct applicable accounting treatment  |
| Opening accumulated depreciation assumes two years | Actual depreciation history              |
| Disposal proceeds assumed at 1.1 times cost        | Actual disposal consideration            |
| Fair-value hierarchy determined by monetary size   | Classification based on valuation inputs |
| Operating expenses assumed at 30% of rent          | Actual expenses                          |

These weaknesses must be corrected in Assets, Accounting and Valuation. Moving investment property management into Investment would create unnecessary duplication.

### `domains/equity/src/initial_investment.rs`

This module already supports initial project investment records, installation costs, working capital requirements, residual value and capital allowance calculations.

Investment should consolidate the project-investment lifecycle where appropriate, while preserving financial equity treatment and taxation in their respective domains.

### 2\. Fundamental investment architecture

Conceptual collaboration through application orchestration, not direct domain-to-domain dependencies.

Investment must answer:

* Where has capital been invested?

* What investment positions currently exist?

* How much capital has been committed and deployed?

* What income have investments generated?

* What is the current portfolio value?

* How have investments performed historically?

* What risks and exposures exist?

* Are investments compliant with their mandates?

* How should capital be allocated under a defined strategy?

* What investment opportunities are being evaluated?

* What investment commitments remain outstanding?

* What returns have been realised or remain unrealised?

### 3\. Domain ownership boundaries

| Component             | Authoritative responsibility                                                    |
| --------------------- | ------------------------------------------------------------------------------- |
| Investment            | Portfolios, investment positions, strategies, mandates and investment lifecycle |
| Ownership             | Legal title, beneficial interests and ownership rights                          |
| Assets                | Asset registers, asset lifecycle and asset measurement                          |
| Liabilities           | Obligations and liability measurement                                           |
| Equity                | Financial equity, capital and reserves                                          |
| Financial Instruments | Instrument definitions and contractual characteristics                          |
| Contracts             | Agreements, contractual rights and obligations                                  |
| Market Data           | Prices, rates, indices and market observations                                  |
| Valuation             | Valuation methods and economic measurement                                      |
| Financial Mathematics | General financial calculations                                                  |
| Statistics            | Statistical and probabilistic methods                                           |
| Actuarial             | Mortality, survival, pension and insurance mathematics                          |
| Risk                  | General risk models and risk assessment                                         |
| Treasury              | Liquidity, funding, cash and treasury operations                                |
| Tax                   | Taxation and capital gains calculations                                         |
| Accounting            | Financial recognition, classification and reporting treatment                   |
| Ledger Core           | Authoritative financial transactions                                            |
| Economic Events       | Canonical economic event definitions                                            |
| Security              | Authorisation and security enforcement                                          |
| Intelligence          | Cross-domain reasoning and explainable insights                                 |
| Synchronisation       | Replication and distributed coordination                                        |

### 3.1 Investment must not duplicate

Investment must not implement another:

* General ledger or accounting engine.

* Financial instrument registry.

* Legal ownership register.

* Market data collection infrastructure.

* General valuation engine.

* Actuarial or statistical engine.

* General mathematical optimisation library.

* Payment processing network.

* Cryptocurrency wallet or custody infrastructure.

* Securities exchange or brokerage.

* Taxation engine.

* Authentication and authorisation system.

* Database or distributed consensus system.

Investment positions shall represent the investment-domain perspective of underlying resources, not duplicate their authoritative asset or ownership records.

### 4\. Universal investment coverage

| Investment category      | Examples                                      |
| ------------------------ | --------------------------------------------- |
| Cash equivalents         | Money market investments                      |
| Fixed income             | Bonds, treasury bills and notes               |
| Equity                   | Public and private company shares             |
| Collective investments   | Mutual funds, ETFs and unit trusts            |
| Real estate              | Property and property funds                   |
| Infrastructure           | Roads, energy and telecommunications          |
| Commodities              | Agricultural and mineral investments          |
| Private equity           | Private company interests                     |
| Venture capital          | Early-stage investments                       |
| Private credit           | Direct lending investments                    |
| Derivatives              | Futures, options and swaps                    |
| Digital assets           | Applicable digital investment instruments     |
| Intellectual property    | Royalty-generating interests                  |
| Agricultural investments | Farming and agricultural enterprises          |
| Natural resources        | Resource-related investments                  |
| Retirement investments   | Pension investment portfolios                 |
| Insurance investments    | Insurance reserve portfolios                  |
| Endowments               | Foundation investment portfolios              |
| Sovereign investments    | Sovereign wealth funds                        |
| Development investments  | Public and international development projects |
| Capital projects         | Equipment, factories and business expansion   |
| Sustainable investments  | Environmental and social investment mandates  |
| Alternative investments  | Extensible investment categories              |

Introducing a new investment category must not require rewriting the entire Investment crate.

### 5\. Comprehensive proposed directory structure

```text
rust/crates/domains/investment/
├── Cargo.toml
├── README.md
├── INVESTMENT-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── identifiers.rs
│   │   ├── investment.rs
│   │   ├── investment_scope.rs
│   │   ├── investment_quantity.rs
│   │   ├── investment_state.rs
│   │   ├── investment_context.rs
│   │   ├── investment_reference.rs
│   │   ├── invariants.rs
│   │   └── errors.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── taxonomy.rs
│   │   ├── asset_class.rs
│   │   ├── investment_category.rs
│   │   ├── investment_purpose.rs
│   │   ├── investment_horizon.rs
│   │   ├── liquidity_category.rs
│   │   ├── geographic_classification.rs
│   │   ├── sector_classification.rs
│   │   └── custom_classification.rs
│   │
│   ├── portfolios/
│   │   ├── mod.rs
│   │   ├── portfolio.rs
│   │   ├── portfolio_register.rs
│   │   ├── portfolio_creation.rs
│   │   ├── portfolio_hierarchy.rs
│   │   ├── subportfolio.rs
│   │   ├── portfolio_group.rs
│   │   ├── portfolio_currency.rs
│   │   ├── portfolio_status.rs
│   │   ├── portfolio_closure.rs
│   │   ├── portfolio_snapshot.rs
│   │   └── portfolio_consolidation.rs
│   │
│   ├── positions/
│   │   ├── mod.rs
│   │   ├── position.rs
│   │   ├── position_register.rs
│   │   ├── position_quantity.rs
│   │   ├── long_position.rs
│   │   ├── short_position.rs
│   │   ├── open_position.rs
│   │   ├── closed_position.rs
│   │   ├── restricted_position.rs
│   │   ├── pledged_position.rs
│   │   ├── available_quantity.rs
│   │   ├── unsettled_position.rs
│   │   ├── position_movements.rs
│   │   └── position_reconciliation.rs
│   │
│   ├── lots/
│   │   ├── mod.rs
│   │   ├── acquisition_lot.rs
│   │   ├── lot_identity.rs
│   │   ├── lot_quantity.rs
│   │   ├── lot_cost_reference.rs
│   │   ├── lot_selection.rs
│   │   ├── specific_identification.rs
│   │   ├── fifo_policy.rs
│   │   ├── weighted_average_policy.rs
│   │   ├── jurisdiction_policy.rs
│   │   ├── partial_disposal.rs
│   │   ├── lot_adjustment.rs
│   │   └── lot_history.rs
│   │
│   ├── transactions/
│   │   ├── mod.rs
│   │   ├── investment_transaction.rs
│   │   ├── acquisition.rs
│   │   ├── disposal.rs
│   │   ├── subscription.rs
│   │   ├── redemption.rs
│   │   ├── contribution.rs
│   │   ├── withdrawal.rs
│   │   ├── portfolio_transfer.rs
│   │   ├── in_kind_transfer.rs
│   │   ├── reinvestment.rs
│   │   ├── exchange.rs
│   │   ├── transaction_confirmation.rs
│   │   ├── transaction_correction.rs
│   │   └── transaction_history.rs
│   │
│   ├── execution_records/
│   │   ├── mod.rs
│   │   ├── order_reference.rs
│   │   ├── execution_reference.rs
│   │   ├── broker_reference.rs
│   │   ├── trade_confirmation.rs
│   │   ├── partial_execution.rs
│   │   ├── execution_allocation.rs
│   │   ├── execution_cost.rs
│   │   └── execution_reconciliation.rs
│   │
│   ├── settlement/
│   │   ├── mod.rs
│   │   ├── settlement_reference.rs
│   │   ├── trade_date.rs
│   │   ├── settlement_date.rs
│   │   ├── pending_settlement.rs
│   │   ├── partial_settlement.rs
│   │   ├── settlement_failure.rs
│   │   ├── settlement_confirmation.rs
│   │   └── settlement_reconciliation.rs
│   │
│   ├── instruments/
│   │   ├── mod.rs
│   │   ├── instrument_reference.rs
│   │   ├── equity_position.rs
│   │   ├── fixed_income_position.rs
│   │   ├── fund_position.rs
│   │   ├── derivative_position.rs
│   │   ├── commodity_position.rs
│   │   ├── property_position.rs
│   │   ├── private_investment_position.rs
│   │   ├── digital_asset_position.rs
│   │   └── custom_position.rs
│   │
│   ├── fixed_income/
│   │   ├── mod.rs
│   │   ├── bond_investment.rs
│   │   ├── treasury_bill_investment.rs
│   │   ├── coupon_entitlement.rs
│   │   ├── coupon_receipt.rs
│   │   ├── accrued_interest_reference.rs
│   │   ├── maturity_tracking.rs
│   │   ├── principal_recovery.rs
│   │   ├── callable_investment.rs
│   │   ├── convertible_investment.rs
│   │   └── yield_result_reference.rs
│   │
│   ├── equity_investments/
│   │   ├── mod.rs
│   │   ├── listed_equity.rs
│   │   ├── private_equity.rs
│   │   ├── shareholder_interest_reference.rs
│   │   ├── dividend_entitlement_reference.rs
│   │   ├── dividend_receipt.rs
│   │   ├── corporate_action_application.rs
│   │   └── equity_exit.rs
│   │
│   ├── collective_investments/
│   │   ├── mod.rs
│   │   ├── fund_reference.rs
│   │   ├── mutual_fund_position.rs
│   │   ├── exchange_traded_fund.rs
│   │   ├── unit_trust_position.rs
│   │   ├── fund_subscription.rs
│   │   ├── fund_redemption.rs
│   │   ├── fund_distribution.rs
│   │   ├── fund_lookthrough.rs
│   │   └── underlying_exposure.rs
│   │
│   ├── private_markets/
│   │   ├── mod.rs
│   │   ├── private_equity.rs
│   │   ├── venture_capital.rs
│   │   ├── private_credit.rs
│   │   ├── infrastructure.rs
│   │   ├── commitment.rs
│   │   ├── capital_call.rs
│   │   ├── unfunded_commitment.rs
│   │   ├── investment_round.rs
│   │   ├── follow_on_investment.rs
│   │   ├── distribution.rs
│   │   ├── exit.rs
│   │   └── investment_realization.rs
│   │
│   ├── real_assets/
│   │   ├── mod.rs
│   │   ├── property_investment.rs
│   │   ├── agricultural_investment.rs
│   │   ├── infrastructure_investment.rs
│   │   ├── natural_resource_investment.rs
│   │   ├── commodity_investment.rs
│   │   ├── asset_reference.rs
│   │   ├── operating_income_reference.rs
│   │   └── investment_yield.rs
│   │
│   ├── derivatives/
│   │   ├── mod.rs
│   │   ├── derivative_reference.rs
│   │   ├── option_position.rs
│   │   ├── futures_position.rs
│   │   ├── forward_position.rs
│   │   ├── swap_position.rs
│   │   ├── notional_exposure.rs
│   │   ├── premium_reference.rs
│   │   ├── margin_reference.rs
│   │   ├── collateral_reference.rs
│   │   ├── exercise_event.rs
│   │   ├── expiry_event.rs
│   │   └── derivative_settlement.rs
│   │
│   ├── capital_projects/
│   │   ├── mod.rs
│   │   ├── project_investment.rs
│   │   ├── project_register.rs
│   │   ├── initial_outlay.rs
│   │   ├── installation_cost_reference.rs
│   │   ├── working_capital_reference.rs
│   │   ├── project_cash_flows.rs
│   │   ├── residual_value_reference.rs
│   │   ├── project_commitment.rs
│   │   ├── capital_deployment.rs
│   │   ├── project_monitoring.rs
│   │   ├── benefits_realization.rs
│   │   ├── project_completion.rs
│   │   └── project_exit.rs
│   │
│   ├── income/
│   │   ├── mod.rs
│   │   ├── investment_income.rs
│   │   ├── dividend_income.rs
│   │   ├── interest_income.rs
│   │   ├── rental_income_reference.rs
│   │   ├── royalty_income_reference.rs
│   │   ├── fund_distributions.rs
│   │   ├── capital_distributions.rs
│   │   ├── income_receivable_reference.rs
│   │   ├── income_receipt.rs
│   │   ├── reinvested_income.rs
│   │   └── income_reconciliation.rs
│   │
│   ├── costs/
│   │   ├── mod.rs
│   │   ├── acquisition_cost.rs
│   │   ├── disposal_cost.rs
│   │   ├── brokerage_fee.rs
│   │   ├── management_fee.rs
│   │   ├── performance_fee.rs
│   │   ├── custody_fee.rs
│   │   ├── transaction_cost.rs
│   │   ├── financing_cost_reference.rs
│   │   ├── tax_cost_reference.rs
│   │   └── cost_reconciliation.rs
│   │
│   ├── measurement/
│   │   ├── mod.rs
│   │   ├── position_measurement.rs
│   │   ├── market_value_reference.rs
│   │   ├── fair_value_reference.rs
│   │   ├── carrying_amount_reference.rs
│   │   ├── amortized_cost_reference.rs
│   │   ├── valuation_result.rs
│   │   ├── valuation_snapshot.rs
│   │   ├── stale_valuation.rs
│   │   ├── unavailable_valuation.rs
│   │   ├── measurement_currency.rs
│   │   └── measurement_reconciliation.rs
│   │
│   ├── performance/
│   │   ├── mod.rs
│   │   ├── performance_record.rs
│   │   ├── performance_period.rs
│   │   ├── performance_cash_flows.rs
│   │   ├── performance_method.rs
│   │   │
│   │   ├── returns/
│   │   │   ├── mod.rs
│   │   │   ├── absolute_return.rs
│   │   │   ├── total_return.rs
│   │   │   ├── realized_return.rs
│   │   │   ├── unrealized_return.rs
│   │   │   ├── income_return.rs
│   │   │   ├── capital_return.rs
│   │   │   ├── time_weighted_return.rs
│   │   │   ├── money_weighted_return.rs
│   │   │   ├── annualized_return.rs
│   │   │   ├── cumulative_return.rs
│   │   │   ├── gross_return.rs
│   │   │   ├── net_return.rs
│   │   │   └── inflation_adjusted_return.rs
│   │   │
│   │   ├── risk_adjusted/
│   │   │   ├── mod.rs
│   │   │   ├── sharpe_result.rs
│   │   │   ├── sortino_result.rs
│   │   │   ├── treynor_result.rs
│   │   │   ├── information_ratio_result.rs
│   │   │   ├── alpha_result.rs
│   │   │   └── drawdown_result.rs
│   │   │
│   │   ├── attribution/
│   │   │   ├── mod.rs
│   │   │   ├── allocation_effect.rs
│   │   │   ├── selection_effect.rs
│   │   │   ├── interaction_effect.rs
│   │   │   ├── currency_effect.rs
│   │   │   ├── income_effect.rs
│   │   │   ├── fee_effect.rs
│   │   │   └── attribution_reconciliation.rs
│   │   │
│   │   └── history/
│   │       ├── mod.rs
│   │       ├── performance_snapshot.rs
│   │       ├── performance_series.rs
│   │       ├── rolling_performance.rs
│   │       └── performance_reconstruction.rs
│   │
│   ├── benchmarks/
│   │   ├── mod.rs
│   │   ├── benchmark_reference.rs
│   │   ├── benchmark_assignment.rs
│   │   ├── composite_benchmark.rs
│   │   ├── benchmark_currency.rs
│   │   ├── benchmark_return.rs
│   │   ├── excess_return.rs
│   │   ├── tracking_difference.rs
│   │   ├── tracking_error_reference.rs
│   │   └── benchmark_history.rs
│   │
│   ├── allocation/
│   │   ├── mod.rs
│   │   ├── allocation_model.rs
│   │   ├── target_allocation.rs
│   │   ├── actual_allocation.rs
│   │   ├── strategic_allocation.rs
│   │   ├── tactical_allocation.rs
│   │   ├── dynamic_allocation.rs
│   │   ├── asset_class_allocation.rs
│   │   ├── sector_allocation.rs
│   │   ├── geographic_allocation.rs
│   │   ├── currency_allocation.rs
│   │   ├── allocation_drift.rs
│   │   └── allocation_constraints.rs
│   │
│   ├── optimization/
│   │   ├── mod.rs
│   │   ├── optimization_request.rs
│   │   ├── investment_objective.rs
│   │   ├── optimization_constraints.rs
│   │   ├── expected_return_inputs.rs
│   │   ├── covariance_inputs.rs
│   │   ├── mean_variance_problem.rs
│   │   ├── efficient_frontier_request.rs
│   │   ├── minimum_variance_problem.rs
│   │   ├── maximum_sharpe_problem.rs
│   │   ├── risk_parity_problem.rs
│   │   ├── liability_matching_problem.rs
│   │   ├── transaction_cost_constraints.rs
│   │   ├── optimization_result.rs
│   │   └── feasibility_validation.rs
│   │
│   ├── rebalancing/
│   │   ├── mod.rs
│   │   ├── rebalancing_policy.rs
│   │   ├── scheduled_rebalancing.rs
│   │   ├── threshold_rebalancing.rs
│   │   ├── cash_flow_rebalancing.rs
│   │   ├── rebalancing_proposal.rs
│   │   ├── turnover_constraints.rs
│   │   ├── cost_impact.rs
│   │   ├── tax_impact_reference.rs
│   │   ├── approval_reference.rs
│   │   └── rebalancing_confirmation.rs
│   │
│   ├── strategies/
│   │   ├── mod.rs
│   │   ├── strategy_definition.rs
│   │   ├── strategy_objective.rs
│   │   ├── strategy_version.rs
│   │   ├── passive_strategy.rs
│   │   ├── active_strategy.rs
│   │   ├── income_strategy.rs
│   │   ├── growth_strategy.rs
│   │   ├── value_strategy.rs
│   │   ├── capital_preservation.rs
│   │   ├── liability_driven_strategy.rs
│   │   ├── sustainable_strategy.rs
│   │   ├── custom_strategy.rs
│   │   └── strategy_evaluation.rs
│   │
│   ├── mandates/
│   │   ├── mod.rs
│   │   ├── investment_mandate.rs
│   │   ├── mandate_reference.rs
│   │   ├── permitted_investments.rs
│   │   ├── prohibited_investments.rs
│   │   ├── investment_limits.rs
│   │   ├── concentration_limits.rs
│   │   ├── leverage_limits.rs
│   │   ├── liquidity_requirements.rs
│   │   ├── geographic_restrictions.rs
│   │   ├── currency_restrictions.rs
│   │   ├── mandate_validation.rs
│   │   ├── mandate_breach.rs
│   │   └── mandate_history.rs
│   │
│   ├── appraisal/
│   │   ├── mod.rs
│   │   ├── investment_opportunity.rs
│   │   ├── appraisal_request.rs
│   │   ├── expected_cash_flows.rs
│   │   ├── discount_rate_reference.rs
│   │   ├── net_present_value_result.rs
│   │   ├── internal_rate_of_return_result.rs
│   │   ├── modified_irr_result.rs
│   │   ├── payback_result.rs
│   │   ├── profitability_index_result.rs
│   │   ├── economic_value_result.rs
│   │   ├── opportunity_comparison.rs
│   │   ├── investment_decision.rs
│   │   └── post_investment_review.rs
│   │
│   ├── capital_allocation/
│   │   ├── mod.rs
│   │   ├── capital_budget_reference.rs
│   │   ├── available_capital.rs
│   │   ├── capital_commitment.rs
│   │   ├── investment_prioritization.rs
│   │   ├── capital_rationing_problem.rs
│   │   ├── competing_projects.rs
│   │   ├── allocation_decision.rs
│   │   └── deployment_monitoring.rs
│   │
│   ├── exposure/
│   │   ├── mod.rs
│   │   ├── exposure_snapshot.rs
│   │   ├── gross_exposure.rs
│   │   ├── net_exposure.rs
│   │   ├── issuer_exposure.rs
│   │   ├── counterparty_exposure.rs
│   │   ├── currency_exposure.rs
│   │   ├── geographic_exposure.rs
│   │   ├── sector_exposure.rs
│   │   ├── interest_rate_exposure.rs
│   │   ├── commodity_exposure.rs
│   │   ├── leverage_exposure.rs
│   │   ├── factor_exposure_reference.rs
│   │   └── lookthrough_exposure.rs
│   │
│   ├── risk_integration/
│   │   ├── mod.rs
│   │   ├── investment_risk_profile.rs
│   │   ├── risk_tolerance_reference.rs
│   │   ├── risk_capacity_reference.rs
│   │   ├── risk_budget.rs
│   │   ├── volatility_result.rs
│   │   ├── value_at_risk_result.rs
│   │   ├── expected_shortfall_result.rs
│   │   ├── credit_risk_result.rs
│   │   ├── liquidity_risk_result.rs
│   │   ├── concentration_risk_result.rs
│   │   ├── stress_test_result.rs
│   │   ├── risk_limit_monitoring.rs
│   │   └── risk_breach.rs
│   │
│   ├── scenarios/
│   │   ├── mod.rs
│   │   ├── scenario_definition.rs
│   │   ├── scenario_inputs.rs
│   │   ├── market_shock.rs
│   │   ├── interest_rate_shock.rs
│   │   ├── currency_shock.rs
│   │   ├── inflation_shock.rs
│   │   ├── liquidity_shock.rs
│   │   ├── recession_scenario.rs
│   │   ├── historical_scenario.rs
│   │   ├── simulation_request.rs
│   │   ├── scenario_result.rs
│   │   └── scenario_comparison.rs
│   │
│   ├── liquidity/
│   │   ├── mod.rs
│   │   ├── liquidity_profile.rs
│   │   ├── investment_lockup.rs
│   │   ├── redemption_window.rs
│   │   ├── liquidation_horizon.rs
│   │   ├── expected_cash_inflows.rs
│   │   ├── expected_cash_outflows.rs
│   │   ├── liquidity_gap.rs
│   │   └── liquidity_constraints.rs
│   │
│   ├── maturity/
│   │   ├── mod.rs
│   │   ├── maturity_profile.rs
│   │   ├── maturity_schedule.rs
│   │   ├── maturity_ladder.rs
│   │   ├── reinvestment_opportunity.rs
│   │   └── maturity_monitoring.rs
│   │
│   ├── corporate_actions/
│   │   ├── mod.rs
│   │   ├── corporate_action_reference.rs
│   │   ├── dividend_application.rs
│   │   ├── share_split_application.rs
│   │   ├── reverse_split_application.rs
│   │   ├── rights_issue_application.rs
│   │   ├── bonus_issue_application.rs
│   │   ├── merger_application.rs
│   │   ├── spin_off_application.rs
│   │   ├── redemption_application.rs
│   │   ├── conversion_application.rs
│   │   └── corporate_action_reconciliation.rs
│   │
│   ├── custody/
│   │   ├── mod.rs
│   │   ├── custodian_reference.rs
│   │   ├── custody_account_reference.rs
│   │   ├── external_holding_reference.rs
│   │   ├── custody_statement.rs
│   │   ├── custody_position_comparison.rs
│   │   └── custody_reconciliation.rs
│   │
│   ├── funds/
│   │   ├── mod.rs
│   │   ├── fund_portfolio.rs
│   │   ├── fund_mandate.rs
│   │   ├── fund_asset_inputs.rs
│   │   ├── fund_liability_inputs.rs
│   │   ├── net_asset_value.rs
│   │   ├── unit_count_reference.rs
│   │   ├── nav_per_unit.rs
│   │   ├── subscription_allocation.rs
│   │   ├── redemption_allocation.rs
│   │   ├── fund_expense_inputs.rs
│   │   ├── fund_performance.rs
│   │   └── fund_reconciliation.rs
│   │
│   ├── institutional/
│   │   ├── mod.rs
│   │   │
│   │   ├── pension/
│   │   │   ├── mod.rs
│   │   │   ├── pension_portfolio.rs
│   │   │   ├── liability_profile_reference.rs
│   │   │   ├── actuarial_result_reference.rs
│   │   │   ├── asset_liability_matching.rs
│   │   │   ├── funding_position_inputs.rs
│   │   │   └── pension_investment_monitoring.rs
│   │   │
│   │   ├── insurance/
│   │   │   ├── mod.rs
│   │   │   ├── insurance_portfolio.rs
│   │   │   ├── reserve_reference.rs
│   │   │   ├── claims_cash_flow_reference.rs
│   │   │   ├── asset_liability_matching.rs
│   │   │   └── insurance_investment_monitoring.rs
│   │   │
│   │   ├── endowments/
│   │   │   ├── mod.rs
│   │   │   ├── endowment_portfolio.rs
│   │   │   ├── restricted_capital_reference.rs
│   │   │   ├── spending_policy_reference.rs
│   │   │   ├── capital_preservation.rs
│   │   │   └── intergenerational_monitoring.rs
│   │   │
│   │   └── sovereign/
│   │       ├── mod.rs
│   │       ├── sovereign_portfolio.rs
│   │       ├── stabilization_portfolio.rs
│   │       ├── future_generations_portfolio.rs
│   │       ├── development_portfolio.rs
│   │       └── sovereign_investment_monitoring.rs
│   │
│   ├── personal/
│   │   ├── mod.rs
│   │   ├── personal_portfolio.rs
│   │   ├── investment_goal.rs
│   │   ├── recurring_investment_plan.rs
│   │   ├── retirement_investment_goal.rs
│   │   ├── education_investment_goal.rs
│   │   ├── goal_progress.rs
│   │   └── investment_projection.rs
│   │
│   ├── household/
│   │   ├── mod.rs
│   │   ├── household_portfolio.rs
│   │   ├── shared_investment.rs
│   │   ├── ownership_reference.rs
│   │   └── household_investment_goals.rs
│   │
│   ├── community/
│   │   ├── mod.rs
│   │   ├── community_portfolio.rs
│   │   ├── pooled_investment.rs
│   │   ├── member_interest_reference.rs
│   │   ├── contribution_reference.rs
│   │   └── community_investment_monitoring.rs
│   │
│   ├── sustainability/
│   │   ├── mod.rs
│   │   ├── sustainability_mandate.rs
│   │   ├── exclusion_policy.rs
│   │   ├── sustainability_data_reference.rs
│   │   ├── impact_measurement_reference.rs
│   │   ├── sustainability_exposure.rs
│   │   └── sustainability_monitoring.rs
│   │
│   ├── due_diligence/
│   │   ├── mod.rs
│   │   ├── investment_review.rs
│   │   ├── issuer_evidence.rs
│   │   ├── instrument_evidence.rs
│   │   ├── financial_review_reference.rs
│   │   ├── legal_review_reference.rs
│   │   ├── risk_review_reference.rs
│   │   ├── approval_reference.rs
│   │   └── due_diligence_status.rs
│   │
│   ├── monitoring/
│   │   ├── mod.rs
│   │   ├── investment_monitor.rs
│   │   ├── price_change.rs
│   │   ├── performance_change.rs
│   │   ├── allocation_drift.rs
│   │   ├── concentration_breach.rs
│   │   ├── mandate_breach.rs
│   │   ├── maturity_notification.rs
│   │   ├── stale_data_detection.rs
│   │   ├── missing_valuation.rs
│   │   └── monitoring_event.rs
│   │
│   ├── policies/
│   │   ├── mod.rs
│   │   ├── investment_policy.rs
│   │   ├── policy_resolution.rs
│   │   ├── valuation_policy_reference.rs
│   │   ├── performance_policy.rs
│   │   ├── allocation_policy.rs
│   │   ├── disposal_policy.rs
│   │   ├── jurisdiction_profile.rs
│   │   └── policy_version.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── state_machine.rs
│   │   ├── opportunity.rs
│   │   ├── appraisal.rs
│   │   ├── approval.rs
│   │   ├── commitment.rs
│   │   ├── acquisition.rs
│   │   ├── active_investment.rs
│   │   ├── monitoring.rs
│   │   ├── impairment_indicator.rs
│   │   ├── disposal.rs
│   │   ├── realization.rs
│   │   └── closure.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── investment_event.rs
│   │   ├── acquisition_event.rs
│   │   ├── disposal_event.rs
│   │   ├── contribution_event.rs
│   │   ├── distribution_event.rs
│   │   ├── valuation_event.rs
│   │   ├── corporate_action_event.rs
│   │   ├── settlement_event.rs
│   │   ├── commitment_event.rs
│   │   └── mandate_breach_event.rs
│   │
│   ├── financial_effects/
│   │   ├── mod.rs
│   │   ├── effect_proposal.rs
│   │   ├── acquisition_effect.rs
│   │   ├── disposal_effect.rs
│   │   ├── income_effect.rs
│   │   ├── fee_effect.rs
│   │   ├── valuation_effect.rs
│   │   ├── impairment_indicator.rs
│   │   ├── foreign_exchange_effect.rs
│   │   ├── settlement_effect.rs
│   │   └── posting_reference.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_time.rs
│   │   ├── recorded_time.rs
│   │   ├── observation_time.rs
│   │   ├── as_of_position.rs
│   │   ├── as_of_portfolio.rs
│   │   ├── historical_reconstruction.rs
│   │   ├── backdated_transaction.rs
│   │   └── temporal_consistency.rs
│   │
│   ├── continuous_processing/
│   │   ├── mod.rs
│   │   ├── incremental_positions.rs
│   │   ├── incremental_portfolio_value.rs
│   │   ├── incremental_performance.rs
│   │   ├── incremental_exposure.rs
│   │   ├── incremental_allocation.rs
│   │   ├── market_observation_application.rs
│   │   ├── processing_watermark.rs
│   │   └── projection_recovery.rs
│   │
│   ├── queries/
│   │   ├── mod.rs
│   │   ├── portfolio_query.rs
│   │   ├── position_query.rs
│   │   ├── transaction_query.rs
│   │   ├── performance_query.rs
│   │   ├── income_query.rs
│   │   ├── allocation_query.rs
│   │   ├── exposure_query.rs
│   │   ├── commitment_query.rs
│   │   ├── historical_query.rs
│   │   ├── filters.rs
│   │   └── pagination.rs
│   │
│   ├── disclosures/
│   │   ├── mod.rs
│   │   ├── portfolio_summary.rs
│   │   ├── investment_movements.rs
│   │   ├── investment_income.rs
│   │   ├── investment_performance.rs
│   │   ├── realized_gain_inputs.rs
│   │   ├── unrealized_gain_inputs.rs
│   │   ├── fair_value_inputs.rs
│   │   ├── risk_exposure_inputs.rs
│   │   ├── commitments_inputs.rs
│   │   └── restricted_investment_inputs.rs
│   │
│   ├── reconciliation/
│   │   ├── mod.rs
│   │   ├── position_reconciliation.rs
│   │   ├── ownership_reconciliation.rs
│   │   ├── asset_reconciliation.rs
│   │   ├── custody_reconciliation.rs
│   │   ├── settlement_reconciliation.rs
│   │   ├── income_reconciliation.rs
│   │   ├── performance_reconciliation.rs
│   │   ├── valuation_reconciliation.rs
│   │   ├── ledger_reference_reconciliation.rs
│   │   └── discrepancy_resolution.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── investment_evidence.rs
│   │   ├── transaction_evidence.rs
│   │   ├── market_data_reference.rs
│   │   ├── valuation_evidence.rs
│   │   ├── ownership_evidence.rs
│   │   ├── custody_evidence.rs
│   │   ├── approval_evidence.rs
│   │   └── provenance.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── investment_repository.rs
│   │   ├── instrument_provider.rs
│   │   ├── ownership_provider.rs
│   │   ├── asset_provider.rs
│   │   ├── market_data_provider.rs
│   │   ├── valuation_provider.rs
│   │   ├── financial_math_provider.rs
│   │   ├── statistics_provider.rs
│   │   ├── optimization_provider.rs
│   │   ├── actuarial_provider.rs
│   │   ├── risk_provider.rs
│   │   ├── liability_provider.rs
│   │   ├── currency_provider.rs
│   │   ├── tax_result_provider.rs
│   │   ├── policy_provider.rs
│   │   ├── evidence_provider.rs
│   │   ├── posting_confirmation.rs
│   │   └── transaction_context.rs
│   │
│   ├── consistency/
│   │   ├── mod.rs
│   │   ├── operation_identity.rs
│   │   ├── version_preconditions.rs
│   │   ├── quantity_reservation.rs
│   │   ├── idempotency_context.rs
│   │   ├── conflict_detection.rs
│   │   └── invariant_validation.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── cached_portfolio.rs
│   │   ├── cached_market_observations.rs
│   │   ├── provisional_transaction.rs
│   │   ├── pending_confirmation.rs
│   │   ├── stale_valuation_policy.rs
│   │   ├── offline_performance.rs
│   │   └── conflict_resolution_rules.rs
│   │
│   ├── migration/
│   │   ├── mod.rs
│   │   ├── legacy_investment_monitoring.rs
│   │   ├── legacy_portfolios.rs
│   │   ├── legacy_holdings.rs
│   │   ├── legacy_performance.rs
│   │   ├── legacy_initial_investment.rs
│   │   ├── external_portfolio_import.rs
│   │   ├── historical_transaction_import.rs
│   │   ├── opening_position_import.rs
│   │   ├── precision_conversion.rs
│   │   ├── duplicate_resolution.rs
│   │   └── migration_validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_requests.rs
│   │   ├── legacy_responses.rs
│   │   ├── legacy_exports.rs
│   │   └── deprecation_policy.rs
│   │
│   ├── verification/
│   │   ├── mod.rs
│   │   ├── portfolio_verification.rs
│   │   ├── position_verification.rs
│   │   ├── transaction_verification.rs
│   │   ├── performance_verification.rs
│   │   ├── allocation_verification.rs
│   │   ├── historical_verification.rs
│   │   └── reproducibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── portfolio_diagnostics.rs
│       ├── performance_diagnostics.rs
│       ├── consistency_report.rs
│       ├── data_quality_report.rs
│       └── processing_diagnostics.rs
│
├── tests/
│   ├── foundation/
│   ├── portfolios/
│   ├── positions/
│   ├── lots/
│   ├── transactions/
│   ├── settlement/
│   ├── fixed_income/
│   ├── equity_investments/
│   ├── collective_investments/
│   ├── private_markets/
│   ├── real_assets/
│   ├── derivatives/
│   ├── capital_projects/
│   ├── performance/
│   ├── attribution/
│   ├── benchmarks/
│   ├── allocation/
│   ├── optimization/
│   ├── rebalancing/
│   ├── mandates/
│   ├── appraisal/
│   ├── exposure/
│   ├── risk_integration/
│   ├── scenarios/
│   ├── institutional/
│   ├── actuarial_integration/
│   ├── ownership_integration/
│   ├── accounting_conformance/
│   ├── ledger_integration/
│   ├── temporal/
│   ├── concurrency/
│   ├── offline/
│   ├── security/
│   ├── recovery/
│   ├── migration/
│   ├── property_tests/
│   └── regression/
│
├── benches/
│   ├── large_portfolio.rs
│   ├── position_processing.rs
│   ├── market_update_processing.rs
│   ├── performance_calculation.rs
│   ├── exposure_aggregation.rs
│   ├── historical_queries.rs
│   ├── portfolio_optimization.rs
│   └── reconciliation.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── DOMAIN_BOUNDARIES.md
    ├── INVESTMENT_MODEL.md
    ├── PORTFOLIO_MODEL.md
    ├── POSITION_MODEL.md
    ├── INVESTMENT_PRECISION.md
    ├── INVESTMENT_TRANSACTIONS.md
    ├── SETTLEMENT.md
    ├── INVESTMENT_LOTS.md
    ├── INVESTMENT_INCOME.md
    ├── INVESTMENT_MEASUREMENT.md
    ├── PERFORMANCE.md
    ├── PERFORMANCE_ATTRIBUTION.md
    ├── BENCHMARKS.md
    ├── CAPITAL_ALLOCATION.md
    ├── PORTFOLIO_OPTIMIZATION.md
    ├── REBALANCING.md
    ├── INVESTMENT_STRATEGIES.md
    ├── INVESTMENT_MANDATES.md
    ├── INVESTMENT_APPRAISAL.md
    ├── INVESTMENT_RISK.md
    ├── SCENARIO_ANALYSIS.md
    ├── FUND_MANAGEMENT.md
    ├── PRIVATE_MARKETS.md
    ├── INSTITUTIONAL_INVESTMENT.md
    ├── ACTUARIAL_INTEGRATION.md
    ├── MARKET_DATA_INTEGRATION.md
    ├── VALUATION_INTEGRATION.md
    ├── OWNERSHIP_INTEGRATION.md
    ├── ACCOUNTING_INTEGRATION.md
    ├── LEDGER_INTEGRATION.md
    ├── CONTINUOUS_PROCESSING.md
    ├── CONCURRENCY.md
    ├── OFFLINE_OPERATION.md
    ├── SECURITY.md
    ├── PRIVACY.md
    ├── MIGRATION.md
    ├── CONFORMANCE.md
    ├── VERIFICATION.md
    ├── PERFORMANCE_ENGINEERING.md
    ├── IMPLEMENTATION_PLAN.md
    └── READINESS.md
```

This is the proposed target structure. Modules representing specialised investment categories shall compose shared portfolio and position primitives rather than maintain separate investment engines.

### 6\. Canonical investment model

Every investment shall have a stable identity.

| Attribute                 | Responsibility                    |
| ------------------------- | --------------------------------- |
| Investment ID             | Canonical investment identity     |
| Portfolio ID              | Applicable investment portfolio   |
| Organisation ID           | Organisational scope              |
| Book ID                   | Applicable Book context           |
| Instrument reference      | Underlying financial instrument   |
| Asset reference           | Underlying asset where applicable |
| Ownership reference       | Applicable ownership interests    |
| Quantity                  | Exact investment units            |
| Acquisition date          | Effective acquisition time        |
| Acquisition consideration | Original investment consideration |
| Cost reference            | Applicable investment cost        |
| Valuation reference       | Latest applicable valuation       |
| Currency                  | Applicable denomination           |
| Strategy reference        | Investment strategy               |
| Mandate reference         | Governing investment restrictions |
| Custody reference         | Applicable custody arrangement    |
| Settlement status         | Settlement confirmation           |
| Lifecycle status          | Investment lifecycle              |
| Evidence                  | Supporting records                |
| Policy version            | Applicable investment rules       |
| Record version            | Concurrency control               |

An investment position must remain identifiable even when its market value, ownership classification or accounting treatment changes.

### 7\. Investment portfolios

Vimbai must support hierarchical portfolios without duplicating positions.

A portfolio may contain investments, subportfolios and references to other authorised portfolios.

The system must distinguish hierarchical aggregation from analytical grouping to prevent double-counting investments appearing in multiple views.

### 8\. Exact monetary and quantity arithmetic

Investment must reuse `vimbai_common::Money` and authoritative shared numerical primitives.

| Value                     | Representation requirement                 |
| ------------------------- | ------------------------------------------ |
| Acquisition consideration | Exact Money                                |
| Investment cost           | Exact Money                                |
| Fees                      | Exact Money                                |
| Distributions             | Exact Money                                |
| Settlement amounts        | Exact Money                                |
| Investment quantities     | Exact decimal or rational quantity         |
| Ownership fractions       | Exact rational or appropriate decimal      |
| Instrument prices         | Precision-aware decimal                    |
| Exchange rates            | Precision-aware shared rate representation |
| Returns                   | Declared numerical precision               |
| Statistical estimates     | Validated numerical representation         |
| Simulation results        | Explicit numerical error and assumptions   |

Vimbai's six-decimal monetary wire boundary shall be respected without restricting internal calculations to six decimal places.

Binary floating-point must not be authoritative for monetary balances.

Floating-point may be appropriate for certain statistical, optimisation and simulation algorithms, provided numerical stability, error bounds, reproducibility and conversion policies are documented.

### 9\. Investment lifecycle

Investment lifecycle states must distinguish proposed, approved, committed, acquired, unsettled, active, restricted, impaired-indicator-present, pending disposal, realised and closed investments.

Settlement, valuation availability and accounting recognition must remain separate status dimensions.

### 10\. Investment positions and holdings

An investment position represents the quantity and economic exposure held within a portfolio.

It shall support fractional holdings, multiple acquisition lots, partial disposals, short positions where permitted, unsettled acquisitions, pledged holdings and restricted investments.

Ownership remains authoritative for legal and beneficial title.

Investment remains authoritative for portfolio allocation and investment exposure.

A single legal holding may be allocated across multiple portfolios, but those allocations must reconcile to the authoritative available quantity.

### 11\. Investment lots and cost attribution

Consider an investor acquiring the same instrument at different prices.

| Acquisition | Quantity | Price | Cost   |
| ----------- | -------- | ----- | ------ |
| Lot A       | 100      | $10   | $1,000 |
| Lot B       | 100      | $15   | $1,500 |
| Total       | 200      |       | $2,500 |

If 120 units are sold for $20 each:

| Method           | Attributed cost | Gross gain |
| ---------------- | --------------- | ---------- |
| FIFO             | $1,300          | $1,100     |
| Weighted average | $1,500          | $900       |

These results exclude transaction costs and taxes.

Investment shall preserve acquisition lots and apply the authorised lot-selection policy. Shared cost-attribution algorithms must be reused where applicable.

Accounting and Tax determine whether a particular cost attribution method is permitted for their respective purposes.

### 12\. Investment performance

The Investment crate must support comprehensive performance measurement rather than only comparing current market value with original cost.

### Investment performance illustration

Initial investment ($)

Current market value ($)

Income received ($)

Additional fees ($)

Net investment gain

### $3,000.00

Simple total return

### 30.00%

Illustrative calculation assuming no intermediate contributions or withdrawals and no double-counting of income or fees.

### 12.1 Supported performance measurements

| Metric                | Purpose                                         |
| --------------------- | ----------------------------------------------- |
| Absolute return       | Monetary gain or loss                           |
| Total return          | Capital and income performance                  |
| Realised return       | Performance from completed transactions         |
| Unrealised return     | Performance from open investments               |
| Time-weighted return  | Reduce the effect of external cash flows        |
| Money-weighted return | Measure investor-specific cash-flow performance |
| Annualised return     | Comparable annual performance                   |
| Cumulative return     | Performance across multiple periods             |
| Gross return          | Performance before specified fees               |
| Net return            | Performance after specified fees                |
| Real return           | Inflation-adjusted performance                  |
| Excess return         | Performance relative to a benchmark             |
| Risk-adjusted return  | Performance relative to risk                    |

### 12.2 Time-weighted return

TWR=\\prod_{i=1}^{n}(1+r_i)-1

External cash flows must be handled at appropriate valuation boundaries.

### 12.3 Money-weighted return

Money-weighted return must use actual dated cash flows and terminal investment values.

The shared financial mathematics engine must handle multiple solutions, absent solutions, convergence failure and numerical uncertainty explicitly.

Investment shall assemble the relevant portfolio cash flows and consume the resulting calculation.

### 13\. Performance attribution

Vimbai must explain why a portfolio performed as it did.

Illustrative additive performance attribution. Contributions total 6.5 percentage points.

Performance attribution shall support allocation effects, security selection effects, interaction effects, currency effects, income effects, financing costs and fee effects.

The attribution methodology and reconciliation residual must be disclosed.

### 14\. Benchmark management

Investment shall manage portfolio-to-benchmark relationships.

Benchmarks may include market indices, inflation rates, cash rates, custom composite benchmarks, liability-based benchmarks and policy-defined investment targets.

Illustrative cumulative performance, not actual market observations.

Benchmark observations shall originate from Market Data.

Investment must not fabricate benchmark returns or use fixed tracking error values.

### 15\. Asset allocation

Investment shall support strategic, tactical, dynamic and custom asset allocation.

### Illustrative portfolio allocation

Equities

40%

Fixed income

30%

Property

15%

Alternatives

10%

Cash

5%

Allocation shall support asset class, sector, geography, currency, issuer, maturity, liquidity, investment strategy and risk-factor perspectives.

Allocation calculations must distinguish market-value weights from notional exposure and risk contribution.

### 16\. Portfolio optimisation

Investment shall define portfolio-specific optimisation objectives and constraints.

General optimisation algorithms shall remain in the appropriate mathematical foundation.

For mean-variance portfolio optimisation:

E(R_p)=w^T\\mu\\sigma_p^2=w^T\\Sigma w

Where represents portfolio weights, expected returns and the covariance matrix.

### Efficient frontier — conceptual illustration

Actual frontier points must be calculated from validated inputs and constraints, not hardcoded.

Optimisation shall accommodate minimum variance, maximum risk-adjusted return, risk parity, liability matching, capital preservation, turnover constraints, transaction costs, concentration limits and custom investment objectives.

An infeasible optimisation problem must return an explicit infeasibility result rather than a fabricated portfolio.

### 17\. Portfolio rebalancing

### Portfolio rebalancing illustration

Portfolio value ($)

Current equity allocation

70%

Target equity allocation

60%

Current allocation

70%

30%

Target allocation

60%

40%

Illustrative equity reduction

### $10,000.00

Excludes taxes, transaction costs, settlement restrictions and market movements.

Rebalancing shall generate proposals, not automatically execute trades.

Applicable mandates, available quantities, tax effects, liquidity, transaction costs and required approvals must be evaluated before a proposal can be confirmed.

### 18\. Investment strategies and mandates

An investment strategy defines how capital is intended to be deployed.

An investment mandate defines what is permitted.

| Mandate dimension      | Example                               |
| ---------------------- | ------------------------------------- |
| Permitted instruments  | Approved investment categories        |
| Prohibited instruments | Excluded categories                   |
| Concentration          | Maximum exposure to an issuer         |
| Geography              | Permitted jurisdictions               |
| Currency               | Permitted currency exposures          |
| Leverage               | Applicable leverage constraints       |
| Liquidity              | Minimum liquid investment allocation  |
| Credit quality         | Applicable credit requirements        |
| Duration               | Interest-rate sensitivity constraints |
| Sustainability         | Applicable investment exclusions      |
| Capital preservation   | Restricted principal exposure         |
| Approval               | Required decision authority           |

All examples represent configurable policies, not universal hardcoded limits.

Risk tolerance, risk capacity and investment objectives must be separately represented.

### 19\. Investment appraisal and capital budgeting

Investment shall manage the lifecycle of investment opportunities and project appraisals.

Shared Financial Mathematics and Valuation shall perform the reusable mathematical calculations.

Supported appraisal outputs include net present value, internal rate of return, modified internal rate of return, discounted payback, profitability index, equivalent annual value, opportunity cost and sensitivity analysis.

### 19.1 Net present value illustration

### Investment project appraisal

Initial outlay ($)

Annual net cash flow ($)

Project duration

5 years

Discount rate

10%

Net present value

### $1,372.36

Positive NPV under the stated assumptions.

Assumes constant year-end cash flows and no terminal value.

The production implementation must support irregular cash flows, multiple currencies, residual values, working capital movements, uncertainty and versioned assumptions.

### 20\. Private equity and venture capital

Investment must support the complete lifecycle of private-market investments, including commitments, capital calls, deployed capital, investment rounds, follow-on investments, distributions, exits and remaining commitments.

It shall support investment-specific performance metrics such as:

| Metric              | Meaning                           |
| ------------------- | --------------------------------- |
| DPI                 | Distributions to paid-in capital  |
| RVPI                | Residual value to paid-in capital |
| TVPI                | Total value to paid-in capital    |
| MOIC                | Multiple on invested capital      |
| IRR                 | Internal rate of return           |
| Unfunded commitment | Remaining committed capital       |

Private-market valuations must explicitly distinguish verified transactions, valuation estimates and stale valuations.

### 21\. Investment fund management

Investment shall support fund portfolios and investment-specific fund operations.

For a simplified fund:

NAV=\\text{Assets}-\\text{Liabilities}NAV_{\\text{per unit}}=\\frac{NAV}{\\text{Outstanding units}}

### Illustrative investment fund

Fund assets

### $10.5M

Fund liabilities

### $0.5M

Net asset value

### $10M

Outstanding units

### 2M

Net asset value per unit

### $5.00

Assets and Liabilities provide the applicable measurements. Ownership provides authoritative unit quantities. Accounting supplies recognised financial information.

Investment assembles and validates the fund-specific NAV calculation and its supporting evidence.

### 22\. Integration with Actuarial

The inspected `ACTUARIAL-DESIGN.md` explicitly assigns actuarial mathematical models to the common Actuarial foundation.

Investment must not implement mortality tables, survival models, longevity calculations or actuarial liability valuation algorithms.

| Actuarial responsibility      | Investment responsibility                  |
| ----------------------------- | ------------------------------------------ |
| Mortality modelling           | Investment strategy inputs                 |
| Longevity projections         | Long-term investment planning              |
| Pension liability projections | Asset-liability matching                   |
| Insurance claim projections   | Investment liquidity planning              |
| Survival probabilities        | Life-contingent investment analysis inputs |
| Actuarial uncertainty         | Investment scenario inputs                 |
| Demographic projections       | Long-horizon capital allocation            |

### 22.1 Pension asset-liability matching

Illustrative projected cash flows. The later shortfalls would require further liquidity and investment analysis.

Actuarial produces projected benefit obligations using applicable assumptions.

Liabilities maintains the obligation-domain information.

Investment evaluates whether the investment portfolio can support those obligations.

Treasury coordinates actual liquidity and funding operations.

Accounting and Ledger Core remain responsible for financial recognition and recording.

### 23\. Insurance investment portfolios

Insurance investment portfolios require coordination between expected claims, reserves, investment maturity, liquidity and applicable regulatory restrictions.

Investment shall support insurance portfolio mandates, claims cash-flow references, investment maturity matching, concentration monitoring and investment liquidity assessment.

It must not calculate insurance premiums, insurance reserves or mortality assumptions independently.

### 24\. Foundations and endowments

Investment shall support permanent and long-horizon endowment portfolios.

This includes capital preservation, spending policies, restricted capital, investment income distributions, inflation-adjusted capital monitoring and intergenerational investment objectives.

For an institution such as the proposed Mzilikazi Foundation, the investment architecture could support preserving endowed capital while funding operations through authorised investment returns.

Ownership and Contracts preserve applicable asset locks and governing restrictions.

Investment validates proposed portfolio actions against those restrictions rather than independently modifying them.

### 25\. Sovereign wealth funds

Vimbai must support sovereign investment portfolios without creating a separate sovereign investment engine.

Supported purposes shall include economic stabilisation, future generations, national development, infrastructure investment, reserve investment and strategic national interests.

Sovereign investment mandates may involve multiple currencies, long investment horizons, international assets, geopolitical exposure and statutory restrictions.

Investment manages the portfolios. Sovereign Treasury retains funding and treasury responsibilities.

### 26\. Personal investment management

Personal investment portfolios must support investment goals, recurring contributions, retirement planning, education investment goals, capital growth and historical performance.

### Long-term investment projection

Initial investment ($)

Monthly contribution ($)

Investment horizon

20 years

Assumed annual return

7%

Projected investment value

### $54,623.32

Contributed capital

$25,000.00

Projected growth

$29,623.32

Hypothetical constant-return projection with month-end contributions. Actual returns may be negative and are not guaranteed. Excludes taxes, fees and inflation.

The Personal Book's commercial entitlements shall remain controlled by Monetization. Investment analysis must not bypass the established paid-feature restrictions.

### 27\. Investment risk management

Investment shall provide portfolio-specific risk inputs and consume authoritative risk results.

| Risk category      | Investment responsibility                      |
| ------------------ | ---------------------------------------------- |
| Market risk        | Aggregate market exposures                     |
| Credit risk        | Aggregate issuer and counterparty exposures    |
| Liquidity risk     | Identify investment liquidity constraints      |
| Currency risk      | Aggregate foreign currency exposure            |
| Interest-rate risk | Supply maturity and sensitivity inputs         |
| Concentration risk | Monitor concentrated positions                 |
| Leverage risk      | Monitor gross and net exposure                 |
| Operational risk   | Provide investment operation evidence          |
| Counterparty risk  | Supply settlement and custody exposures        |
| Inflation risk     | Evaluate purchasing-power exposure             |
| Reinvestment risk  | Monitor maturity and reinvestment requirements |

The Risk foundation shall own general risk algorithms.

Investment shall own portfolio-specific risk budgets, risk constraints and monitoring.

### 28\. Scenario analysis and stress testing

Investment shall support hypothetical scenarios without altering authoritative investment positions or ledger records.

Hypothetical stress-test results for architectural illustration only.

Every scenario shall preserve its assumptions, input observations, calculation methodology, model version and uncertainty.

Simulation algorithms, including Monte Carlo methods, must be reused from shared foundations.

### 29\. Multi-currency investment management

Investment must support instrument denomination currency, transaction currency, settlement currency, portfolio reporting currency and organisation functional currency.

These currencies must not be assumed identical.

For example, an investor purchases a foreign investment for $1,000.

| Component                           | Initial     | Later       |
| ----------------------------------- | ----------- | ----------- |
| Foreign investment value            | 1,000 units | 1,100 units |
| Reporting currency per foreign unit | $1.00       | $0.90       |
| Reporting currency value            | $1,000      | $990        |

The underlying investment increased by 10%, but its reporting currency value decreased by 1%.

Investment must distinguish local investment performance from foreign exchange effects.

Currency and Market Data provide applicable exchange rates. Accounting determines recognised foreign exchange treatment.

### 30\. Integration with Market Data

The inspected Market Data design establishes authoritative ownership of market observations.

Investment shall consume referenced prices, exchange rates, interest rates, yield curves, market indices, benchmark observations and applicable market events.

Every consumed observation must retain its source, observation time, retrieval time, quality status and applicable revision.

Investment must never represent stale cached prices as live prices.

### 31\. Integration with Valuation

The inspected Valuation design establishes authoritative ownership of reusable economic valuation methodologies.

Investment shall request and consume valuations for portfolios, securities, private companies, real assets, derivatives and other investment resources.

Investment must distinguish:

| Measurement       | Meaning                                       |
| ----------------- | --------------------------------------------- |
| Acquisition cost  | Original applicable investment cost           |
| Market value      | Value based on applicable market observations |
| Fair value        | Measurement under the applicable framework    |
| Carrying amount   | Recognised accounting amount                  |
| Amortised cost    | Applicable accounting measurement             |
| Estimated value   | Model-based valuation                         |
| Liquidation value | Estimated recovery under stated conditions    |
| Projected value   | Hypothetical future value                     |

These measurements may differ substantially.

Investment shall not overwrite recognised accounting amounts merely because a new market price arrives.

### 32\. Investment and Ledger Core integration

Consider an investment acquisition of 100 shares at $20 each, with an additional $10 transaction fee.

### Investment acquisition workflow

For an instrument whose applicable accounting treatment expenses the transaction fee, an illustrative journal would be:

| Account              | Debit  | Credit |
| -------------------- | ------ | ------ |
| Financial investment | $2,000 |        |
| Transaction expense  | $10    |        |
| Cash                 |        | $2,010 |
| Total                | $2,010 | $2,010 |

Other applicable accounting classifications may require capitalising transaction costs.

Investment must not hardcode the accounting treatment.

### 33\. Continuous investment processing

Users must be able to obtain investment information at any minute, hour, day, month or year without waiting for accounting period closure.

A new market observation may update portfolio valuation and exposure projections without generating a financial journal.

A financial posting shall occur only when Accounting determines that recognition is required.

Queries must distinguish confirmed, posted, unsettled, provisional, estimated, stale and projected information.

### 34\. Historical investment reconstruction

Investment must support effective time, recorded time, market observation time, trade time, settlement time and valuation time.

Users must be able to reconstruct:

| Historical query               | Required result                      |
| ------------------------------ | ------------------------------------ |
| Portfolio on a particular date | Applicable investment positions      |
| Performance during a period    | Applicable valuations and cash flows |
| Investment acquisition history | Original and corrected transactions  |
| Historical market value        | Referenced historical observations   |
| Historical risk exposure       | Applicable positions and risk models |
| Historical mandate compliance  | Rules effective at that time         |
| Historical investment decision | Original assumptions and approvals   |

Historical reconstruction must preserve both what was economically effective and what was known at the requested recorded time.

### 35\. Investment intelligence without AI

Investment shall provide deterministic, explainable investment insights to Vimbai Intelligence.

| Capability                      | Purpose                                    |
| ------------------------------- | ------------------------------------------ |
| Allocation drift detection      | Identify deviation from investment targets |
| Concentration monitoring        | Identify excessive exposure                |
| Maturity monitoring             | Identify approaching maturities            |
| Missing income detection        | Identify expected but unconfirmed receipts |
| Stale valuation detection       | Identify outdated investment values        |
| Mandate monitoring              | Identify policy breaches                   |
| Duplicate transaction detection | Prevent repeated investment records        |
| Performance attribution         | Explain investment results                 |
| Cost monitoring                 | Identify investment expense changes        |
| Liquidity gap detection         | Identify projected shortfalls              |
| Benchmark comparison            | Explain relative performance               |
| Commitment monitoring           | Identify outstanding capital commitments   |
| Reconciliation monitoring       | Identify inconsistent records              |

These capabilities must be evidence-based rather than dependent on generative AI.

Investment recommendations must distinguish facts, calculations, assumptions, projections and policy-driven proposals.

### 36\. Global accounting and regulatory support

Investment shall provide facts and supporting evidence relevant to applicable standards.

| Framework | Relevant investment information                |
| --------- | ---------------------------------------------- |
| IFRS 9    | Financial investment information               |
| IFRS 7    | Financial instrument and risk disclosures      |
| IFRS 13   | Fair-value measurement inputs                  |
| IFRS 10   | Investment entity and control-related evidence |
| IFRS 12   | Interests in other entities                    |
| IAS 28    | Investments in associates and joint ventures   |
| IAS 27    | Investments in separate financial statements   |
| IAS 32    | Financial instrument characteristics           |
| IAS 40    | Investment property references                 |
| IAS 21    | Foreign currency investment information        |
| IAS 36    | Applicable impairment indicators               |
| IAS 19    | Pension plan investment information            |
| IPSAS 41  | Financial instruments                          |
| IPSAS 16  | Investment property                            |
| IPSAS 35  | Consolidated financial statements              |
| IPSAS 36  | Associates and joint ventures                  |
| GIPS      | Applicable investment performance presentation |

Accounting remains responsible for financial reporting standards.

Performance reporting may support applicable GIPS requirements, but compliance cannot be claimed without the necessary organisation-wide policies, controls and verification.

National investment regulations must be supported through versioned jurisdiction profiles.

### 37\. End-to-end security

Investment shall participate in Vimbai's zero-trust architecture.

Sensitive operations include investment acquisition, disposal, portfolio transfers, mandate changes, valuation overrides, investment approvals, capital calls, custody reconciliation and changes to settlement records.

Security must enforce organisation and Book isolation, least privilege, separation of duties, RBAC, ABAC, approval requirements and evidence-based authorisation.

A user who can view a portfolio must not automatically be authorised to dispose of its investments.

Investment proposals must not independently bypass the applicable payment, brokerage, ownership or ledger controls.

### 38\. Concurrency and consistency

| Concurrent operation                 | Required protection                             |
| ------------------------------------ | ----------------------------------------------- |
| Two disposals of the same holding    | Prevent double disposal                         |
| Acquisition and valuation update     | Preserve consistent position measurement        |
| Transfer and disposal                | Protect available quantities                    |
| Capital calls and commitment changes | Prevent invalid commitment utilisation          |
| Corporate action and disposal        | Preserve applicable quantities and entitlements |
| Settlement and cancellation          | Preserve settlement state integrity             |
| Rebalancing and market movement      | Revalidate affected assumptions                 |
| Concurrent market observations       | Apply observation and revision semantics        |
| Duplicate income event               | Prevent duplicate recognition proposals         |
| Concurrent mandate change            | Validate the applicable policy version          |

Investment defines domain-specific consistency requirements.

Database and application orchestration provide applicable transaction guarantees. Ledger Core protects financial posting integrity.

Operations spanning independent systems must use explicit pending states, recoverable coordination and reconciliation rather than assuming distributed atomicity.

### 39\. Offline-first investment management

Offline operation shall support cached portfolio queries, manual investment records, historical analysis, investment planning, scenario analysis and provisional transaction preparation.

Offline Vimbai must not claim to have executed a market trade or obtained a live market price without external confirmation.

Competing offline disposals must not be resolved through silent last-write-wins behaviour.

### 40\. Investment user interface

The Investment domain shall expose capabilities appropriate to the current Book rather than overwhelm every user with institutional investment features.

### Investments

Personal Book · Illustrative interfaceTotal investment value

### $24,850.00

+$2,350.00 (10.44%)

Illustrative total gain

Record investment

Record disposal

Allocation

Investment holdings

Equity investments

+12.5%

$12,400

Fixed income

+6.4%

$7,450

Property investments

+11.7%

$5,000

PortfolioPerformanceHistory

Institutional Books may expose advanced portfolio management, fund NAV, investment mandates, risk budgets, optimisation, attribution, liability matching and regulatory reporting inputs.

All entry points must respect Book scope, authorisation and commercial entitlements.

### 41\. Scalability and resource management

Personal

A small number of investments on an offline mobile device.

Household

Shared investment portfolios and long-term financial goals.

Enterprise

Multiple portfolios, investment projects and capital allocation.

Financial institution

Large investment portfolios, mandates and risk monitoring.

Global infrastructure

Federated institutional portfolios across organisations and jurisdictions.

Investment must support incremental aggregation, streaming market updates, cursor-based pagination, partition-aware processing, configurable batching, cancellation, backpressure, bounded memory and resource-aware computation.

There must be no hardcoded business limits on the number of portfolios, positions, instruments, strategies, mandates, supported currencies or historical transactions.

Operational resource limits shall remain configurable and enforceable.

Large portfolio scalability must be demonstrated through benchmarks rather than assumed from architecture alone.

### 42\. Resilience and recovery

| Failure                       | Required behaviour                                 |
| ----------------------------- | -------------------------------------------------- |
| Application crash             | Recover interrupted investment operations          |
| Market data unavailable       | Preserve last known observations with stale status |
| Valuation unavailable         | Return explicit unavailable measurement            |
| Optimisation failure          | Return infeasible or failed calculation            |
| Ledger posting failure        | Preserve pending financial status                  |
| Duplicate transaction         | Return existing operation outcome                  |
| Custodian discrepancy         | Preserve reconciliation exception                  |
| Settlement failure            | Preserve unsettled position state                  |
| Projection corruption         | Reconstruct from authoritative records             |
| Offline conflict              | Preserve conflicting operations                    |
| Organisation failure          | Isolate affected organisation                      |
| Missing actuarial assumptions | Reject unsupported projections                     |

Missing data must not silently become zero.

Undefined return metrics must not silently become zero.

A failed valuation must not silently erase an investment's previous measurement.

### 43\. Migration of existing implementations

| Existing implementation                    | Proposed disposition                                                            |
| ------------------------------------------ | ------------------------------------------------------------------------------- |
| finance/src/investment_monitoring.rs       | Consolidate portfolios, holdings and performance records into Investment        |
| advisory/src/portfolios.rs                 | Separate investment-specific orchestration from reusable mathematics            |
| capital_valuation/src/allocation.rs        | Retain reusable algorithms; consolidate investment allocation workflows         |
| capital_valuation/src/appraisal.rs         | Retain reusable calculations; consolidate appraisal lifecycle                   |
| capital_valuation/src/capital_budgeting.rs | Coordinate project investment decisions and existing budgeting responsibilities |
| capital_valuation/src/capital_returns.rs   | Consolidate investment-specific performance inputs                              |
| capital_valuation/src/dcf.rs               | Reuse through Financial Mathematics or Valuation                                |
| capital_valuation/src/irr.rs               | Reuse authoritative financial mathematics                                       |
| capital_valuation/src/payback.rs           | Reuse authoritative financial mathematics                                       |
| capital_valuation/src/risk_return.rs       | Correct reusable statistical and risk calculations                              |
| assets/src/investment_property.rs          | Remain in Assets; Investment consumes references                                |
| equity/src/initial_investment.rs           | Consolidate project-investment lifecycle where appropriate                      |
| market_risk/src/var.rs                     | Remain within risk calculation infrastructure                                   |
| treasury_fx/src/derivatives.rs             | Reuse derivative calculations                                                   |
| treasury/src/treasury_risk.rs              | Retain treasury-specific risk responsibilities                                  |
| treasury/src/sovereign_treasury.rs         | Retain sovereign treasury responsibilities                                      |

Existing APIs and storage contracts must remain compatible during migration.

The final migration must establish one authoritative investment portfolio register rather than leaving competing registers in Finance, Advisory and Investment.

### 44\. External investment migration

Investment shall support importing investment statements, brokerage statements, custody records, spreadsheets, fund statements, handwritten investment records and historical transaction records.

Vimbai Multimodal and OCR+ may extract candidate investment information.

Investment shall validate instrument references, quantities, costs, dates, currencies, supporting evidence and duplicate records.

An imported opening investment position must not automatically fabricate historical transactions that were not supplied.

### 45\. Proposed Cargo architecture

```toml
[package]
name = "vimbai_investment"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Universal investment and portfolio management"

[dependencies]
vimbai_common = { path = "../../common" }
serde = { workspace = true }
```

The crate shall begin with:

```rust
#![forbid(unsafe_code)]
```

The manifest is preliminary and has not been compiled.

Proposed common packages such as Actuarial, Financial Instruments, Market Data and Valuation must not be added as functioning dependencies until their implementations and contracts exist.

The application layer shall coordinate domain-to-domain interactions.

### 46\. Fundamental investment invariants

| Invariant             | Requirement                                                |
| --------------------- | ---------------------------------------------------------- |
| Identity uniqueness   | Canonical investment and transaction identities            |
| Quantity integrity    | No unauthorised creation or destruction of holdings        |
| Position integrity    | Positions reconcile with applicable ownership              |
| Monetary precision    | Exact authoritative monetary values                        |
| Cost integrity        | Costs remain traceable to applicable transactions          |
| Disposal integrity    | Disposals respect available quantities and permissions     |
| Settlement integrity  | Unsettled and settled transactions remain distinguishable  |
| Performance integrity | Cash flows and fees are not double-counted                 |
| Allocation integrity  | Portfolio aggregation prevents duplicate exposure          |
| Valuation integrity   | Every valuation has an applicable basis                    |
| Market data integrity | Observations retain provenance and time                    |
| Mandate integrity     | Investment operations respect applicable policies          |
| Historical integrity  | Historical records remain reproducible                     |
| Financial integrity   | Investment cannot fabricate financial postings             |
| Concurrency integrity | Conflicting operations cannot silently succeed             |
| Scope integrity       | Organisation and Book isolation                            |
| Actuarial integrity   | Actuarial results remain traceable to authoritative models |
| Scenario integrity    | Hypothetical results cannot mutate confirmed records       |

### 47\. Testing and verification

### Investment acceptance criteria

0/32

Exact monetary arithmetic

Investment quantity conservation

Portfolio creation and hierarchy

Position and lot management

Acquisition and disposal

Trade and settlement reconciliation

Corporate action processing

Investment income reconciliation

Time-weighted returns

Money-weighted returns

Performance attribution reconciliation

Benchmark comparison

Portfolio allocation

Optimisation feasibility

Rebalancing validation

Mandate enforcement

Investment appraisal

Private-market commitments

Fund NAV reconciliation

Actuarial asset-liability matching

Multi-currency investment performance

Historical reconstruction

Market data provenance

Valuation integration

Ownership integration

Accounting and Ledger Core integration

Concurrent disposal protection

Offline conflict resolution

Crash recovery

Organisation isolation

Legacy migration

Large portfolio scalability

Proposed acceptance checklist. These tests have not been executed during this design inspection.

Testing shall include unit, integration, property-based, differential, regression, numerical stability, concurrency, fault-injection, security, conformance and performance testing.

### 48\. Per-file documentation standards

Every substantive implementation file shall have a corresponding detailed design contract.

| Required section      | Description                                     |
| --------------------- | ----------------------------------------------- |
| Purpose               | Why the file exists                             |
| Status                | Current implementation and design readiness     |
| Responsibility        | Authoritative file responsibilities             |
| Non-responsibilities  | Explicit architectural boundaries               |
| Dependencies          | Permitted dependencies                          |
| Interfaces            | Public contracts                                |
| Inputs and outputs    | Typed data contracts                            |
| Invariants            | Conditions that must always hold                |
| Precision             | Numerical representation and error requirements |
| Security              | Applicable authorisation requirements           |
| Concurrency           | Concurrent operation semantics                  |
| Failure handling      | Explicit failure and recovery behaviour         |
| Temporal semantics    | Applicable time and historical behaviour        |
| Resource requirements | Memory, processing and scalability              |
| Compatibility         | Existing API and migration obligations          |
| Verification          | Required test evidence                          |
| Freeze criteria       | Conditions for design approval                  |

The complete file-level contracts must be reconciled with repository `AGENTS.md` instructions and applicable architectural decisions before implementation.

### 49\. Implementation roadmap

| Phase | Required work                                                  |
| ----- | -------------------------------------------------------------- |
| 1     | Complete existing source inspection                            |
| 2     | Audit all investment consumers and storage contracts           |
| 3     | Reconcile repository instructions                              |
| 4     | Establish canonical investment interfaces                      |
| 5     | Establish exact quantity and monetary contracts                |
| 6     | Implement portfolio and position management                    |
| 7     | Migrate existing investment monitoring                         |
| 8     | Implement acquisition lots                                     |
| 9     | Implement investment transaction lifecycle                     |
| 10    | Implement settlement coordination                              |
| 11    | Implement investment income and costs                          |
| 12    | Integrate Ownership and Assets                                 |
| 13    | Integrate Financial Instruments                                |
| 14    | Integrate Market Data and Valuation                            |
| 15    | Correct existing performance calculations                      |
| 16    | Implement benchmark management                                 |
| 17    | Implement performance attribution                              |
| 18    | Implement allocation and mandates                              |
| 19    | Implement optimisation and rebalancing                         |
| 20    | Implement capital project investment management                |
| 21    | Implement private-market investment management                 |
| 22    | Implement fund management                                      |
| 23    | Implement institutional investment profiles                    |
| 24    | Integrate Actuarial and liability matching                     |
| 25    | Integrate Risk and scenario analysis                           |
| 26    | Integrate Accounting and Ledger Core                           |
| 27    | Implement continuous processing                                |
| 28    | Implement historical reconstruction                            |
| 29    | Implement offline consistency                                  |
| 30    | Complete migration and compatibility                           |
| 31    | Verify security, concurrency and resilience                    |
| 32    | Execute conformance and scalability tests                      |
| 33    | Establish D4 design readiness                                  |
| 34    | Establish production readiness through implementation evidence |

### 50\. Current readiness assessment

Complete crate directory inventory

Verified

Existing investment-related files

Identified

Selected investment source portions

Inspected

Actuarial design introduction

Inspected

Valuation design introduction

Inspected

Market Data design introduction

Inspected

Financial Instruments design introduction

Inspected

Ownership design introduction

Inspected

Dedicated Investment crate

Not present

Complete source and consumer audit

Outstanding

Target directory architecture

Proposed

Individual file contracts

Pending

D4 readiness

Not established

Production implementation

Not performed

### 51\. Final architectural mandate

Vimbai's investment infrastructure shall preserve the following separation of responsibilities.

| Question                                                   | Responsible component |
| ---------------------------------------------------------- | --------------------- |
| What is the financial instrument?                          | Financial Instruments |
| Who owns it?                                               | Ownership             |
| What resource is controlled?                               | Assets                |
| What is its current economic value?                        | Valuation             |
| What are the observable market conditions?                 | Market Data           |
| How is capital invested?                                   | Investment            |
| What obligations must be funded?                           | Liabilities           |
| What are the actuarial projections?                        | Actuarial             |
| What are the applicable risks?                             | Risk                  |
| How is liquidity managed?                                  | Treasury              |
| How should it be recognised financially?                   | Accounting            |
| Where is the authoritative financial transaction recorded? | Ledger Core           |

One authoritative investment portfolio register. Exact monetary arithmetic. Verified market observations. Reusable valuation and actuarial foundations. Continuous performance measurement. Configurable investment mandates. Complete historical traceability. One authoritative financial ledger.

Creating `domains/investment/` is architecturally justified because investment functionality is currently distributed across Finance, Advisory, Capital Valuation and other components.

The proposed crate must consolidate those responsibilities without duplicating existing mathematical, ownership, valuation or financial recording infrastructure.

I inspected the actual repository inventory and selected source portions, including the introductory sections of the relevant Actuarial, Market Data, Valuation, Financial Instruments and Ownership designs. The complete source audit, full design-document reconciliation, repository instruction review and individual file contracts remain outstanding.

 

## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/investment/INVESTMENT-DESIGN.md:52](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/investment/INVESTMENT-DESIGN.md#L52).

Observed source: Pinned owner master explicitly states Investment functionality is supplied across existing domains. Exact pinned tree contains the owner design only; archived revision preserves Finance compatibility and separates observed events from settlement and posting.

Required boundary: Investment design compatibility metadata must preserve existing Finance routes and original portfolio observation references, never silently promote model or legacy status to independently evidenced custody or ledger effect; catalogue reads perform no trade or movement.

**File-specific proposed acceptance (NotRun):** A synthetic portfolio holding observation and legacy report share amount but carry distinct source edition references; only one includes supplied custody-evidence pointer. Show independent evidence grades with unresolved coverage for the other and do not alter positions, place a trade or post.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns investment holdings, exposure and portfolio observation design.

## Does not own

This file does not own securities execution, external settlement, statutory verification or authoritative journal posting.

## Invariants

Revision 71 source evidence: Pinned source rust/crates/domains/investment/INVESTMENT-DESIGN.md (blob 2ca77d45258da21df05ac1e796b904defad665e5): The pinned tree describes future owner files but has no Investment Cargo package. The design separates order, execution, settlement, and ledger effects.

Required behavior: Make future owner integrations independently evidenced and replayable without executing or custodying securities or producing unverified return measures.

Revision 41 source observation at 2187ba166dcc (blob 2ca77d45258da21df05ac1e796b904defad665e5): Dedicated directory contains design only; Finance owns the current portfolio compatibility routes.
Proposed protected behavior: Require custody/source evidence for positions and explicit settlement/application lineage. Observed quantity or draft acquisition never authorizes securities trades.

## Integration

```text
authorized observations and versioned assumptions
   ↓
investment holdings, exposure and portfolio observation design
   ↓
qualified financial, risk and reporting consumers
```

## Scalability

No semantic limit is imposed on eligible positions, observations or exact monetary precision; charge explicit per-scope resource budgets.

## Determinism

Pin authorized observation cut, model revision and ordering; do not merge missing, stale or withheld input into zero.

## Resource safety

Use bounded native Safe Rust work; no remote wait under mutation locks.

## Errors

Distinguish unsupported, incomplete, indeterminate, refused and unknown committed outcome.

## Serialization

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

## Testing

Proposed acceptance IDs IV01, IV02, IV03, IV04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IR71-01 (NotRun): A broker order has a partial fill, unsettled remainder and no custodial confirmation. Expected: Order, observed fill, settled holdings and ledger effects stay distinct; only proved quantity enters each stage. IR71-06 (NotRun): Two otherwise equal input series have different contribution timing and fee treatment. Expected: Performance must retain declared method, exact flows and period; results do not substitute TWR for MWR or gross for net. IR71-15 (NotRun): Client loses reply after an observed settlement or authorized position allocation is recorded. Expected: Recover original operation receipt and do not duplicate position, settlement or ledger effects.


---





---

### Revision 41: qualified portfolio observation and valuation

**Scope and identity.** Current Investment directory is a design, not a deployed portfolio service. Keep Finance's existing portfolio compatibility behavior. A qualified Book-scoped instrument key is the approved stable identifier, venue/custody namespace and contract version; never key by display code. Holdings are observations pinned to an entitled custodian/source cut. An observed external execution, a reconciled position, modeled performance and a posted journal are independent. No security-order placement or custody.

**Projection contract.** Input includes authorized Book, immutable position cut, exact quantities and units, price currency/unit and multiplier, quote source ID and revision, effective event time, receipt time, quality and coverage flags. Missing units, sources, authorization or price mark the position incomplete; keep unqualified values separate. Resolve eligibility as known by the declared cut; require approved freshness policy and priority order. Equal-priority inconsistent quotes block qualification; corrections create new revision, never replace old bytes. Multiply exact quantity, multiplier and quoted unit price. Sum native currencies separately; cross-currency total requires explicit same-policy base/counter quotes, each observed and effective at eligible cuts. No implicit identity conversion except same validated currency. Treat zero denominator as Undefined and unavailable observations as Missing, not zero gain. Stage pure estimate before considering any downstream custody or accounting effect.

**Isolation, replay and migration.** Page authorized sorted projected holdings by unique stable key and cut; throttle on resource budget with a resumable cursor. Use Safe Rust, no remote waits under store locks. Apply an independent external observation only with current authority plus exact scoped source identity and digest; same bytes replay original authorized receipt, changed bytes conflict, timeouts resolve original operation status. Projection is immutable per cut; adopting an amendment requires explicit new edition. Import legacy figures and IDs as compatibility evidence only; do not seed missing provenance from local status or move recorded positions as part of migration. RQ-style receipt principles apply; IV01–IV06 and IV12–IV14 remain proposed.


#### Revision 71: Investment and risk evidence

Pinned source rust/crates/domains/investment/INVESTMENT-DESIGN.md (blob 2ca77d45258da21df05ac1e796b904defad665e5): The pinned tree describes future owner files but has no Investment Cargo package. The design separates order, execution, settlement, and ledger effects.

Proposed: Make future owner integrations independently evidenced and replayable without executing or custodying securities or producing unverified return measures.

Acceptance: IR71-01 (NotRun): A broker order has a partial fill, unsettled remainder and no custodial confirmation. Expected: Order, observed fill, settled holdings and ledger effects stay distinct; only proved quantity enters each stage. IR71-06 (NotRun): Two otherwise equal input series have different contribution timing and fee treatment. Expected: Performance must retain declared method, exact flows and period; results do not substitute TWR for MWR or gross for net. IR71-15 (NotRun): Client loses reply after an observed settlement or authorized position allocation is recorded. Expected: Recover original operation receipt and do not duplicate position, settlement or ledger effects.

#### Revision 71: Position, settlement and performance interfaces

Bind a recorded observation to `(tenant, book, portfolio, account, instrument, owner_reference, source_observation_id, operation_id, input_digest, effective_cut, recorded_cut)`. For positions and cash, state separately whether it is an intent, observed external execution, pending settlement, verified custody/cash movement or recorded accounting effect. Qualified settlement requires the relevant external owner's exact instrument, units, trade, currency and confirmed legs. A partial fill cannot consume more than the ordered amount; a partial settlement cannot mark remaining units settled. No API here places a securities order, moves custody or posts directly.

Version lot policy and allocation quantities when applying partial disposal. Retain dates, costs, source versions and exact residual units; failed verification preserves the original rather than silently moving a lot to another account. When contact with the owner fails after recording an effect, look up the prior stable operation and evidence instead of writing a duplicate. Scope and version must pass on the exact authoritative mutation boundary.

Record as-of valuation and reporting currencies separately, and qualify FX, provider observation, price type and staleness. Existing legacy zero-return fields are not proof of actual 0% returns. For supported performance calculations bind valuation series, dated flows, fee policy and explicit method (including TWR versus MWR); retain missing values, unstable calculations and reference mismatches. An issued report is reproducible from immutable cuts and owner receipts. The planned owner directory is design-only at this pin.

### Rev139: Investment positions, performance and evidence

[Acceptance and implementation gates](INVESTMENT-ACCEPTANCE-139.md): the remaining 581 mapped Rust targets have colocated contracts. These specifications preserve the existing owner implementations; runtime acceptance is NotRun.
