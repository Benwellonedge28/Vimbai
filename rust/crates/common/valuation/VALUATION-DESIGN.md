**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Valuation Infrastructure

### Comprehensive design document for `common/valuation/`

The proposed `vimbai_valuation` crate shall become Vimbai's reusable foundation for determining the financial, monetary and economic value of assets, liabilities, financial instruments, commodities, contractual rights, obligations, businesses, infrastructure and other measurable economic resources.

It shall support everything from an individual determining the value of household possessions on an offline mobile device to governments, multinational organisations and financial institutions performing sophisticated valuations across distributed infrastructure.

The crate must support historical, current, prospective, market-based, income-based, cost-based, contractual, actuarial and other recognised valuation approaches.

It must not duplicate Market Data, Financial Mathematics, Statistics, Actuarial, Accounting, Financial Instruments, Assets, Liabilities, Investment, Risk, Treasury or Ledger Core.

Valuation shall determine economic value using explicitly identified methods, assumptions, observations and measurement requirements. It shall not independently decide accounting treatment or create financial transactions.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Repository Manager and inspected the current common directory.

| Property                 | Verified or proposed information                                        |
| ------------------------ | ----------------------------------------------------------------------- |
| Repository               | Benwellonedge28/Vimbai                                                  |
| Inspected commit         | 2d4283792939acf402b082a0fed00fa8eceb96db                                |
| Proposed directory       | rust/crates/common/valuation/                                           |
| Proposed package         | vimbai_valuation                                                        |
| Proposed design document | VALUATION-DESIGN.md                                                     |
| Architecture layer       | Common foundation                                                       |
| Implementation language  | Safe Rust                                                               |
| Target design readiness  | D4                                                                      |
| Deployment               | Offline, mobile, desktop, self-hosted, cloud, distributed and federated |

### 1.1 Verified existing common directory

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

* All nine previously discussed common foundation design documents are now present, including Market Data.

* The proposed `common/valuation/` directory does not exist at this commit.

* The nine specialist common directories currently contain design documents, not independent Rust implementations.

* The existing shared Money, numerical and foreign-exchange implementations must be preserved and reconciled with the proposed valuation architecture.

[Inspect the verified common directory at the pinned commit](https://github.com/Benwellonedge28/Vimbai/tree/2d4283792939acf402b082a0fed00fa8eceb96db/rust/crates/common).

The new Valuation foundation must also accommodate existing valuation calculation crates rather than introduce a second, competing valuation engine.

### 1.2 Existing valuation implementation

The repository already contains a substantial valuation and financial calculation crate:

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

Its existing package is:

```toml
[package]
name = "vimbai_capital_valuation"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
serde = { workspace = true }
serde_json = { workspace = true }
```

This is important: Vimbai is not starting valuation development from zero.

The proposed common Valuation crate must consolidate reusable valuation capabilities from the existing implementation while preserving capital budgeting, corporate finance and other specialist responsibilities in their appropriate components.

### 1.3 Other existing relevant components

| Existing path                                    | Relevant responsibility                      |
| ------------------------------------------------ | -------------------------------------------- |
| calculations/capital_valuation/src/valuation.rs  | Business valuation                           |
| calculations/capital_valuation/src/dcf.rs        | Discounted cash-flow calculations            |
| calculations/capital_valuation/src/appraisal.rs  | Appraisal-related calculations               |
| calculations/capital_valuation/src/time_value.rs | Time value of money                          |
| calculations/capital_valuation/src/irr.rs        | Internal rate of return                      |
| calculations/capital_valuation/src/merger.rs     | Merger-related calculations                  |
| calculations/market_risk/src/options.rs          | European option pricing and Greeks           |
| calculations/market_risk/src/credit.rs           | Credit-related calculations                  |
| calculations/ifrs/src/instruments.rs             | Financial instrument accounting calculations |
| calculations/ifrs/src/provisions.rs              | Provision-related calculations               |
| calculations/ifrs/src/lease_accounting.rs        | Lease accounting calculations                |
| calculations/ifrs/src/share_based.rs             | Share-based payment calculations             |
| domains/finance/src/discounting.rs               | Finance discounting functionality            |
| domains/finance/src/net_present_value.rs         | Net present value functionality              |
| domains/finance/src/internal_rate_return.rs      | Internal rate of return functionality        |
| domains/finance/src/investment_monitoring.rs     | Investment monitoring                        |
| common/src/money.rs                              | Arbitrary-precision monetary representation  |
| kernel/ledger-core/src/lib.rs                    | Trusted financial recording invariants       |

The directory entries have been verified. The detailed implementation findings below are based on the source portions actually inspected, not assumptions that every named file is complete or correct.

### 1.4 Verified weaknesses in existing valuation code

The existing business valuation source explicitly documents several inherited calculation behaviours.

| Existing behaviour                                                 | Required improvement                                                 |
| ------------------------------------------------------------------ | -------------------------------------------------------------------- |
| Default EV/EBITDA multiple of 10 when comparable data is missing   | Require sourced or explicitly approved assumptions                   |
| Default P/E multiple of 15                                         | Remove silent valuation assumptions                                  |
| Dividend discount model uses a hardcoded 12% required return       | Accept an explicit, validated required return                        |
| Dividend discount model uses hardcoded 5% growth                   | Require a documented growth assumption                               |
| Composite valuation uses fixed weights of 40%, 40% and 20%         | Introduce configurable, justified weighting                          |
| Weights are not renormalised when methods are unavailable          | Apply an explicit missing-method policy                              |
| Valuation range uses fixed 85% and 115% multipliers                | Require evidence-based uncertainty or scenario ranges                |
| Empty valuation results produce a zero range                       | Represent unavailable valuation explicitly                           |
| Invalid floating-point rate conversion can become zero             | Return a typed validation error                                      |
| Division with zero denominator can produce a zero multiple         | Return an undefined or invalid calculation outcome                   |
| Existing DCF implementation uses f64 for monetary amounts          | Migrate monetary inputs and outputs to authoritative Money contracts |
| Option pricing interprets any non-call type as a put               | Introduce validated instrument and option types                      |
| Existing option theta calculation has a documented time-unit issue | Correct temporal conventions and verify against reference models     |

These weaknesses demonstrate why the new foundation should strengthen and consolidate existing functionality rather than simply wrap existing calculators unchanged.

### 1.5 Repository evidence

[Business valuation source](https://github.com/Benwellonedge28/Vimbai/blob/2d4283792939acf402b082a0fed00fa8eceb96db/rust/crates/calculations/capital_valuation/src/valuation.rs) · [DCF source](https://github.com/Benwellonedge28/Vimbai/blob/2d4283792939acf402b082a0fed00fa8eceb96db/rust/crates/calculations/capital_valuation/src/dcf.rs) · [Option pricing source](https://github.com/Benwellonedge28/Vimbai/blob/2d4283792939acf402b082a0fed00fa8eceb96db/rust/crates/calculations/market_risk/src/options.rs) · [Money implementation](https://github.com/Benwellonedge28/Vimbai/blob/2d4283792939acf402b082a0fed00fa8eceb96db/rust/crates/common/src/money.rs) · [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/2d4283792939acf402b082a0fed00fa8eceb96db/rust/crates/kernel/ledger-core/src/lib.rs) · [Repository governance](https://github.com/Benwellonedge28/Vimbai/blob/2d4283792939acf402b082a0fed00fa8eceb96db/AGENTS.md)

### 2\. Institutional purpose

Valuation shall provide Vimbai with the ability to determine the value of anything that can be economically measured using an appropriate, defensible methodology.

The architecture shall distinguish:

* What something originally cost.

* What something is currently worth.

* What something could be sold for.

* What replacing something would cost.

* What future economic benefits are worth today.

* What fulfilling an obligation would cost.

* What a contractual financial instrument is worth.

* What an economic resource might be worth under specified future scenarios.

* What value was reasonably determinable at a historical date.

The system must not assume that every economic resource has a single universally correct value.

The same asset may legitimately have different values depending on the measurement basis, intended purpose, market, jurisdiction, date and applicable assumptions.

### 3\. Fundamental design objectives

| Objective            | Mandatory requirement                                      |
| -------------------- | ---------------------------------------------------------- |
| Universality         | Support all economically measurable resource categories    |
| Correctness          | Validated valuation methodologies                          |
| Exactness            | Preserve authoritative monetary precision                  |
| Determinism          | Reproduce results from identical inputs and model versions |
| Explainability       | Explain how each value was determined                      |
| Independence         | No mandatory commercial valuation provider                 |
| Offline-first        | Perform supported valuations without internet              |
| Sovereignty          | Support independent self-hosted valuation infrastructure   |
| Historical integrity | Preserve original valuation inputs and results             |
| Extensibility        | Add models without redesigning the foundation              |
| Scalability          | Support individual assets through institutional portfolios |
| Security             | Validate models, inputs, evidence and trust boundaries     |
| Uncertainty          | Explicitly represent estimation limitations                |
| Resilience           | Isolate failed calculations and unavailable dependencies   |
| Interoperability     | Support international valuation requirements               |
| Modularity           | Avoid duplicated financial calculation engines             |
| Portability          | Operate across supported hardware environments             |
| Longevity            | Preserve historical model versions                         |
| Safety               | Safe Rust throughout crate-owned implementation            |

### 4\. Architectural responsibility boundaries

### 4.1 Authoritative ownership

| Responsibility                                    | Authoritative component                   |
| ------------------------------------------------- | ----------------------------------------- |
| Currency identity                                 | Currency                                  |
| Monetary arithmetic                               | Existing vimbai_common::Money             |
| Financial instrument definitions                  | Financial Instruments                     |
| Commodity definitions                             | Commodities                               |
| Measurement units                                 | Units                                     |
| Jurisdiction definitions                          | Jurisdiction                              |
| Temporal and business-day conventions             | Calendar                                  |
| Economic classification                           | Classification                            |
| Authoritative standards references                | Standards                                 |
| Observed market prices and rates                  | Market Data                               |
| Valuation methods and model contracts             | Valuation                                 |
| Valuation input requirements                      | Valuation                                 |
| Valuation execution and results                   | Valuation                                 |
| Present-value arithmetic                          | Financial Mathematics                     |
| Root-finding and numerical solvers                | Approved numerical calculation foundation |
| Probability distributions                         | Statistics                                |
| Mortality and longevity calculations              | Actuarial                                 |
| Asset ownership and lifecycle                     | Assets                                    |
| Outstanding obligations                           | Liabilities                               |
| Contractual rights and obligations                | Contracts                                 |
| Portfolio management                              | Investment                                |
| Risk exposure and stress testing                  | Risk                                      |
| Treasury operations                               | Treasury                                  |
| Accounting measurement selection                  | Accounting                                |
| Depreciation schedules and accounting recognition | Accounting and owning asset components    |
| Tax obligations                                   | Taxation                                  |
| Financial recording                               | Ledger Core and Ledger Services           |
| Authorisation                                     | Security                                  |
| Database persistence                              | Storage adapters                          |
| Background job execution                          | Runtime infrastructure                    |
| User interface                                    | Application and presentation layers       |

### 4.2 Conceptual architecture

Reference foundations

Currency · Financial Instruments · Units · Commodities · Calendar · Standards · Jurisdiction

Market Data

Observed prices, rates and economic information

Financial Mathematics

Reusable arithmetic and numerical methods

Statistics

Statistical and probabilistic methods

Actuarial

Specialised actuarial calculations

### vimbai_valuation

Measurement bases

Model registry

Input validation

Market approach

Income approach

Cost approach

Instrument valuation

Uncertainty

Model calibration

Historical valuation

Reproducibility

Valuation evidence

Accounting

Investment

Treasury

Risk

Assets

Liabilities

Insurance

Government

Application orchestration

Authorised decisions, reporting and financial recording through existing Ledger infrastructure

Valuation must not directly depend on Ledger Core or Accounting.

The final Cargo dependency graph shall be acyclic and verified against all existing and proposed common foundations.

### 5\. Universal valuation coverage

| Economic subject          | Supported valuation capabilities                            |
| ------------------------- | ----------------------------------------------------------- |
| Cash                      | Currency conversion and monetary measurement                |
| Bonds                     | Market, discounted cash-flow and yield-based valuation      |
| Shares                    | Market, dividend, earnings and cash-flow valuation          |
| Loans                     | Contractual cash-flow and present-value measurement         |
| Deposits                  | Principal and contractual cash-flow valuation               |
| Derivatives               | Forward, futures, option and swap valuation                 |
| Investment funds          | Underlying asset and published NAV-based measurement        |
| Property                  | Comparable, income and replacement-cost approaches          |
| Machinery                 | Market and depreciated replacement-cost approaches          |
| Vehicles                  | Comparable and condition-adjusted valuation                 |
| Infrastructure            | Replacement cost and economic-benefit measurement           |
| Inventory                 | Cost, market and net realisable value inputs                |
| Agricultural assets       | Market and income-based approaches                          |
| Biological assets         | Observable and model-based valuation                        |
| Precious metals           | Quantity, purity and market-price measurement               |
| Natural resources         | Resource quantity and economic-benefit valuation            |
| Intellectual property     | Royalty, excess earnings and cost approaches                |
| Software                  | Cost, income and market approaches                          |
| Businesses                | Enterprise and equity valuation                             |
| Goodwill                  | Supporting recoverable-amount calculations                  |
| Contractual rights        | Expected economic-benefit measurement                       |
| Liabilities               | Transfer, settlement and fulfilment measurement             |
| Insurance obligations     | Actuarial-supported measurement                             |
| Pension obligations       | Actuarial-supported present-value measurement               |
| Environmental rights      | Market and model-based measurement                          |
| Digital assets            | Observable and model-based valuation                        |
| Public-sector assets      | Current operational value and service-potential measurement |
| Heritage assets           | Applicable supported methods, where defensible              |
| Custom economic resources | Extensible valuation contracts                              |

Not everything must be assigned a monetary value. Where reliable measurement is impossible, inappropriate or prohibited, Vimbai shall preserve that limitation.

### 6\. Comprehensive proposed directory structure

The following is the proposed expanded implementation structure. These files do not currently exist under `common/valuation/`.

```text
rust/crates/common/valuation/
│
├── Cargo.toml
├── README.md
├── VALUATION-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── valuation_id.rs
│   │   ├── valuation_request_id.rs
│   │   ├── valuation_result_id.rs
│   │   ├── valuation_revision_id.rs
│   │   ├── subject_reference.rs
│   │   ├── model_id.rs
│   │   ├── model_version.rs
│   │   ├── assumption_set_id.rs
│   │   ├── scenario_id.rs
│   │   ├── evidence_id.rs
│   │   ├── snapshot_id.rs
│   │   └── namespace.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── valuation.rs
│   │   ├── valuation_request.rs
│   │   ├── valuation_result.rs
│   │   ├── valuation_context.rs
│   │   ├── valuation_subject.rs
│   │   ├── valuation_purpose.rs
│   │   ├── valuation_status.rs
│   │   ├── valuation_scope.rs
│   │   ├── valuation_date.rs
│   │   ├── valuation_currency.rs
│   │   ├── unit_of_account.rs
│   │   ├── aggregation_basis.rs
│   │   ├── valuation_constraints.rs
│   │   └── valuation_limitations.rs
│   │
│   ├── measurement/
│   │   ├── mod.rs
│   │   ├── measurement_basis.rs
│   │   ├── measurement_context.rs
│   │   ├── measurement_policy.rs
│   │   ├── measurement_result.rs
│   │   ├── measurement_comparison.rs
│   │   ├── measurement_uncertainty.rs
│   │   ├── historical_cost.rs
│   │   ├── current_cost.rs
│   │   ├── amortised_cost.rs
│   │   ├── fair_value.rs
│   │   ├── market_value.rs
│   │   ├── replacement_cost.rs
│   │   ├── reproduction_cost.rs
│   │   ├── net_realisable_value.rs
│   │   ├── present_value.rs
│   │   ├── value_in_use.rs
│   │   ├── fulfilment_value.rs
│   │   ├── settlement_value.rs
│   │   ├── transfer_value.rs
│   │   ├── liquidation_value.rs
│   │   ├── recoverable_amount.rs
│   │   ├── current_operational_value.rs
│   │   ├── service_potential.rs
│   │   └── custom_basis.rs
│   │
│   ├── inputs/
│   │   ├── mod.rs
│   │   ├── input_contract.rs
│   │   ├── input_requirement.rs
│   │   ├── input_set.rs
│   │   ├── input_reference.rs
│   │   ├── input_snapshot.rs
│   │   ├── input_resolution.rs
│   │   ├── market_observation.rs
│   │   ├── financial_information.rs
│   │   ├── contractual_information.rs
│   │   ├── physical_information.rs
│   │   ├── operational_information.rs
│   │   ├── actuarial_information.rs
│   │   ├── historical_information.rs
│   │   ├── forecast_information.rs
│   │   ├── manual_input.rs
│   │   ├── external_appraisal.rs
│   │   ├── missing_input.rs
│   │   └── input_validation.rs
│   │
│   ├── assumptions/
│   │   ├── mod.rs
│   │   ├── assumption.rs
│   │   ├── assumption_set.rs
│   │   ├── assumption_reference.rs
│   │   ├── assumption_source.rs
│   │   ├── assumption_version.rs
│   │   ├── assumption_validity.rs
│   │   ├── assumption_approval.rs
│   │   ├── assumption_override.rs
│   │   ├── assumption_conflict.rs
│   │   ├── assumption_validation.rs
│   │   ├── growth_assumption.rs
│   │   ├── inflation_assumption.rs
│   │   ├── discount_assumption.rs
│   │   ├── liquidity_assumption.rs
│   │   ├── residual_value_assumption.rs
│   │   ├── useful_life_assumption.rs
│   │   ├── market_participant_assumption.rs
│   │   └── assumption_lineage.rs
│   │
│   ├── models/
│   │   ├── mod.rs
│   │   ├── valuation_model.rs
│   │   ├── model_definition.rs
│   │   ├── model_contract.rs
│   │   ├── model_registry.rs
│   │   ├── model_reference.rs
│   │   ├── model_capabilities.rs
│   │   ├── model_parameters.rs
│   │   ├── model_constraints.rs
│   │   ├── model_selection.rs
│   │   ├── model_compatibility.rs
│   │   ├── model_validation.rs
│   │   ├── model_lifecycle.rs
│   │   ├── model_versioning.rs
│   │   ├── model_deprecation.rs
│   │   └── model_explanation.rs
│   │
│   ├── approaches/
│   │   ├── mod.rs
│   │   ├── approach.rs
│   │   ├── approach_selection.rs
│   │   ├── approach_comparison.rs
│   │   │
│   │   ├── market/
│   │   │   ├── mod.rs
│   │   │   ├── market_approach.rs
│   │   │   ├── quoted_price.rs
│   │   │   ├── comparable_selection.rs
│   │   │   ├── comparable_validation.rs
│   │   │   ├── comparable_adjustment.rs
│   │   │   ├── comparable_weighting.rs
│   │   │   ├── transaction_comparables.rs
│   │   │   ├── trading_comparables.rs
│   │   │   ├── market_multiple.rs
│   │   │   ├── price_to_earnings.rs
│   │   │   ├── price_to_book.rs
│   │   │   ├── enterprise_value_multiple.rs
│   │   │   ├── marketability_adjustment.rs
│   │   │   └── market_approach_result.rs
│   │   │
│   │   ├── income/
│   │   │   ├── mod.rs
│   │   │   ├── income_approach.rs
│   │   │   ├── cash_flow_definition.rs
│   │   │   ├── cash_flow_projection.rs
│   │   │   ├── cash_flow_validation.rs
│   │   │   ├── discounted_cash_flow.rs
│   │   │   ├── direct_capitalisation.rs
│   │   │   ├── yield_capitalisation.rs
│   │   │   ├── dividend_discount.rs
│   │   │   ├── residual_income.rs
│   │   │   ├── excess_earnings.rs
│   │   │   ├── relief_from_royalty.rs
│   │   │   ├── terminal_value.rs
│   │   │   ├── perpetuity_growth.rs
│   │   │   ├── exit_multiple.rs
│   │   │   └── income_approach_result.rs
│   │   │
│   │   ├── cost/
│   │   │   ├── mod.rs
│   │   │   ├── cost_approach.rs
│   │   │   ├── replacement_cost.rs
│   │   │   ├── reproduction_cost.rs
│   │   │   ├── modern_equivalent_asset.rs
│   │   │   ├── depreciated_replacement_cost.rs
│   │   │   ├── physical_deterioration.rs
│   │   │   ├── functional_obsolescence.rs
│   │   │   ├── economic_obsolescence.rs
│   │   │   ├── installation_cost.rs
│   │   │   ├── disposal_cost.rs
│   │   │   └── cost_approach_result.rs
│   │   │
│   │   └── composite/
│   │       ├── mod.rs
│   │       ├── composite_valuation.rs
│   │       ├── method_weight.rs
│   │       ├── weighting_policy.rs
│   │       ├── missing_method_policy.rs
│   │       ├── method_reconciliation.rs
│   │       ├── valuation_range.rs
│   │       └── composite_result.rs
│   │
│   ├── discounting/
│   │   ├── mod.rs
│   │   ├── discount_context.rs
│   │   ├── discount_rate_reference.rs
│   │   ├── discount_rate_selection.rs
│   │   ├── nominal_real_consistency.rs
│   │   ├── pre_post_tax_consistency.rs
│   │   ├── currency_consistency.rs
│   │   ├── risk_adjustment.rs
│   │   ├── term_structure_reference.rs
│   │   ├── cost_of_equity.rs
│   │   ├── cost_of_debt.rs
│   │   ├── weighted_average_cost_of_capital.rs
│   │   └── discounting_evidence.rs
│   │
│   ├── curves/
│   │   ├── mod.rs
│   │   ├── curve_definition.rs
│   │   ├── curve_reference.rs
│   │   ├── curve_input.rs
│   │   ├── curve_builder.rs
│   │   ├── yield_curve.rs
│   │   ├── discount_curve.rs
│   │   ├── forward_curve.rs
│   │   ├── credit_curve.rs
│   │   ├── inflation_curve.rs
│   │   ├── commodity_forward_curve.rs
│   │   ├── curve_calibration.rs
│   │   ├── curve_interpolation_policy.rs
│   │   ├── curve_extrapolation_policy.rs
│   │   ├── curve_validation.rs
│   │   └── curve_snapshot.rs
│   │
│   ├── financial_instruments/
│   │   ├── mod.rs
│   │   ├── instrument_valuation.rs
│   │   ├── instrument_valuation_context.rs
│   │   ├── instrument_cash_flow_reference.rs
│   │   │
│   │   ├── debt/
│   │   │   ├── mod.rs
│   │   │   ├── bond_valuation.rs
│   │   │   ├── fixed_rate_bond.rs
│   │   │   ├── floating_rate_bond.rs
│   │   │   ├── zero_coupon_bond.rs
│   │   │   ├── inflation_linked_bond.rs
│   │   │   ├── callable_bond.rs
│   │   │   ├── puttable_bond.rs
│   │   │   ├── convertible_bond.rs
│   │   │   ├── perpetual_bond.rs
│   │   │   ├── treasury_bill.rs
│   │   │   ├── clean_dirty_reconciliation.rs
│   │   │   ├── yield_based_valuation.rs
│   │   │   └── distressed_debt.rs
│   │   │
│   │   ├── equity/
│   │   │   ├── mod.rs
│   │   │   ├── listed_equity.rs
│   │   │   ├── unlisted_equity.rs
│   │   │   ├── ordinary_share.rs
│   │   │   ├── preference_share.rs
│   │   │   ├── dividend_based.rs
│   │   │   ├── earnings_based.rs
│   │   │   └── equity_interest.rs
│   │   │
│   │   ├── credit/
│   │   │   ├── mod.rs
│   │   │   ├── loan_valuation.rs
│   │   │   ├── mortgage_valuation.rs
│   │   │   ├── receivable_valuation.rs
│   │   │   ├── credit_facility.rs
│   │   │   └── deposit_valuation.rs
│   │   │
│   │   ├── derivatives/
│   │   │   ├── mod.rs
│   │   │   ├── derivative_valuation.rs
│   │   │   │
│   │   │   ├── forwards/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── currency_forward.rs
│   │   │   │   ├── commodity_forward.rs
│   │   │   │   ├── equity_forward.rs
│   │   │   │   └── forward_rate_agreement.rs
│   │   │   │
│   │   │   ├── futures/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── futures_valuation.rs
│   │   │   │   ├── commodity_futures.rs
│   │   │   │   ├── currency_futures.rs
│   │   │   │   └── index_futures.rs
│   │   │   │
│   │   │   ├── options/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── option_valuation.rs
│   │   │   │   ├── european_option.rs
│   │   │   │   ├── american_option.rs
│   │   │   │   ├── bermudan_option.rs
│   │   │   │   ├── black_scholes.rs
│   │   │   │   ├── black_76.rs
│   │   │   │   ├── bachelier.rs
│   │   │   │   ├── binomial_model.rs
│   │   │   │   ├── trinomial_model.rs
│   │   │   │   ├── monte_carlo_model.rs
│   │   │   │   ├── barrier_option.rs
│   │   │   │   ├── asian_option.rs
│   │   │   │   ├── digital_option.rs
│   │   │   │   └── implied_volatility.rs
│   │   │   │
│   │   │   └── swaps/
│   │   │       ├── mod.rs
│   │   │       ├── interest_rate_swap.rs
│   │   │       ├── currency_swap.rs
│   │   │       ├── commodity_swap.rs
│   │   │       ├── inflation_swap.rs
│   │   │       ├── credit_default_swap.rs
│   │   │       └── total_return_swap.rs
│   │   │
│   │   ├── funds/
│   │   │   ├── mod.rs
│   │   │   ├── fund_valuation.rs
│   │   │   ├── net_asset_value.rs
│   │   │   ├── unit_valuation.rs
│   │   │   └── underlying_asset_valuation.rs
│   │   │
│   │   ├── structured/
│   │   │   ├── mod.rs
│   │   │   ├── asset_backed_security.rs
│   │   │   ├── mortgage_backed_security.rs
│   │   │   ├── tranche_valuation.rs
│   │   │   ├── structured_note.rs
│   │   │   └── embedded_derivative.rs
│   │   │
│   │   ├── islamic_finance/
│   │   │   ├── mod.rs
│   │   │   ├── sukuk_valuation.rs
│   │   │   ├── murabaha_valuation.rs
│   │   │   ├── ijara_valuation.rs
│   │   │   ├── mudarabah_valuation.rs
│   │   │   └── musharakah_valuation.rs
│   │   │
│   │   ├── digital/
│   │   │   ├── mod.rs
│   │   │   ├── cryptoasset_valuation.rs
│   │   │   ├── stablecoin_valuation.rs
│   │   │   ├── tokenised_security.rs
│   │   │   └── digital_right_valuation.rs
│   │   │
│   │   └── adjustments/
│   │       ├── mod.rs
│   │       ├── credit_valuation_adjustment.rs
│   │       ├── debit_valuation_adjustment.rs
│   │       ├── funding_valuation_adjustment.rs
│   │       ├── collateral_adjustment.rs
│   │       ├── liquidity_adjustment.rs
│   │       └── adjustment_consistency.rs
│   │
│   ├── business/
│   │   ├── mod.rs
│   │   ├── business_valuation.rs
│   │   ├── business_valuation_context.rs
│   │   ├── enterprise_value.rs
│   │   ├── equity_value.rs
│   │   ├── free_cash_flow_to_firm.rs
│   │   ├── free_cash_flow_to_equity.rs
│   │   ├── earnings_normalisation.rs
│   │   ├── working_capital_assumption.rs
│   │   ├── capital_expenditure_assumption.rs
│   │   ├── net_debt_adjustment.rs
│   │   ├── non_operating_asset_adjustment.rs
│   │   ├── minority_interest_adjustment.rs
│   │   ├── control_adjustment.rs
│   │   ├── marketability_adjustment.rs
│   │   ├── adjusted_net_asset_value.rs
│   │   ├── going_concern_basis.rs
│   │   ├── liquidation_basis.rs
│   │   ├── sum_of_parts.rs
│   │   ├── per_share_valuation.rs
│   │   └── business_valuation_result.rs
│   │
│   ├── tangible_assets/
│   │   ├── mod.rs
│   │   ├── tangible_asset_valuation.rs
│   │   ├── condition_adjustment.rs
│   │   ├── location_adjustment.rs
│   │   ├── capacity_adjustment.rs
│   │   ├── remaining_service_potential.rs
│   │   │
│   │   ├── property/
│   │   │   ├── mod.rs
│   │   │   ├── land.rs
│   │   │   ├── residential.rs
│   │   │   ├── commercial.rs
│   │   │   ├── industrial.rs
│   │   │   ├── agricultural.rs
│   │   │   ├── rental_income.rs
│   │   │   ├── development_property.rs
│   │   │   └── comparable_property.rs
│   │   │
│   │   ├── equipment/
│   │   │   ├── mod.rs
│   │   │   ├── machinery.rs
│   │   │   ├── vehicles.rs
│   │   │   ├── aircraft.rs
│   │   │   ├── vessels.rs
│   │   │   ├── computing_equipment.rs
│   │   │   └── industrial_equipment.rs
│   │   │
│   │   ├── infrastructure/
│   │   │   ├── mod.rs
│   │   │   ├── transport_infrastructure.rs
│   │   │   ├── energy_infrastructure.rs
│   │   │   ├── water_infrastructure.rs
│   │   │   ├── communications_infrastructure.rs
│   │   │   └── public_infrastructure.rs
│   │   │
│   │   └── personal_property/
│   │       ├── mod.rs
│   │       ├── household_property.rs
│   │       ├── jewellery.rs
│   │       ├── collectibles.rs
│   │       └── artwork.rs
│   │
│   ├── intangible_assets/
│   │   ├── mod.rs
│   │   ├── intangible_valuation.rs
│   │   ├── intellectual_property.rs
│   │   ├── patents.rs
│   │   ├── trademarks.rs
│   │   ├── copyrights.rs
│   │   ├── software.rs
│   │   ├── licences.rs
│   │   ├── customer_relationships.rs
│   │   ├── contractual_rights.rs
│   │   ├── databases.rs
│   │   ├── technology.rs
│   │   ├── brand_valuation.rs
│   │   ├── royalty_assumption.rs
│   │   ├── contributory_asset_charge.rs
│   │   ├── economic_life.rs
│   │   └── intangible_valuation_result.rs
│   │
│   ├── commodities/
│   │   ├── mod.rs
│   │   ├── commodity_valuation.rs
│   │   ├── quantity_basis.rs
│   │   ├── quality_adjustment.rs
│   │   ├── purity_adjustment.rs
│   │   ├── location_basis.rs
│   │   ├── delivery_adjustment.rs
│   │   ├── precious_metals.rs
│   │   ├── energy.rs
│   │   ├── agricultural_commodities.rs
│   │   ├── industrial_materials.rs
│   │   └── commodity_valuation_result.rs
│   │
│   ├── biological_assets/
│   │   ├── mod.rs
│   │   ├── biological_valuation.rs
│   │   ├── livestock.rs
│   │   ├── crops.rs
│   │   ├── forestry.rs
│   │   ├── aquaculture.rs
│   │   ├── biological_transformation_input.rs
│   │   ├── maturity_adjustment.rs
│   │   ├── expected_yield_input.rs
│   │   └── costs_to_sell.rs
│   │
│   ├── natural_resources/
│   │   ├── mod.rs
│   │   ├── resource_valuation.rs
│   │   ├── mineral_resources.rs
│   │   ├── petroleum_resources.rs
│   │   ├── water_resources.rs
│   │   ├── forestry_resources.rs
│   │   ├── reserve_reference.rs
│   │   ├── extraction_cash_flow.rs
│   │   ├── depletion_assumption.rs
│   │   └── restoration_obligation_input.rs
│   │
│   ├── environmental/
│   │   ├── mod.rs
│   │   ├── environmental_valuation.rs
│   │   ├── carbon_credit.rs
│   │   ├── emission_allowance.rs
│   │   ├── renewable_certificate.rs
│   │   ├── ecosystem_service.rs
│   │   ├── natural_capital.rs
│   │   └── environmental_limitation.rs
│   │
│   ├── public_sector/
│   │   ├── mod.rs
│   │   ├── public_asset_valuation.rs
│   │   ├── current_operational_value.rs
│   │   ├── service_potential.rs
│   │   ├── non_cash_generating_asset.rs
│   │   ├── specialised_public_asset.rs
│   │   ├── heritage_asset.rs
│   │   ├── public_infrastructure.rs
│   │   └── public_sector_limitations.rs
│   │
│   ├── obligations/
│   │   ├── mod.rs
│   │   ├── obligation_valuation.rs
│   │   ├── contractual_obligation.rs
│   │   ├── provision_measurement.rs
│   │   ├── restoration_obligation.rs
│   │   ├── decommissioning_obligation.rs
│   │   ├── guarantee_valuation.rs
│   │   ├── contingent_payment.rs
│   │   ├── settlement_measurement.rs
│   │   ├── fulfilment_measurement.rs
│   │   └── transfer_measurement.rs
│   │
│   ├── actuarial_bridge/
│   │   ├── mod.rs
│   │   ├── actuarial_input_reference.rs
│   │   ├── actuarial_result_reference.rs
│   │   ├── pension_measurement.rs
│   │   ├── insurance_measurement.rs
│   │   ├── annuity_measurement.rs
│   │   ├── employee_benefit_measurement.rs
│   │   └── actuarial_valuation_evidence.rs
│   │
│   ├── recoverability/
│   │   ├── mod.rs
│   │   ├── recoverable_amount.rs
│   │   ├── value_in_use.rs
│   │   ├── fair_value_less_disposal_costs.rs
│   │   ├── net_realisable_value.rs
│   │   ├── recoverability_comparison.rs
│   │   ├── cash_generating_unit_reference.rs
│   │   └── recoverability_evidence.rs
│   │
│   ├── credit_measurement/
│   │   ├── mod.rs
│   │   ├── expected_cash_shortfall.rs
│   │   ├── probability_weighted_measurement.rs
│   │   ├── default_probability_reference.rs
│   │   ├── loss_given_default_reference.rs
│   │   ├── exposure_reference.rs
│   │   ├── recovery_assumption.rs
│   │   └── credit_measurement_result.rs
│   │
│   ├── fair_value/
│   │   ├── mod.rs
│   │   ├── fair_value_context.rs
│   │   ├── principal_market_reference.rs
│   │   ├── advantageous_market_reference.rs
│   │   ├── market_participant_assumption.rs
│   │   ├── orderly_transaction_evidence.rs
│   │   ├── highest_and_best_use_input.rs
│   │   ├── observable_input.rs
│   │   ├── unobservable_input.rs
│   │   ├── input_hierarchy.rs
│   │   ├── hierarchy_assessment.rs
│   │   ├── valuation_technique.rs
│   │   ├── technique_consistency.rs
│   │   └── fair_value_result.rs
│   │
│   ├── adjustments/
│   │   ├── mod.rs
│   │   ├── adjustment.rs
│   │   ├── adjustment_basis.rs
│   │   ├── adjustment_sequence.rs
│   │   ├── adjustment_validation.rs
│   │   ├── currency_adjustment.rs
│   │   ├── inflation_adjustment.rs
│   │   ├── condition_adjustment.rs
│   │   ├── location_adjustment.rs
│   │   ├── liquidity_adjustment.rs
│   │   ├── marketability_adjustment.rs
│   │   ├── control_adjustment.rs
│   │   ├── transaction_cost_input.rs
│   │   ├── transport_cost_input.rs
│   │   └── double_counting_detection.rs
│   │
│   ├── calibration/
│   │   ├── mod.rs
│   │   ├── calibration_request.rs
│   │   ├── calibration_context.rs
│   │   ├── calibration_target.rs
│   │   ├── parameter_bounds.rs
│   │   ├── objective_function.rs
│   │   ├── solver_reference.rs
│   │   ├── convergence_policy.rs
│   │   ├── calibration_result.rs
│   │   ├── calibration_residual.rs
│   │   ├── calibration_failure.rs
│   │   └── calibration_evidence.rs
│   │
│   ├── scenarios/
│   │   ├── mod.rs
│   │   ├── scenario.rs
│   │   ├── scenario_reference.rs
│   │   ├── scenario_input.rs
│   │   ├── scenario_assumptions.rs
│   │   ├── scenario_probability.rs
│   │   ├── scenario_valuation.rs
│   │   ├── probability_weighted_value.rs
│   │   ├── scenario_comparison.rs
│   │   └── scenario_result.rs
│   │
│   ├── sensitivity/
│   │   ├── mod.rs
│   │   ├── sensitivity_request.rs
│   │   ├── parameter_perturbation.rs
│   │   ├── single_parameter.rs
│   │   ├── multiple_parameters.rs
│   │   ├── sensitivity_matrix.rs
│   │   ├── valuation_derivative.rs
│   │   ├── option_greeks_contract.rs
│   │   └── sensitivity_result.rs
│   │
│   ├── uncertainty/
│   │   ├── mod.rs
│   │   ├── uncertainty.rs
│   │   ├── uncertainty_source.rs
│   │   ├── measurement_range.rs
│   │   ├── estimation_error.rs
│   │   ├── numerical_error_bound.rs
│   │   ├── confidence_interval_reference.rs
│   │   ├── model_uncertainty.rs
│   │   ├── input_uncertainty.rs
│   │   ├── uncertainty_propagation.rs
│   │   └── uncertainty_disclosure.rs
│   │
│   ├── numerical/
│   │   ├── mod.rs
│   │   ├── precision_policy.rs
│   │   ├── rounding_boundary.rs
│   │   ├── calculation_context.rs
│   │   ├── numerical_backend_reference.rs
│   │   ├── solver_configuration.rs
│   │   ├── tolerance.rs
│   │   ├── convergence_status.rs
│   │   ├── approximation_evidence.rs
│   │   ├── random_seed_reference.rs
│   │   └── numerical_validation.rs
│   │
│   ├── execution/
│   │   ├── mod.rs
│   │   ├── valuation_engine.rs
│   │   ├── execution_request.rs
│   │   ├── execution_plan.rs
│   │   ├── execution_context.rs
│   │   ├── execution_budget.rs
│   │   ├── execution_checkpoint.rs
│   │   ├── execution_status.rs
│   │   ├── execution_receipt.rs
│   │   ├── cancellation_contract.rs
│   │   ├── batch_valuation.rs
│   │   ├── incremental_valuation.rs
│   │   ├── dependency_tracking.rs
│   │   ├── result_invalidation.rs
│   │   └── execution_failure.rs
│   │
│   ├── results/
│   │   ├── mod.rs
│   │   ├── valuation_amount.rs
│   │   ├── valuation_range.rs
│   │   ├── valuation_breakdown.rs
│   │   ├── valuation_component.rs
│   │   ├── valuation_currency.rs
│   │   ├── valuation_comparison.rs
│   │   ├── valuation_difference.rs
│   │   ├── valuation_explanation.rs
│   │   ├── valuation_warning.rs
│   │   ├── valuation_limitation.rs
│   │   ├── valuation_reference.rs
│   │   └── valuation_result_validation.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_date.rs
│   │   ├── knowledge_date.rs
│   │   ├── calculation_date.rs
│   │   ├── forecast_horizon.rs
│   │   ├── validity_interval.rs
│   │   ├── temporal_consistency.rs
│   │   └── historical_context.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_valuation.rs
│   │   ├── historical_model_reference.rs
│   │   ├── historical_input_snapshot.rs
│   │   ├── historical_assumption_set.rs
│   │   ├── valuation_revision.rs
│   │   ├── valuation_reconstruction.rs
│   │   ├── historical_comparison.rs
│   │   └── restatement_reference.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── valuation_provenance.rs
│   │   ├── input_provenance.rs
│   │   ├── model_provenance.rs
│   │   ├── assumption_provenance.rs
│   │   ├── calculation_lineage.rs
│   │   ├── external_appraisal_evidence.rs
│   │   ├── adjustment_evidence.rs
│   │   ├── verification_evidence.rs
│   │   └── reproducibility_manifest.rs
│   │
│   ├── governance/
│   │   ├── mod.rs
│   │   ├── model_approval_reference.rs
│   │   ├── valuation_approval_reference.rs
│   │   ├── review_requirement.rs
│   │   ├── independent_review_reference.rs
│   │   ├── model_validation_reference.rs
│   │   ├── conflict_of_interest_reference.rs
│   │   ├── override_evidence.rs
│   │   └── governance_status.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── model_registration.rs
│   │   ├── model_lookup.rs
│   │   ├── model_discovery.rs
│   │   ├── capability_index.rs
│   │   ├── version_index.rs
│   │   ├── basis_index.rs
│   │   ├── registry_snapshot.rs
│   │   └── registry_overlay.rs
│   │
│   ├── repository/
│   │   ├── mod.rs
│   │   ├── valuation_reader.rs
│   │   ├── valuation_writer.rs
│   │   ├── model_reader.rs
│   │   ├── assumption_reader.rs
│   │   ├── snapshot_reader.rs
│   │   ├── revision_reader.rs
│   │   ├── query_contract.rs
│   │   ├── pagination_contract.rs
│   │   └── retention_contract.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── offline_valuation_context.rs
│   │   ├── offline_input_snapshot.rs
│   │   ├── offline_model_package.rs
│   │   ├── local_appraisal.rs
│   │   ├── manual_valuation.rs
│   │   ├── availability_status.rs
│   │   └── reconciliation_contract.rs
│   │
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_model_definition.rs
│   │   ├── custom_measurement_basis.rs
│   │   ├── custom_input_schema.rs
│   │   ├── custom_parameter_schema.rs
│   │   ├── custom_model_validation.rs
│   │   └── approved_extension_contract.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── request.rs
│   │   ├── subject.rs
│   │   ├── measurement_basis.rs
│   │   ├── model.rs
│   │   ├── parameters.rs
│   │   ├── assumptions.rs
│   │   ├── market_inputs.rs
│   │   ├── contractual_inputs.rs
│   │   ├── cash_flows.rs
│   │   ├── currency.rs
│   │   ├── units.rs
│   │   ├── temporal.rs
│   │   ├── discount_rate.rs
│   │   ├── growth_rate.rs
│   │   ├── scenarios.rs
│   │   ├── adjustments.rs
│   │   ├── result.rs
│   │   └── validation_report.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_representation.rs
│   │   ├── digest_reference.rs
│   │   ├── signature_envelope.rs
│   │   ├── manifest_validation.rs
│   │   └── integrity_verification.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── valuation_exchange.rs
│   │   ├── appraisal_exchange.rs
│   │   ├── json.rs
│   │   ├── csv.rs
│   │   ├── standards_reference.rs
│   │   ├── import.rs
│   │   └── export.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_business_valuation.rs
│   │   ├── legacy_dcf.rs
│   │   ├── legacy_option_pricing.rs
│   │   ├── legacy_appraisal.rs
│   │   ├── legacy_finance_calculations.rs
│   │   ├── legacy_ifrs_measurements.rs
│   │   ├── legacy_result_mapping.rs
│   │   ├── migration_plan.rs
│   │   └── migration_report.rs
│   │
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── model_update_package.rs
│   │   ├── model_update_manifest.rs
│   │   ├── compatibility_check.rs
│   │   ├── staging.rs
│   │   ├── verification.rs
│   │   ├── activation.rs
│   │   ├── rollback.rs
│   │   └── recovery.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── missing_inputs.rs
│       ├── stale_market_data.rs
│       ├── conflicting_assumptions.rs
│       ├── unsupported_measurement.rs
│       ├── invalid_model_parameters.rs
│       ├── numerical_instability.rs
│       ├── convergence_failure.rs
│       ├── valuation_disagreement.rs
│       ├── incomplete_valuation.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── schemas/
│   │   ├── requests/
│   │   ├── results/
│   │   ├── models/
│   │   ├── assumptions/
│   │   ├── scenarios/
│   │   └── snapshots/
│   ├── model_definitions/
│   │   ├── market/
│   │   ├── income/
│   │   ├── cost/
│   │   ├── financial_instruments/
│   │   ├── business/
│   │   ├── tangible_assets/
│   │   ├── intangible_assets/
│   │   ├── obligations/
│   │   └── public_sector/
│   ├── measurement_basis_definitions/
│   ├── model_capabilities/
│   ├── parameter_schemas/
│   ├── validation_policies/
│   ├── numerical_policies/
│   ├── standards_references/
│   ├── reference_calculations/
│   ├── sample_valuations/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── measurement_bases/
│   ├── model_registry/
│   ├── assumptions/
│   ├── market_approach/
│   ├── income_approach/
│   ├── cost_approach/
│   ├── financial_instruments/
│   ├── business_valuation/
│   ├── tangible_assets/
│   ├── intangible_assets/
│   ├── natural_resources/
│   ├── biological_assets/
│   ├── environmental/
│   ├── public_sector/
│   ├── obligations/
│   ├── fair_value/
│   ├── recoverability/
│   ├── actuarial_integration/
│   ├── numerical_correctness/
│   ├── uncertainty/
│   ├── historical_reproduction/
│   ├── model_governance/
│   ├── security/
│   ├── offline/
│   ├── interoperability/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── foundation/
│   ├── measurement/
│   ├── inputs/
│   ├── assumptions/
│   ├── models/
│   ├── market_approach/
│   ├── income_approach/
│   ├── cost_approach/
│   ├── composite/
│   ├── discounting/
│   ├── curves/
│   ├── debt/
│   ├── equity/
│   ├── credit/
│   ├── derivatives/
│   ├── funds/
│   ├── structured/
│   ├── islamic_finance/
│   ├── digital_assets/
│   ├── business/
│   ├── tangible_assets/
│   ├── intangible_assets/
│   ├── commodities/
│   ├── biological_assets/
│   ├── natural_resources/
│   ├── environmental/
│   ├── public_sector/
│   ├── obligations/
│   ├── actuarial_bridge/
│   ├── recoverability/
│   ├── credit_measurement/
│   ├── fair_value/
│   ├── adjustments/
│   ├── calibration/
│   ├── scenarios/
│   ├── sensitivity/
│   ├── uncertainty/
│   ├── numerical/
│   ├── execution/
│   ├── temporal/
│   ├── historical/
│   ├── provenance/
│   ├── governance/
│   ├── registry/
│   ├── repository/
│   ├── offline/
│   ├── integrity/
│   ├── interoperability/
│   ├── compatibility/
│   ├── concurrency/
│   ├── recovery/
│   ├── conformance/
│   ├── property/
│   ├── fuzz/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── model_resolution.rs
    ├── input_validation.rs
    ├── discounted_cash_flow.rs
    ├── comparable_valuation.rs
    ├── bond_valuation.rs
    ├── option_valuation.rs
    ├── curve_calibration.rs
    ├── scenario_valuation.rs
    ├── sensitivity_analysis.rs
    ├── batch_valuation.rs
    ├── historical_reproduction.rs
    └── concurrent_valuation.rs
```

### 6.1 Structural requirements

The directory structure defines logical ownership, not permission to create independent implementations of the same formula.

For example, discounted cash-flow valuation may be used by business, property, bonds, natural resources and intangible assets. All must consume the same approved present-value primitives.

Likewise, `measurement/replacement_cost.rs` defines the measurement contract, while `approaches/cost/replacement_cost.rs` implements the corresponding valuation technique using shared primitives.

Subject-specific modules shall compose reusable valuation models.

Adding another economic subject must not require rewriting the entire valuation engine.

### 7\. Canonical valuation identity

| Identifier          | Responsibility                           |
| ------------------- | ---------------------------------------- |
| ValuationId         | Permanent valuation identity             |
| ValuationRequestId  | Identifies a particular request          |
| ValuationResultId   | Identifies an execution result           |
| ValuationRevisionId | Identifies an immutable revision         |
| SubjectReference    | References the resource being valued     |
| ModelId             | Identifies a valuation methodology       |
| ModelVersion        | Identifies the exact methodology version |
| AssumptionSetId     | Identifies the assumptions used          |
| ScenarioId          | Identifies a hypothetical scenario       |
| EvidenceId          | References supporting evidence           |
| SnapshotId          | Identifies reproducible valuation inputs |

The crate must reuse approved shared identifier primitives rather than introduce a second generic identity-generation system.

### 8\. Canonical valuation request

The following Rust contracts illustrate the proposed architecture. They are not existing repository APIs.

```rust
#![forbid(unsafe_code)]

pub struct ValuationRequest {
    identity: ValuationRequestId,
    subject: ValuationSubject,
    purpose: ValuationPurpose,
    basis: MeasurementBasisReference,
    context: ValuationContext,
    inputs: ValuationInputSet,
    assumptions: AssumptionSetReference,
    model_policy: ModelSelectionPolicy,
    numerical_policy: NumericalPolicy,
}

pub struct ValuationContext {
    effective_at: ValuationDate,
    known_at: KnowledgeDate,
    currency: CurrencyReference,
    unit_of_account: UnitOfAccount,
    jurisdiction: Option<JurisdictionReference>,
    standards: StandardsReferenceSet,
}

pub trait ValuationModel {
    fn definition(&self) -> &ModelDefinition;

    fn validate(
        &self,
        request: &ValuationRequest,
    ) -> Result<ValidationReport, ValuationError>;

    fn evaluate(
        &self,
        request: &ValidatedValuationRequest,
        context: &CalculationContext,
    ) -> Result<ValuationResult, ValuationError>;
}
```

The execution contract must accept validated, immutable inputs.

Models must not silently retrieve changing market data during execution.

### 9\. Canonical valuation result

```rust
pub struct ValuationResult {
    identity: ValuationResultId,
    request: ValuationRequestId,
    model: ModelReference,
    basis: MeasurementBasisReference,
    outcome: ValuationOutcome,
    breakdown: ValuationBreakdown,
    uncertainty: MeasurementUncertainty,
    evidence: ValuationEvidence,
    limitations: Vec<ValuationLimitation>,
    reproducibility: ReproducibilityManifest,
}
```

A result shall distinguish:

| Outcome       | Meaning                                   |
| ------------- | ----------------------------------------- |
| Determined    | Valid valuation result                    |
| Estimated     | Model-based estimate                      |
| Range         | Defensible range rather than single value |
| Conditional   | Valid only under specified assumptions    |
| Partial       | Some components could not be measured     |
| Indeterminate | Insufficient reliable information         |
| Unsupported   | Requested method is unavailable           |
| Failed        | Calculation could not be completed        |

An indeterminate valuation must never be silently represented as zero.

### 10\. Measurement bases

Vimbai must support multiple valuation bases without confusing them.

| Basis                     | Meaning                                                                              |
| ------------------------- | ------------------------------------------------------------------------------------ |
| Historical cost           | Original acquisition or transaction measurement                                      |
| Amortised cost            | Measurement using applicable contractual cash-flow and amortisation rules            |
| Fair value                | Applicable market-participant-based measurement                                      |
| Market value              | Value under the defined market valuation basis                                       |
| Current cost              | Current cost of an equivalent resource                                               |
| Replacement cost          | Cost of replacing equivalent utility                                                 |
| Reproduction cost         | Cost of reproducing the original resource                                            |
| Net realisable value      | Estimated selling price less applicable completion and selling costs                 |
| Present value             | Discounted future economic amounts                                                   |
| Value in use              | Entity-specific present value under applicable requirements                          |
| Fulfilment value          | Current measurement of resources required to fulfil an obligation                    |
| Settlement value          | Measurement of settlement amounts                                                    |
| Transfer value            | Measurement associated with transferring an obligation                               |
| Liquidation value         | Value under specified liquidation circumstances                                      |
| Recoverable amount        | Measurement under applicable recoverability requirements                             |
| Current operational value | Current measurement of service potential under applicable public-sector requirements |
| Custom basis              | Explicitly defined and approved measurement basis                                    |

Accounting shall determine which basis is required.

Valuation shall execute the applicable measurement methodology.

Historical cost must come from authoritative transaction evidence. Valuation must not invent an acquisition cost.

### 11\. Multiple legitimate values for the same asset

Consider a machine owned by a manufacturing organisation.

### Illustrative machine valuation

Hypothetical amounts in USD

Historical cost

$100,000

Carrying amount

$65,000

Market-based estimate

$72,000

Value in use

$85,000

Replacement cost

$120,000

Liquidation estimate

$45,000

Carrying amount is supplied by Accounting. Other values are illustrative measurements, not interchangeable accounting amounts.

All these amounts may legitimately coexist.

The Valuation crate must not overwrite one measurement with another merely because a newer value is available.

### 12\. Market approach

The market approach shall estimate value using relevant market observations and comparable economic resources.

Its capabilities shall include comparable transaction analysis, trading multiples, comparable asset selection, quality adjustments, location adjustments and documented reconciliation of comparable evidence.

For example:

V = M \\times X

Where:

* is the estimated value.

* is an applicable market multiple.

* is the corresponding financial or economic measure.

The multiple and measure must be semantically compatible.

An enterprise-value-to-EBITDA multiple must not be applied to net income as though it were a price-to-earnings multiple.

### 12.1 Comparable validation

Comparable resources shall be evaluated according to their industry, size, geography, financial condition, economic characteristics, transaction date, market conditions and applicable ownership rights.

Missing comparables must not cause the system to invent a default multiple.

This directly addresses the verified hardcoded 10x and 15x defaults in the existing business valuation source.

### 13\. Income approach

The income approach shall determine value using expected future economic benefits or obligations.

Supported techniques shall include discounted cash flow, dividend discount models, direct capitalisation, residual income, excess earnings, relief from royalty and other approved techniques.

A general discounted cash-flow model is:

V=\\sum_{t=1}^{n}\\frac{CF_t}{(1+r)^t}
+\\frac{TV_n}{(1+r)^n}

The Valuation crate shall own the model semantics, cash-flow selection and interpretation of the result.

Financial Mathematics shall own the reusable discounting arithmetic.

### 13.1 Illustrative discounted cash-flow valuation

### Discounted cash-flow model

Illustrative annual cash flows with a perpetual-growth terminal valueFirst-year cash flow (USD)

Discount rate

10%

Annual growth rate

3%

Explicit forecast period

5 years

Estimated present value

### $142,857.14

Forecast cash flows

$40,026

Discounted terminal value

$102,831.14

● Forecast period● Terminal value

Educational demonstration using browser arithmetic. Production valuation must use approved numerical contracts and explicit precision policies.

Production models must also support irregular dates, negative cash flows, changing discount rates, multiple currencies, non-perpetual resources and alternative terminal-value methods.

### 14\. Cost approach

The cost approach shall estimate value using the cost of obtaining equivalent economic utility or service potential.

A simplified depreciated replacement-cost model may be expressed as:

V=RC-D_p-D_f-D_e

Where:

| Variable | Meaning                            |
| -------- | ---------------------------------- |
|          | Replacement cost                   |
|          | Physical deterioration adjustment  |
|          | Functional obsolescence adjustment |
|          | Economic obsolescence adjustment   |

These adjustments must not be counted twice.

Valuation-related deterioration and obsolescence adjustments are not automatically equivalent to accounting depreciation.

Accounting and Assets shall retain responsibility for depreciation schedules and asset lifecycle management.

### 15\. Composite valuation

Several valuation methods may be appropriate for the same economic subject.

The system shall support explicit reconciliation of their results.

### Illustrative composite valuation

Explicit example weights, not mandatory production defaults

Discounted cash flow

$120,000

Requested weight: 40%

Market comparables

$100,000

Requested weight: 40%

Dividend discount

$90,000

Requested weight: 20%

Reconciled value using renormalised weights

### $106,000

DCF

40.00%

Comparables

40.00%

Dividend discount

20.00%

Renormalisation is one possible explicit policy. It must not be applied when the missing methodology makes the composite result unreliable.

The existing fixed-weight behaviour must be corrected through a documented reconciliation policy.

### 16\. Discount rates and cost of capital

The crate shall support valuation-specific selection and validation of discount rates.

| Rate or adjustment   | Purpose                              |
| -------------------- | ------------------------------------ |
| Risk-free rate       | Applicable time-value reference      |
| Cost of equity       | Required equity return               |
| Cost of debt         | Applicable financing cost            |
| WACC                 | Weighted cost of capital             |
| Credit spread        | Applicable credit-related adjustment |
| Liquidity adjustment | Applicable liquidity consideration   |
| Inflation adjustment | Nominal and real consistency         |
| Currency adjustment  | Consistency with cash-flow currency  |
| Term structure       | Time-dependent discount rates        |

A conventional WACC expression is:

WACC=
\\frac{E}{D+E}R_e+
\\frac{D}{D+E}R_d(1-T)

The applicability of the tax adjustment and capital structure must be established.

The crate must not hardcode a universal required return, tax rate, capital structure or growth rate.

Financial Mathematics shall supply the arithmetic; Valuation shall supply the methodology and consistency rules.

### 17\. Curves and model calibration

Market Data owns published curves and observed market inputs.

Valuation shall construct model curves using those inputs.

### Observed and calibrated yield curves

Hypothetical annual yields

Supported curve families shall include yield, discount, forward, inflation, credit and commodity forward curves.

Generic interpolation, optimisation and numerical solving shall be delegated to approved mathematical components.

Calibration results must preserve objective functions, parameters, convergence status, residuals, tolerances and model versions.

A failed calibration must not silently produce a successful valuation.

### 18\. Bond valuation

Valuation shall support fixed-rate, floating-rate, zero-coupon, inflation-linked, callable, puttable, convertible, perpetual and other registered debt instruments.

A conventional fixed-rate bond model is:

P=\\sum_{t=1}^{n}\\frac{C}{(1+y)^t}
+\\frac{F}{(1+y)^n}

Financial Instruments shall supply contractual terms.

Market Data shall supply relevant yields, quotations and curves.

Financial Mathematics shall calculate discount factors and contractual financial arithmetic.

Valuation shall determine the resulting instrument value under the requested methodology.

### Fixed-rate bond valuation

Illustrative annual coupon payments and redemption at parFace value (USD)

Coupon rate

5%

Required yield

7%

Years to maturity

5

Estimated bond value

### $918.00

Trading below par under these assumptionsProduction models must additionally support settlement dates, accrued interest, day-count conventions, contractual options and irregular payments.

### 19\. Equity valuation

The crate shall support listed and unlisted equity instruments.

| Method                   | Application                                   |
| ------------------------ | --------------------------------------------- |
| Observable market price  | Applicable listed equity                      |
| Dividend discount        | Dividend-generating equity                    |
| Discounted cash flow     | Expected economic benefits                    |
| Residual income          | Earnings relative to required capital returns |
| Price-to-earnings        | Comparable earnings-based measurement         |
| Price-to-book            | Comparable net-asset measurement              |
| Adjusted net asset value | Asset-based measurement                       |
| Sum of parts             | Businesses with separable operations          |
| Liquidation basis        | Applicable liquidation circumstances          |

Financial Instruments and Equity shall own share classes, voting rights, ownership quantities and corporate actions.

Valuation shall measure the economic interest represented by those rights.

### 20\. Derivative valuation

The architecture shall support recognised valuation models for derivatives.

| Instrument             | Model families                                      |
| ---------------------- | --------------------------------------------------- |
| Currency forwards      | Interest-rate parity and curve-based methods        |
| Commodity forwards     | Forward curves and cost-of-carry methods            |
| Futures                | Applicable market and model-based pricing           |
| European options       | Black-Scholes, Black-76 and other applicable models |
| American options       | Lattice and numerical exercise models               |
| Bermudan options       | Applicable discrete-exercise models                 |
| Interest-rate swaps    | Discounted contractual legs                         |
| Currency swaps         | Multi-currency discounted contractual legs          |
| Credit derivatives     | Credit-event and recovery-based models              |
| Structured derivatives | Composed and simulation-based models                |

The existing `calculations/market_risk/src/options.rs` must be reconciled with this architecture.

There must be one authoritative option-pricing implementation for each supported methodology.

Risk may consume model sensitivities, but it must not maintain a competing Black-Scholes implementation.

### 21\. Business valuation

The crate shall support valuation of businesses of every size.

This includes sole traders, partnerships, private companies, public companies, multinational groups, cooperatives and other economically measurable organisations.

### 21.1 Enterprise-to-equity reconciliation

Illustrative business valuation — USD

Enterprise value

+$1,000,000

Add: excess cash

+$150,000

Add: non-operating assets

+$50,000

Less: financial debt

−$300,000

Less: applicable other claims

−$50,000

Estimated equity value

### $850,000

The actual adjustments depend on the valuation definition, ownership structure and applicable methodology.

Merger execution, capital allocation, acquisition financing and corporate restructuring shall remain with the existing specialist components.

### 22\. Tangible asset valuation

Valuation shall support physical assets without becoming an asset register.

| Asset                 | Applicable techniques                                 |
| --------------------- | ----------------------------------------------------- |
| Land                  | Comparable transactions and other appropriate methods |
| Buildings             | Market, income and cost approaches                    |
| Machinery             | Market and depreciated replacement cost               |
| Vehicles              | Comparable and condition-adjusted measurement         |
| Aircraft              | Market and income approaches                          |
| Ships                 | Market and income approaches                          |
| Computers             | Market and replacement cost                           |
| Household possessions | Comparable or replacement-cost estimates              |
| Jewellery             | Material, quality and market-based approaches         |
| Artwork               | Specialist appraisal and comparable evidence          |

Assets shall own physical asset identities, ownership, locations, maintenance records and lifecycle events.

Valuation shall consume authorised references and measurements.

### 23\. Intangible asset valuation

The architecture shall support patents, copyrights, trademarks, licences, software, databases, technology, brands and contractual economic rights.

| Method                  | Purpose                                                         |
| ----------------------- | --------------------------------------------------------------- |
| Relief from royalty     | Value associated with avoiding royalty payments                 |
| Excess earnings         | Economic benefits attributable to an intangible asset           |
| With-and-without        | Difference between economic outcomes with and without the asset |
| Replacement cost        | Cost of replacing equivalent functionality                      |
| Reproduction cost       | Cost of reproducing the asset                                   |
| Comparable transactions | Relevant market evidence                                        |
| Income approach         | Expected future economic benefits                               |

A calculated intangible value does not automatically establish that the asset qualifies for accounting recognition.

Accounting must apply the relevant recognition criteria.

### 24\. Commodity valuation

Commodity valuation must account for quantity, measurement units, quality, purity, location, currency, delivery terms and market context.

For example:

V=Q\\times P\\times A

Where is the compatible quantity, is the applicable unit price and represents a justified adjustment.

### Illustrative gold valuation

Gross mass (grams)

Gold purity

91.6%

Hypothetical price per troy ounce (USD)

Pure gold content

### 91.600 g

Estimated metal value

### $7,362.52

Not a live gold quotation. Excludes fabrication premiums, refining costs and other applicable adjustments.

The production implementation must obtain unit conversion from Units, commodity characteristics from Commodities and observed prices from Market Data.

### 25\. Biological asset valuation

The crate shall support appropriate measurement of livestock, crops, forests, aquaculture and other biological resources.

Relevant inputs may include maturity, quantity, quality, expected yield, market prices, biological transformation, harvest timing and costs to sell.

The Valuation crate must not implement agricultural production management, livestock registers or biological growth prediction engines.

It shall consume authorised biological and operational inputs from the relevant components.

### 26\. Natural resource valuation

Natural resource valuation shall accommodate mineral resources, petroleum, water, forests and other economically measurable natural resources.

Models may consume independently established resource quantities, extraction forecasts, expected operating costs, market prices, restoration obligations and economic life assumptions.

Geological reserve estimation must remain with qualified specialist processes.

Valuation must not fabricate resource reserves or treat unverified geological estimates as established facts.

### 27\. Environmental valuation

The crate shall support valuation of environmental instruments and resources where reliable methods exist.

These may include carbon credits, emission allowances, renewable energy certificates, natural capital and ecosystem services.

The architecture must distinguish tradable financial or contractual rights from broader economic or social estimates.

An estimated ecosystem-service value is not automatically a recognised financial asset.

### 28\. Public-sector valuation

Vimbai must support governments, municipalities, public institutions and international organisations.

Public assets may provide service potential without generating direct cash flows.

| Public asset         | Relevant measurement approaches               |
| -------------------- | --------------------------------------------- |
| Roads                | Current operational value and cost approaches |
| Bridges              | Replacement and service-potential measurement |
| Hospitals            | Applicable operational and cost measurement   |
| Schools              | Service-potential measurement                 |
| Water infrastructure | Current operational and cost measurement      |
| Public transport     | Market, cost or service-based measurement     |
| Heritage assets      | Applicable specialist methods and limitations |
| Government land      | Applicable market or operational measurement  |
| Public utilities     | Income, cost and service-based measurement    |

Public-sector valuation must not be restricted to private-sector profit-generating methodologies.

Applicable IPSAS and national public-sector requirements shall be selected through Accounting and Standards.

### 29\. Liability and obligation valuation

Valuation shall measure economic obligations without owning the obligation lifecycle.

Supported subjects shall include loans, guarantees, contractual payments, restoration obligations, decommissioning obligations, provisions and contingent payments.

The relevant liability or contract component shall supply authoritative obligations.

Valuation shall calculate the applicable measurement using validated assumptions and cash flows.

Accounting shall decide recognition, classification and presentation.

### 30\. Actuarial integration

The proposed Actuarial foundation shall own specialised actuarial mathematics.

| Actuarial supplies             | Valuation consumes              |
| ------------------------------ | ------------------------------- |
| Mortality assumptions          | Expected benefit payments       |
| Survival probabilities         | Life-contingent cash flows      |
| Longevity calculations         | Pension measurement inputs      |
| Claims distributions           | Insurance measurement inputs    |
| Actuarial projections          | Future obligation cash flows    |
| Probability-weighted estimates | Applicable valuation components |

Valuation shall not implement its own mortality tables, insurance risk engine or pension administration system.

It shall provide reusable valuation composition and result contracts.

### 31\. Recoverability and impairment measurement

Valuation shall support calculations required to determine recoverable amounts and other recoverability measurements.

For applicable IAS 36 measurements:

RA=\\max(VIU,FVLCD)

Where:

* is recoverable amount.

* is value in use.

* is fair value less costs of disposal.

For example, if value in use is $85,000 and fair value less costs of disposal is $78,000, the recoverable amount is $85,000.

If the carrying amount is $100,000, Accounting may determine an impairment of $15,000, subject to the applicable requirements.

Valuation supplies the measurement. Accounting determines recognition, allocation, reversal and posting.

### 32\. Net realisable value

The crate shall support net realisable value measurement using:

NRV=SP-CC-SC

Where is estimated selling price, is applicable completion cost and is applicable selling cost.

Inventory shall supply quantities and inventory-related information.

Accounting shall determine whether and how the resulting measurement affects inventory carrying amounts.

Valuation must not duplicate FIFO, weighted-average inventory costing or inventory movement recording.

### 33\. Credit measurement

Valuation may consume credit-risk inputs to measure expected cash shortfalls and credit-adjusted economic values.

Risk shall own default probability, loss severity, exposure modelling and other credit-risk estimation responsibilities.

Accounting shall determine the applicable expected-credit-loss framework, including staging and recognition requirements.

Valuation shall provide reusable measurement contracts for probability-weighted cash flows and discounting.

The crate must not independently implement a second IFRS 9 accounting engine.

### 34\. Fair-value architecture

The architecture shall support measurement under applicable fair-value requirements.

| Input hierarchy | Meaning                                                                   |
| --------------- | ------------------------------------------------------------------------- |
| Level 1         | Applicable unadjusted quoted prices in active markets for identical items |
| Level 2         | Other applicable observable inputs                                        |
| Level 3         | Significant unobservable inputs                                           |

The hierarchy concerns valuation inputs, not a simple ranking of the names of valuation methods.

A model-based valuation may use observable inputs. A market approach may require significant unobservable adjustments.

The crate shall preserve:

* Applicable market identification.

* Market-participant assumptions.

* Orderly transaction evidence.

* Observable and unobservable inputs.

* Significant adjustments.

* Valuation technique.

* Input hierarchy assessment.

* Measurement uncertainty.

* Applicable limitations.

Accounting shall own the resulting disclosure and reporting obligations.

### 35\. Exact monetary and numerical architecture

The actual repository already contains:

```rust
pub struct Money(BigDecimal);
```

The existing Money implementation supports arbitrary-precision decimal amounts and string-based JSON serialisation.

Valuation must reuse this authoritative monetary representation.

| Numerical subject        | Required treatment                                    |
| ------------------------ | ----------------------------------------------------- |
| Monetary amounts         | Existing Money contracts                              |
| Prices                   | Validated decimal and quotation semantics             |
| Interest rates           | Validated rate primitives                             |
| Growth rates             | Explicit decimal or approved numerical representation |
| Quantities               | Units-compatible quantity contracts                   |
| Discount factors         | Approved mathematical primitives                      |
| Probabilities            | Validated probability representation                  |
| Transcendental functions | Approved approximation algorithms                     |
| Numerical solvers        | Explicit tolerances and convergence evidence          |
| Simulation results       | Reproducible statistical contracts                    |
| Final monetary outputs   | Documented precision and rounding boundaries          |

Arbitrary-precision decimal arithmetic does not make every valuation mathematically exact.

Division, logarithms, exponentials, normal distributions, simulation and optimisation may require approximations.

Vimbai must explicitly distinguish exact arithmetic from numerical approximation.

The existing six-decimal monetary wire boundary must not become an arbitrary six-decimal restriction on internal valuation calculations.

### 36\. Numerical convergence and stability

Every iterative model shall declare its numerical requirements.

| Requirement                        | Behaviour                        |
| ---------------------------------- | -------------------------------- |
| Absolute tolerance                 | Explicitly configured            |
| Relative tolerance                 | Explicitly configured            |
| Iteration budget                   | Resource-aware and configurable  |
| Precision policy                   | Explicit and versioned           |
| Convergence                        | Verified before success          |
| Non-convergence                    | Typed failure                    |
| Overflow or representation failure | Typed failure                    |
| Invalid domain                     | Reject invalid inputs            |
| Numerical instability              | Diagnostic evidence              |
| Approximation                      | Disclose applicable error bounds |

No arbitrary hardcoded solver limits shall be introduced as universal business restrictions.

Defensive execution budgets remain mandatory.

### 37\. Assumption governance

Assumptions are among the most important components of a defensible valuation.

Every material assumption shall have an identity, value, semantic type, source, effective date, applicable scope, version, justification and approval reference where required.

| Assumption      | Example                           |
| --------------- | --------------------------------- |
| Revenue growth  | Documented forecast               |
| Discount rate   | Approved cost-of-capital estimate |
| Inflation       | Published or projected inflation  |
| Useful life     | Asset-specific estimate           |
| Residual value  | Supported terminal estimate       |
| Credit recovery | Risk-provided assumption          |
| Commodity price | Market observation or forecast    |
| Mortality       | Actuarial reference               |
| Liquidity       | Documented market adjustment      |
| Royalty rate    | Comparable licence evidence       |

Hardcoded assumptions inherited from the existing business valuation implementation must be replaced by explicit inputs.

An assumption is not a market observation.

A forecast is not an observed historical fact.

### 38\. Scenario valuation

Valuation shall support hypothetical scenarios supplied by users or authorised components.

### Illustrative business valuation scenarios

Hypothetical values in USDScenarios are hypothetical outcomes, not observed market values or guaranteed forecasts.

Risk shall own enterprise stress-testing policies and scenario-generation methodologies.

Valuation shall execute supported valuation models against supplied scenarios.

Probability-weighted values shall require validated probabilities and compatible measurement contexts.

### 39\. Sensitivity analysis

Valuation shall support measurement of how results change when material model inputs change.

For example, the value of a business may be sensitive to both discount rates and terminal growth.

### Perpetuity sensitivity matrix

Illustrative value = next-period cash flow ÷ (discount rate − growth rate)Next-period cash flow (USD)

| Rate / Growth | 0%        | 1%         | 2%         | 3%         | 4%         |
| ------------- | --------- | ---------- | ---------- | ---------- | ---------- |
| 8%            | $125,000  | $142,857.1 | $166,666.7 | $200,000   | $250,000   |
| 10%           | $100,000  | $111,111.1 | $125,000   | $142,857.1 | $166,666.7 |
| 12%           | $83,333.3 | $90,909.1  | $100,000   | $111,111.1 | $125,000   |
| 14%           | $71,428.6 | $76,923.1  | $83,333.3  | $90,909.1  | $100,000   |
| 16%           | $62,500   | $66,666.7  | $71,428.6  | $76,923.1  | $83,333.3  |

Production sensitivity calculations shall preserve the original model, changed assumptions and applicable numerical precision.

The crate shall support single-parameter, multi-parameter and model-derivative sensitivities.

Portfolio-wide exposure aggregation and risk interpretation remain with Risk.

### 40\. Measurement uncertainty

A valuation must not communicate unjustified certainty.

### Illustrative valuation uncertainty

Illustrative broader range

$60,000–$140,000

Illustrative narrower range

$80,000–$120,000

These are hypothetical uncertainty ranges, not statistically established confidence intervals.

The system shall distinguish input uncertainty, model uncertainty, numerical approximation error, scenario variation and statistically calculated confidence intervals.

Fixed percentage ranges must not be described as statistical confidence intervals without supporting methodology.

### 41\. Model registry and extensibility

Every valuation model shall be independently identifiable and versioned.

| Model metadata      | Requirement                                     |
| ------------------- | ----------------------------------------------- |
| Model identity      | Permanent identifier                            |
| Model version       | Immutable version reference                     |
| Supported subjects  | Applicable resource categories                  |
| Measurement bases   | Compatible bases                                |
| Input schema        | Required and optional inputs                    |
| Parameter schema    | Valid parameter types                           |
| Mathematical domain | Supported numerical conditions                  |
| Dependencies        | Approved calculation components                 |
| Verification        | Reference test evidence                         |
| Limitations         | Known model restrictions                        |
| Governance status   | Approved, experimental, deprecated or withdrawn |
| Compatibility       | Applicable historical and current consumers     |

Adding a new model shall not require changing unrelated models.

Declarative custom model definitions may compose approved operations.

Arbitrary executable code must not be loaded into the trusted valuation engine merely because a user supplies a custom model.

### 42\. Historical valuation architecture

Every valuation must distinguish its effective date, knowledge date, calculation date, model version and input snapshot.

Consider a historical property valuation performed using information available on 31 December.

A subsequent market observation published in January must not silently enter the original December valuation.

Vimbai shall support both:

* Reproduction of the original valuation using information available at that time.

* A new historical-date valuation using subsequently available information, clearly identified as such.

These are separate valuation results.

### 43\. Reproducibility manifest

Every authoritative valuation shall preserve sufficient information to reproduce its result.

```text
ValuationReproducibilityManifest
├── Valuation identity
├── Valuation revision
├── Subject reference
├── Measurement basis
├── Model identity
├── Model version
├── Effective date
├── Knowledge date
├── Calculation date
├── Market data snapshot
├── Contractual input references
├── Financial information references
├── Assumption set revision
├── Standards references
├── Numerical backend reference
├── Precision policy
├── Solver configuration
├── Simulation seed, where applicable
├── Adjustment evidence
├── Calculation lineage
└── Integrity references
```

Reproduction must not require querying the latest market data.

It must use the original retained inputs and compatible model implementation.

Where licensing or lawful retention restrictions prevent complete reproduction, the limitation must be disclosed.

### 44\. Valuation execution architecture

Valuation request

Subject, purpose, date and measurement basis

Input resolution

Immutable market, contractual and financial information

Validation

Check identities, assumptions, units and applicability

Model selection

Resolve an approved methodology and version

Execution planning

Determine required calculations and resource budgets

Model evaluation

Use approved mathematical primitives

Result verification

Check numerical stability and measurement invariants

Evidence generation

Preserve inputs, assumptions, limitations and lineage

Valuation result

Return the measurement to the authorised consumer

The engine shall support individual, batch and incremental valuations.

Background execution, worker scheduling and distributed job management shall remain with approved runtime infrastructure.

### 45\. Continuous valuation and reporting

Vimbai shall support valuation and financial reporting at any supported minute, hour, day, month or year without requiring a traditional period-close process before information becomes available.

Transaction entered

Market data updated

Dependency evaluation

Identify affected valuation results

Incremental valuation

Recalculate affected measurements only

Accounting and reporting

Apply authorised measurement and presentation requirements

Updated report views

Authorised postings, if required

Continuous availability of information must not eliminate legitimate accounting period controls, approvals or required closing adjustments.

A new market price may trigger a new valuation without requiring a new ledger entry.

### 46\. Ledger Core non-duplication

The actual Ledger Core implementation exposes double-entry validation, hash-chain integrity and reversal functionality.

Valuation shall not implement any of the following:

| Responsibility                    | Owner                                    |
| --------------------------------- | ---------------------------------------- |
| Journal entry creation rules      | Accounting and application orchestration |
| Debit and credit validation       | Ledger Core                              |
| Journal balancing                 | Ledger Core                              |
| Financial transaction ordering    | Ledger infrastructure                    |
| Ledger hash chains                | Ledger Core                              |
| Financial transaction reversals   | Ledger Core                              |
| Authoritative account balances    | Ledger infrastructure                    |
| Financial transaction atomicity   | Ledger and storage infrastructure        |
| Financial transaction idempotency | Ledger and application infrastructure    |
| Ledger recovery                   | Ledger and storage infrastructure        |

Valuation results may be referenced by authorised accounting operations.

They must not directly mutate authoritative financial balances.

A valuation is evidence of a measurement. It is not itself a financial transaction.

### 47\. Accounting integration

| Accounting requirement     | Valuation contribution                        |
| -------------------------- | --------------------------------------------- |
| Initial measurement        | Applicable measurement calculation            |
| Subsequent measurement     | Updated economic measurement                  |
| Fair-value accounting      | Fair-value result and supporting evidence     |
| Asset impairment           | Recoverability measurement                    |
| Inventory write-down       | Net realisable value                          |
| Financial instruments      | Applicable instrument measurement             |
| Lease accounting           | Supporting present-value calculations         |
| Provisions                 | Supporting obligation measurement             |
| Employee benefits          | Actuarial-supported measurement               |
| Business combinations      | Supporting asset and liability measurements   |
| Foreign-currency reporting | Compatible currency measurement inputs        |
| Public-sector reporting    | Operational and service-potential measurement |

Accounting shall retain recognition, derecognition, classification, measurement selection, journal construction, disclosures and financial statement presentation.

### 48\. Market Data integration

Market Data shall supply observations such as exchange rates, bond prices, equity quotations, commodity prices, interest rates, benchmark values, published curves and economic indicators.

Valuation shall consume immutable references to those observations.

It must not independently implement market data providers, streaming connections, market observation registries or historical price databases.

| Market Data                    | Valuation                       |
| ------------------------------ | ------------------------------- |
| Observed bond price            | Bond valuation                  |
| Published yield curve          | Calibrated discount curve       |
| Observed volatility            | Option pricing                  |
| Published property transaction | Comparable property valuation   |
| Commodity quotation            | Commodity holding measurement   |
| Published inflation            | Inflation-adjusted valuation    |
| Observed exchange rate         | Compatible currency measurement |

### 49\. Financial Mathematics integration

The proposed Financial Mathematics crate shall own reusable financial algorithms.

| Mathematical capability       | Owner                 |
| ----------------------------- | --------------------- |
| Present value                 | Financial Mathematics |
| Future value                  | Financial Mathematics |
| Compound interest             | Financial Mathematics |
| Annuity arithmetic            | Financial Mathematics |
| Effective-interest arithmetic | Financial Mathematics |
| Discount factors              | Financial Mathematics |
| Financial rate conversions    | Financial Mathematics |
| Yield-solving primitives      | Financial Mathematics |
| Valuation methodology         | Valuation             |
| Model input interpretation    | Valuation             |
| Economic measurement result   | Valuation             |

Generic statistical and numerical algorithms shall be placed in their approved foundation rather than duplicated in both crates.

The existing `dcf.rs`, `irr.rs` and `time_value.rs` implementations must be reconciled accordingly.

### 50\. Risk integration

Risk shall consume valuation results, sensitivities and model evidence.

Valuation shall not own enterprise risk limits, value-at-risk, expected shortfall, credit portfolio management, liquidity risk policies or regulatory capital calculations.

The two components must share one approved pricing implementation where risk calculations depend on instrument values.

### 51\. Investment and Treasury integration

Investment shall own portfolios, holdings, acquisition decisions, investment performance and portfolio management.

Treasury shall own funding, liquidity, hedging, debt management and cash management.

Valuation shall provide the applicable economic measurements to both components.

A bond valuation model shall be reusable by Personal, Investment, Treasury, Accounting and Government without separate implementations for each Book or domain.

### 52\. Standards integration

The crate shall accommodate applicable valuation and measurement requirements through versioned references.

| Framework                         | Relevant scope                                                |
| --------------------------------- | ------------------------------------------------------------- |
| International Valuation Standards | General valuation methodologies and professional requirements |
| IFRS 13                           | Fair-value measurement                                        |
| IFRS 9                            | Financial instrument measurement                              |
| IFRS 3                            | Business combination measurement                              |
| IAS 2                             | Inventory measurement                                         |
| IAS 16                            | Property, plant and equipment                                 |
| IAS 36                            | Asset impairment                                              |
| IAS 38                            | Intangible assets                                             |
| IAS 40                            | Investment property                                           |
| IAS 41                            | Agriculture                                                   |
| IAS 19                            | Employee benefits                                             |
| IAS 37                            | Provisions and related obligations                            |
| IFRS 16                           | Leases                                                        |
| IFRS 17                           | Insurance contracts                                           |
| IPSAS 41                          | Public-sector financial instruments                           |
| IPSAS 46                          | Public-sector measurement                                     |
| AAOIFI                            | Applicable Islamic finance requirements                       |
| National frameworks               | Jurisdiction-specific requirements                            |

Standards shall own authoritative framework metadata and version references.

Accounting shall determine applicability.

Valuation shall implement the approved measurement capabilities without reproducing entire standards or embedding undocumented regulatory interpretations.

### 53\. Offline-first valuation

An offline device shall be able to perform supported valuations using locally available models and retained information.

| Operation                                           | Internet required?                            |
| --------------------------------------------------- | --------------------------------------------- |
| Discounted cash-flow valuation                      | No                                            |
| Manual asset appraisal                              | No                                            |
| Bond valuation with supplied inputs                 | No                                            |
| Historical valuation reproduction                   | No, if required inputs and model are retained |
| Household asset estimation                          | No                                            |
| Business valuation with local financial information | No                                            |
| Scenario valuation                                  | No                                            |
| Sensitivity analysis                                | No                                            |
| Local model validation                              | No                                            |
| Acquisition of new remote market observations       | Yes, unless obtained through offline import   |

The system must identify stale or missing market inputs.

It must not pretend that an offline valuation incorporates live market information.

### 54\. Vimbai Intelligence integration

Valuation shall provide deterministic, explainable information to Vimbai Intelligence.

| Intelligence capability                | Valuation contribution                       |
| -------------------------------------- | -------------------------------------------- |
| Detect unusual asset values            | Historical valuation comparison              |
| Detect unrealistic forecasts           | Assumption validation                        |
| Identify valuation disagreements       | Model reconciliation                         |
| Explain changes in wealth              | Valuation breakdown                          |
| Detect potential impairment indicators | Recoverability-related evidence              |
| Identify missing inputs                | Valuation diagnostics                        |
| Explain financial sensitivity          | Sensitivity results                          |
| Detect stale valuations                | Temporal and dependency information          |
| Assist purchasing decisions            | Comparable and replacement-cost measurements |
| Assist investment analysis             | Instrument valuation results                 |

Intelligence must not silently invent assumptions, replace missing evidence or approve its own recommendations.

### 55\. Multimodal and OCR+ integration

Multimodal and OCR+ may extract candidate valuation inputs from appraisals, property documents, asset registers, financial statements, supplier quotations, insurance reports, historical books and other evidence.

Valuation shall validate the extracted information before use.

An externally supplied appraisal shall preserve its author reference, date, methodology, applicable qualifications, evidence and limitations.

The crate shall not implement document recognition or OCR algorithms.

### 56\. Security and model governance

| Threat                              | Required protection                                     |
| ----------------------------------- | ------------------------------------------------------- |
| Manipulated valuation inputs        | Input validation and provenance                         |
| Fabricated market prices            | Market Data verification                                |
| Unauthorised assumption changes     | Existing access control and approval infrastructure     |
| Malicious model packages            | Authenticated packages and approved execution contracts |
| Numerical denial of service         | Configurable execution budgets                          |
| Cross-tenant data leakage           | Existing tenancy isolation                              |
| Historical result tampering         | Immutable revisions and integrity references            |
| Unauthorised model replacement      | Versioned activation and approval                       |
| Hidden model assumptions            | Explicit assumption contracts                           |
| Biased or manipulated comparables   | Selection evidence and independent review               |
| Confidential financial data leakage | Existing security and data protection infrastructure    |

The crate shall enforce:

```rust
#![forbid(unsafe_code)]
```

It shall not duplicate cryptographic algorithms, key management, authentication, RBAC, ABAC or zero-trust enforcement.

Governance references shall record approval evidence, not create an independent access-control engine.

### 57\. Concurrency and resilience

Valuation must support concurrent execution without inconsistent results.

| Failure or concurrency condition     | Required behaviour                           |
| ------------------------------------ | -------------------------------------------- |
| Market data changes during execution | Continue using the pinned input snapshot     |
| Model updated during execution       | Continue using the pinned model version      |
| Assumption set changed               | Preserve original execution assumptions      |
| Duplicate valuation request          | Apply approved request idempotency semantics |
| Worker failure                       | Recover through approved runtime contracts   |
| Calculation cancelled                | Preserve explicit cancellation status        |
| One model fails in a batch           | Isolate the failed calculation               |
| Storage unavailable                  | Do not falsely report durable completion     |
| Resource budget exceeded             | Return a typed failure                       |
| One organisation fails               | Do not affect unrelated organisations        |

Valuation calculations shall be isolated from authoritative ledger mutation.

### 58\. Scalability architecture

Offline mobile

Household assets, manual valuations and lightweight financial models

Desktop

Business valuations, investment analysis and scenario comparisons

Self-hosted server

Organisation-wide valuation services and historical reproduction

Enterprise

Large asset registers, financial portfolios and concurrent calculations

Distributed infrastructure

Partitioned workloads, federated models and independently administered organisations

The crate must not assume unlimited memory, permanent internet access or continuous electricity.

Large valuation requests shall support incremental processing, streaming input, bounded memory, cancellation and configurable execution budgets.

No arbitrary hardcoded limits shall restrict the number of assets, instruments, currencies, models, organisations or valuation scenarios.

Actual hardware and representation limits must be handled explicitly.

### 59\. Valuation dependency tracking

Every valuation shall identify its dependencies.

```text
BusinessValuation
├── Financial statement snapshot
├── Revenue assumptions
├── Operating margin assumptions
├── Capital expenditure assumptions
├── Working capital assumptions
├── Discount curve
├── Terminal value methodology
└── Currency conversion references
```

When one dependency changes, the application may invalidate affected derived valuation results.

Unrelated valuations must not be unnecessarily recalculated.

Historical approved valuations must remain preserved.

### 60\. Storage and persistence boundaries

Valuation shall define database-neutral repository contracts.

These contracts shall support immutable results, model versions, assumption sets, historical queries, snapshots, revisions, pagination and retention policies.

SQLite, PostgreSQL and other approved database implementations shall remain within the appropriate storage adapters.

The crate shall not implement its own database engine, general-purpose cache, event bus or synchronisation protocol.

### 61\. Error architecture

```text
ValuationError
├── UnknownValuation
├── UnknownSubject
├── UnknownModel
├── UnknownModelVersion
├── UnknownMeasurementBasis
├── UnknownAssumptionSet
├── UnknownScenario
├── UnknownCurrency
├── UnsupportedSubject
├── UnsupportedMeasurementBasis
├── UnsupportedModel
├── IncompatibleModel
├── InvalidRequest
├── InvalidSubject
├── InvalidInput
├── InvalidParameter
├── InvalidAssumption
├── InvalidCashFlow
├── InvalidDiscountRate
├── InvalidGrowthRate
├── InvalidProbability
├── InvalidQuantity
├── InvalidCurrency
├── InvalidUnit
├── InvalidTimestamp
├── InvalidForecastHorizon
├── InvalidAdjustment
├── InvalidComparable
├── InvalidWeight
├── InvalidNumericalPolicy
├── MissingInput
├── MissingMarketObservation
├── MissingContractualInformation
├── MissingFinancialInformation
├── MissingAssumption
├── MissingEvidence
├── StaleMarketObservation
├── ConflictingInputs
├── ConflictingAssumptions
├── IncompatibleCashFlows
├── CurrencyMismatch
├── UnitMismatch
├── TemporalMismatch
├── DivisionByZero
├── InvalidMathematicalDomain
├── NumericalInstability
├── CalibrationFailure
├── ConvergenceFailure
├── ApproximationToleranceExceeded
├── IndeterminateValuation
├── IncompleteValuation
├── ResourceBudgetExceeded
├── ExecutionCancelled
├── ModelNotApproved
├── LicensingRestriction
├── IntegrityFailure
├── StorageFailure
├── SnapshotUnavailable
└── CompatibilityFailure
```

Errors must be typed, machine-readable, localisable and suitable for deterministic handling.

Missing values, invalid assumptions and failed calculations must never silently become successful zero-valued results.

### 62\. Integration with every Vimbai Book

| Book                       | Valuation capabilities                                   |
| -------------------------- | -------------------------------------------------------- |
| Personal                   | Personal wealth, investments and possessions             |
| Household                  | Household assets and replacement-cost estimates          |
| Community                  | Community property and shared economic resources         |
| Sole Trader                | Business equipment, inventory and enterprise estimates   |
| Company                    | Business, assets, liabilities and financial instruments  |
| Government                 | Infrastructure, public assets and public obligations     |
| Nonprofit                  | Donated assets and applicable economic resources         |
| Financial Institution      | Financial instruments and sophisticated valuation models |
| International Organisation | Multi-currency and multi-jurisdiction measurement        |
| Agricultural organisation  | Biological assets and commodities                        |
| Future Books               | Reusable valuation capabilities                          |

Adding another Book must not require rewriting Valuation.

Commercial feature entitlements shall remain outside this foundation.

### 63\. Migration of existing Vimbai functionality

### 63.1 Existing capital valuation crate

```text
rust/crates/calculations/capital_valuation/
```

The existing crate should be preserved during migration.

| Existing file            | Proposed responsibility reconciliation                               |
| ------------------------ | -------------------------------------------------------------------- |
| valuation.rs             | Extract reusable business valuation methodologies into Valuation     |
| dcf.rs                   | Separate financial mathematics from valuation and project decisions  |
| appraisal.rs             | Reconcile reusable appraisal methodologies                           |
| time_value.rs            | Reconcile with Financial Mathematics                                 |
| irr.rs                   | Reconcile with Financial Mathematics                                 |
| payback.rs               | Reconcile with financial calculation and capital budgeting ownership |
| capital_budgeting.rs     | Retain specialist investment decision workflows                      |
| capital_returns.rs       | Retain or reconcile capital performance calculations                 |
| allocation.rs            | Retain specialist capital allocation responsibilities                |
| acquisition_financing.rs | Retain corporate finance responsibilities                            |
| corporate_events.rs      | Retain specialist corporate-event responsibilities                   |
| growth.rs                | Reconcile forecast and growth calculation ownership                  |
| merger.rs                | Retain merger analysis and orchestration                             |
| risk_return.rs           | Reconcile Risk and Investment responsibilities                       |
| queued.rs                | Reconcile execution with runtime infrastructure                      |
| lib.rs                   | Preserve public compatibility while migrating consumers              |

These destinations are proposed ownership decisions. The entire contents of each listed file must be audited before extraction.

### 63.2 Existing option pricing

```text
rust/crates/calculations/market_risk/src/options.rs
```

Required migration includes validated option types, corrected temporal semantics, explicit numerical policies, authoritative monetary outputs and shared pricing models.

Risk shall retain risk interpretation and aggregation.

### 63.3 Existing Finance calculations

```text
domains/finance/src/
├── discounting.rs
├── internal_rate_return.rs
├── net_present_value.rs
└── payback_period.rs
```

These services must consume authoritative shared financial mathematics and valuation contracts rather than independently implement competing calculation engines.

Existing API behaviour must be preserved where correct. Incorrect behaviour must be explicitly corrected and documented.

### 63.4 Existing IFRS calculations

```text
calculations/ifrs/src/
├── instruments.rs
├── provisions.rs
├── lease_accounting.rs
└── share_based.rs
```

Accounting-specific requirements shall remain within Accounting and approved IFRS components.

Reusable valuation models and mathematical primitives shall be consolidated.

No accounting rule shall be silently removed during migration.

### 64\. Fundamental invariants

| Invariant             | Mandatory guarantee                                       |
| --------------------- | --------------------------------------------------------- |
| Identity              | Every valuation is independently identifiable             |
| Subject integrity     | The correct economic subject is measured                  |
| Basis integrity       | The measurement basis is explicit                         |
| Model integrity       | Exact model version is preserved                          |
| Numerical correctness | Approved arithmetic and precision policies                |
| Assumption integrity  | Material assumptions are explicit                         |
| Temporal correctness  | No unintended future information                          |
| Currency correctness  | Compatible currency semantics                             |
| Unit correctness      | Compatible measurement units                              |
| Determinism           | Reproducible execution under declared numerical contracts |
| Uncertainty           | Limitations remain visible                                |
| Missing data          | No fabricated substitutions                               |
| Revision integrity    | Previous valuations remain identifiable                   |
| Provenance            | Results trace back to inputs and methods                  |
| Security              | Authorised scope and isolation                            |
| Recovery              | Failed calculations preserve committed state              |
| Non-duplication       | Shared calculation ownership is respected                 |
| Ledger integrity      | Valuation cannot silently modify financial records        |

### 65\. Testing and verification

| Test suite          | Required coverage                                |
| ------------------- | ------------------------------------------------ |
| Measurement bases   | Correct distinctions and applicability           |
| Money precision     | Large, small and high-precision amounts          |
| Discounting         | Regular and irregular cash flows                 |
| Business valuation  | DCF, comparables and dividend models             |
| Composite valuation | Missing methods and weight reconciliation        |
| Bonds               | Coupon, maturity and quotation conventions       |
| Options             | Reference prices and numerical edge cases        |
| Derivatives         | Contractual and curve consistency                |
| Curves              | Calibration and interpolation policies           |
| Property            | Comparable and income-based methods              |
| Commodities         | Quantity, quality and currency consistency       |
| Intangibles         | Royalty and economic-benefit models              |
| Public sector       | Service-potential measurements                   |
| Recoverability      | Correct measurement composition                  |
| Assumptions         | Invalid, conflicting and missing assumptions     |
| Numerical           | Convergence and approximation tolerances         |
| Scenarios           | Probability and scenario consistency             |
| Sensitivity         | Parameter perturbation correctness               |
| Historical          | Reproduction from pinned inputs                  |
| Offline             | Execution without internet                       |
| Concurrency         | Immutable execution snapshots                    |
| Security            | Malicious inputs and unauthorised model packages |
| Recovery            | Interrupted execution and persistence failures   |
| Property testing    | Mathematical and structural invariants           |
| Fuzz testing        | Invalid model and input representations          |
| Scale testing       | Large portfolios and valuation batches           |
| Integration         | Existing Vimbai calculation and domain consumers |

Verification shall include independently calculated reference examples, regression tests for inherited defects and differential testing against approved reference implementations.

Performance claims must be supported by measured benchmarks.

### 66\. Proposed implementation sequence

| Phase | Required work                                            |
| ----- | -------------------------------------------------------- |
| V1    | Complete repository governance inspection                |
| V2    | Audit existing valuation and calculation implementations |
| V3    | Audit every existing valuation consumer                  |
| V4    | Reconcile the nine preceding common foundation designs   |
| V5    | Establish authoritative dependency ownership             |
| V6    | Define valuation identity and subject contracts          |
| V7    | Define measurement bases                                 |
| V8    | Establish exact numerical contracts                      |
| V9    | Establish immutable input and assumption contracts       |
| V10   | Implement model registry                                 |
| V11   | Consolidate reusable market approach                     |
| V12   | Consolidate reusable income approach                     |
| V13   | Implement cost approach                                  |
| V14   | Correct composite valuation behaviour                    |
| V15   | Reconcile discounting and financial mathematics          |
| V16   | Implement curve construction contracts                   |
| V17   | Implement debt valuation                                 |
| V18   | Implement equity valuation                               |
| V19   | Reconcile existing option pricing                        |
| V20   | Implement remaining derivative valuation families        |
| V21   | Implement business valuation                             |
| V22   | Implement tangible asset valuation                       |
| V23   | Implement intangible asset valuation                     |
| V24   | Implement commodity valuation                            |
| V25   | Implement biological and natural resource valuation      |
| V26   | Implement environmental valuation                        |
| V27   | Implement public-sector measurement                      |
| V28   | Implement obligation measurement                         |
| V29   | Establish actuarial integration                          |
| V30   | Implement recoverability measurement                     |
| V31   | Implement fair-value contracts                           |
| V32   | Implement calibration and numerical diagnostics          |
| V33   | Implement scenario and sensitivity contracts             |
| V34   | Implement uncertainty representation                     |
| V35   | Implement historical reproduction                        |
| V36   | Implement provenance and governance references           |
| V37   | Implement offline and repository contracts               |
| V38   | Migrate existing capital valuation consumers             |
| V39   | Migrate Finance and Risk consumers                       |
| V40   | Integrate Accounting and reporting                       |
| V41   | Verify Ledger Core isolation                             |
| V42   | Complete concurrency, recovery and scale verification    |
| V43   | Complete independent acceptance assessment               |

No existing working functionality shall be removed before replacement contracts, compatibility and verification are established.

### 67\. Acceptance targets

| Metric                                               | Target                                  |
| ---------------------------------------------------- | --------------------------------------- |
| Approved valuation model contract coverage           | 100%                                    |
| Material assumption traceability                     | 100%                                    |
| Authoritative monetary output compliance             | 100%                                    |
| Historical model version identification              | 100%                                    |
| Reproducibility under retained execution contracts   | 100%                                    |
| Applicable reference-model tests                     | 100% passing                            |
| Numerical tolerance compliance                       | 100% of successful supported executions |
| Silent invalid-input substitutions                   | 0                                       |
| Fabricated market observations                       | 0                                       |
| Undocumented default valuation assumptions           | 0                                       |
| Unauthorised model replacements                      | 0                                       |
| Unintended historical result overwrites              | 0                                       |
| Duplicate financial mathematics engines              | 0                                       |
| Duplicate accounting engines                         | 0                                       |
| Duplicate Ledger Core implementations                | 0                                       |
| Unsafe crate-owned Rust                              | 0                                       |
| Arbitrary hardcoded economic-resource limits         | 0                                       |
| Mandatory commercial valuation provider dependencies | 0                                       |

These are acceptance targets, not achieved implementation results.

No valuation engine can guarantee that every estimate equals the eventual transaction price. Acceptance must measure methodological correctness, input integrity, numerical accuracy and transparent limitations.

### 68\. Individual file design requirements

Every proposed file shall have its own design contract before being considered implementation-ready.

| Section             | Required information                       |
| ------------------- | ------------------------------------------ |
| PURPOSE             | Reason for existence                       |
| STATUS              | Design and implementation readiness        |
| SCOPE               | Owned responsibilities                     |
| NON_SCOPE           | Explicitly excluded responsibilities       |
| PUBLIC_CONTRACTS    | Types and interfaces                       |
| DEPENDENCIES        | Approved dependencies                      |
| INVARIANTS          | Correctness guarantees                     |
| DATA_MODEL          | Canonical representation                   |
| ALGORITHMS          | Complete calculation behaviour             |
| FORMULAE            | Applicable mathematical expressions        |
| MODEL_ASSUMPTIONS   | Required assumptions                       |
| MODEL_APPLICABILITY | Valid economic and mathematical conditions |
| NUMERICAL_SEMANTICS | Precision and approximation policies       |
| TEMPORAL_SEMANTICS  | Effective and knowledge dates              |
| ERROR_SEMANTICS     | Failure behaviour                          |
| SECURITY            | Trust boundaries                           |
| CONCURRENCY         | Concurrent execution guarantees            |
| RESOURCE_MANAGEMENT | Configurable execution budgets             |
| PROVENANCE          | Input and calculation evidence             |
| UNCERTAINTY         | Estimation limitations                     |
| INTEROPERABILITY    | External representations                   |
| COMPATIBILITY       | Existing consumer requirements             |
| VERIFICATION        | Tests and reference evidence               |
| ACCEPTANCE_CRITERIA | Completion requirements                    |
| FREEZE_CRITERIA     | Conditions for stable contracts            |

Empty modules, placeholder algorithms, invented assumptions and fabricated successful results shall not satisfy acceptance.

### 69\. D4 design readiness checklist

### Valuation design acceptance

0/32

### 0%

Complete repository governance inspection

Complete existing valuation source audit

Complete valuation consumer audit

Reconcile all common foundation designs

Approve acyclic dependency graph

Canonical valuation identities

Measurement basis contracts

Exact monetary and numerical contracts

Input snapshot architecture

Assumption governance

Model registry and versioning

Market approach specifications

Income approach specifications

Cost approach specifications

Composite valuation specifications

Financial instrument model specifications

Business valuation specifications

Physical and intangible asset specifications

Public-sector valuation specifications

Obligation and actuarial integration

Fair-value measurement contracts

Recoverability contracts

Calibration and convergence specifications

Uncertainty and sensitivity contracts

Historical reproduction

Security and model governance

Offline and persistence contracts

Accounting integration

Ledger Core isolation

Existing calculation migration plan

Individual file design contracts

Independent verification and D4 assessment

Future acceptance checklist. Manually selecting an item does not establish independent verification.

### 70\. Expanded common foundation architecture

Valuation becomes the tenth specialist common foundation discussed.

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
│
├── valuation/
│   ├── Cargo.toml
│   ├── README.md
│   ├── VALUATION-DESIGN.md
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

This is the proposed expanded architecture, not the current implemented repository tree.

### 71\. Progress across the 15 common foundations

Foundation design coverage, including this document

### 10 of 15 — 66.7%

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

Design drafted

Financial Mathematics

Remaining

Actuarial

Remaining

Economic Events

Remaining

Contracts

Remaining

Statistics

Remaining

Nine design documents are verified in the repository. Valuation is drafted here. This is design coverage, not implementation or production-readiness progress.

### 72\. Repository verification and outstanding work

| Verification item                            | Status                     |
| -------------------------------------------- | -------------------------- |
| Actual repository accessed                   | Verified                   |
| Repository commit pinned                     | Verified                   |
| Common directory inspected                   | Complete directory listing |
| Nine preceding design documents              | Verified present           |
| Valuation directory                          | Not present                |
| Capital Valuation directory                  | Complete directory listing |
| Capital Valuation Cargo manifest             | Fully inspected            |
| Existing business valuation source           | Partially inspected        |
| Existing DCF source                          | Partially inspected        |
| Existing option pricing source               | Partially inspected        |
| Existing Money implementation                | Partially inspected        |
| Ledger Core public interface                 | Fully inspected            |
| Finance directory                            | Complete directory listing |
| IFRS calculations directory                  | Complete directory listing |
| Market Risk directory                        | Complete directory listing |
| Market Data design document                  | Partially inspected        |
| Repository AGENTS.md                         | Partially inspected        |
| Complete source and consumer audit           | Outstanding                |
| Individual file specifications               | Outstanding                |
| International model conformance verification | Outstanding                |
| Complete dependency reconciliation           | Outstanding                |
| D4 certification                             | Not achieved               |
| Repository modifications                     | None                       |

The proposed package name, directory structure, model ownership, numerical contracts, migration destinations and execution architecture are design decisions introduced in this document.

The repository contains substantial existing valuation functionality, but its complete implementation has not yet been inspected. Therefore, this document is a comprehensive repository-grounded proposed architecture, not a frozen D4 implementation specification.

### 73\. Ultimate institutional architecture

Currency

What monetary denomination exists?

Financial Instruments

What contractual instrument exists?

Units

How is the quantity measured?

Commodities

What economic resource exists?

Jurisdiction

What territorial or legal context applies?

Calendar

When does the measurement apply?

Classification

How is the resource categorised?

Standards

Which authoritative requirements apply?

Market Data

What economic conditions were observed?

Valuation

What is the resource or obligation worth under a specified basis?

Financial Mathematics

How are the required financial amounts calculated?

Statistics

How are uncertainty and statistical relationships calculated?

Actuarial

How are life-contingent and insurance-related quantities calculated?

Accounting

How should the measurement be recognised and reported?

Ledger Core

How is authoritative financial recording protected?

### 74\. Ultimate objective

The `vimbai_valuation` crate shall enable Vimbai to determine defensible economic measurements for individuals, households, businesses, governments, financial institutions and international organisations.

It shall accommodate existing and future financial instruments, physical resources, intangible assets, contractual rights, economic obligations and other measurable economic subjects.

It shall operate from a single offline mobile device to distributed institutional infrastructure while preserving monetary correctness, historical reproducibility, model transparency, numerical stability, privacy, security and resilience.

The architecture shall remain extensible without arbitrary hardcoded business limits and without requiring a separate valuation engine for each industry, jurisdiction, currency, Book or organisation.

Market Data owns what was observed. Financial Mathematics owns the reusable calculations. Valuation determines what something is worth under a specified measurement basis. Accounting determines how that measurement is recognised. Ledger Core protects authoritative financial recording.

This separation is essential to making Vimbai powerful, maintainable and dependable across generations.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/valuation/VALUATION-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/valuation/VALUATION-DESIGN.md#L7). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: Valuation evidence records an observation cutoff distinct from later corrections; accepted historical result metadata is not rewritten by later observation availability. See [V05](VALUATION-ACCEPTANCE-166.md#v05) (proposed NotRun).

File-specific proposed acceptance (NotRun): V05: freeze a synthetic valuation observation at edition E1, add a correction E2 after the cutoff, and assert the historical evidence reference remains E1 while a new scenario links E2.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns shared valuation evidence types.

## Does not own

This file does not own securities execution, external settlement, statutory verification or authoritative journal posting.

## Invariants

Revision 41 source observation at 2187ba166dcc (blob 3b1e0352940bf0e44552fb998ffdd1cf564eca36): Valuation contracts have a Common design; capital valuation formulas are in Calculations.
Proposed protected behavior: Store comparable method, assumptions, uncertainty and observation cut independently of downstream recognition. No provider logic in Common.

## Integration

```text
authorized observations and versioned assumptions
   ↓
shared valuation evidence types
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

Proposed acceptance IDs IV04, IV05, IV06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---



### Rev166: Valuation file-level implementation readiness

The pinned map contains 701 Rust paths. This overlay adds the remaining 701 colocated contracts and preserves original source and design content. [Acceptance and compatibility](VALUATION-ACCEPTANCE-166.md) documents the qualified boundary; new acceptance is NotRun. This area remains design-only. No source or workflow changed.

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
| FC-381 | `approaches/cost.rs` | `approaches/cost/cost_approach.rs`, `approaches/cost/cost_approach_result.rs` |
| FC-382 | `approaches/income.rs` | `approaches/income/income_approach.rs`, `approaches/income/discounted_cash_flow.rs` |
| FC-383 | `approaches/market.rs` | `approaches/market/market_approach.rs`, `approaches/market/comparable_validation.rs` |
| FC-386 | `history/reproduction.rs` | `historical/valuation_reconstruction.rs`, `historical/historical_input_snapshot.rs`, `provenance/reproducibility_manifest.rs` |
| FC-387 | `inputs/evidence.rs` | `inputs/input_set.rs`, `inputs/input_validation.rs`, `inputs/missing_input.rs`, `assumptions/assumption_set.rs` |
| FC-389 | `measurement/hierarchy.rs` | `fair_value/hierarchy_assessment.rs`, `fair_value/input_hierarchy.rs` |
| FC-391 | `measurement/recoverable.rs` | `recoverability/recoverable_amount.rs`, `recoverability/recoverability_comparison.rs` |
| FC-393 | `methods/registry.rs` | `registry/model_lookup.rs`, `registry/version_index.rs` |
| FC-396 | `pricing/options.rs` | `financial_instruments/derivatives/options/` |
| FC-398 | `results/quantisation.rs` | `numerical/rounding_boundary.rs`, `results/valuation_amount.rs` |
| FC-400 | `uncertainty/sensitivity.rs` | `sensitivity/parameter_perturbation.rs`, `sensitivity/sensitivity_result.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Black-Scholes | `financial_instruments/derivatives/options/` here owns option models. It takes the normal distribution from Statistics |
| Discounting | Financial Mathematics does the arithmetic. `discounting/` here chooses the rate and records why |
| Built-in multiples and weights | The defaults in today's code (10, 15, 12%, 5% and 40/40/20) do not move here. A missing input makes the method unavailable |
| Actuarial results | `actuarial_bridge/` holds them as supplied evidence. There is no dependency on Actuarial |
| Uncertain results | If the proven bounds round to different amounts, no single amount is given |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `recoverability/recoverable_amount.rs` | `measurement/recoverable_amount.rs` |
| `recoverability/net_realisable_value.rs` | `measurement/net_realisable_value.rs` |
| `recoverability/value_in_use.rs` | `measurement/value_in_use.rs` |
| `approaches/cost/replacement_cost.rs` | `measurement/replacement_cost.rs` |
| `approaches/cost/reproduction_cost.rs` | `measurement/reproduction_cost.rs` |
| `assumptions/market_participant_assumption.rs` | `fair_value/market_participant_assumption.rs` |
| `measurement/current_operational_value.rs` | `public_sector/current_operational_value.rs` |
| `adjustments/marketability_adjustment.rs` | `business/marketability_adjustment.rs` |
| `adjustments/marketability_adjustment.rs` | `approaches/market/marketability_adjustment.rs` |
| `adjustments/control_adjustment.rs` | `business/control_adjustment.rs` |
| `adjustments/liquidity_adjustment.rs` | `financial_instruments/adjustments/liquidity_adjustment.rs` |
| `adjustments/location_adjustment.rs` | `tangible_assets/location_adjustment.rs` |
| `adjustments/condition_adjustment.rs` | `tangible_assets/condition_adjustment.rs` |

### Still open

- Users of today's built-in defaults must supply their own figures before the old code can go.

No test named in this design has been run.
