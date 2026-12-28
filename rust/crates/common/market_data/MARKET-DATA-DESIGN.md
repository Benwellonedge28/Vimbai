**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Market Data Infrastructure

### Comprehensive design document for `common/market_data/`

The proposed `vimbai_market_data` crate shall become Vimbai's authoritative common foundation for representing, acquiring through adapters, normalising, validating, discovering, referencing and historically reproducing financial, monetary, commodity, economic and other market observations.

It shall support everything from an individual manually recording an exchange rate on an offline mobile device to an international financial institution consuming multiple real-time market data streams across distributed infrastructure.

Vimbai must not be permanently dependent on a particular stock exchange, central bank, commercial data provider, currency, country, financial institution or internet connection.

The Market Data crate shall provide reliable observations and their associated evidence without duplicating Currency, Financial Instruments, Commodities, Units, Classification, Standards, Valuation, Financial Mathematics, Accounting, Investment, Treasury, Risk or Ledger Core.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Repository Manager and inspected the current common directory.

| Property                | Verified or proposed information                                        |
| ----------------------- | ----------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                  |
| Inspected commit        | 5dee2ba5ac2c3365464422ec540243aaed6d05e4                                |
| Proposed directory      | rust/crates/common/market_data/                                         |
| Proposed package        | vimbai_market_data                                                      |
| Design document         | MARKET-DATA-DESIGN.md                                                   |
| Architecture layer      | Common foundation                                                       |
| Implementation language | Safe Rust                                                               |
| Target design readiness | D4                                                                      |
| Deployment              | Offline, mobile, desktop, self-hosted, cloud, distributed and federated |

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

All eight previously discussed common foundation design documents are now present in the repository, including Standards.

The `common/market_data/` directory does not yet exist at the inspected commit. The preceding eight specialist common directories contain design documents rather than independent Rust implementations.

The existing `common/src/fx.rs` is particularly important because Market Data must integrate with existing exchange-rate functionality instead of creating a competing implementation.

[Inspect the verified common directory](https://github.com/Benwellonedge28/Vimbai/tree/5dee2ba5ac2c3365464422ec540243aaed6d05e4/rust/crates/common).

### 1.2 Verified existing implementation

The repository already contains several components that use market prices, exchange rates and financial observations.

| Existing component                           | Verified responsibility                                                    |
| -------------------------------------------- | -------------------------------------------------------------------------- |
| common/src/fx.rs                             | Exact-decimal exchange differences and accounting translation calculations |
| domains/treasury/src/foreign_exchange.rs     | Spot exchange-rate table, currency conversion and hedging calculations     |
| domains/finance/src/investment_monitoring.rs | Investment holdings, prices and portfolio performance                      |
| kernel/ledger-core/src/lib.rs                | Double-entry validation, hash-chain integrity and reversals                |
| calculations/market_risk/                    | Existing workspace member for market-risk calculations                     |
| calculations/treasury_fx/                    | Existing workspace member for treasury and FX calculations                 |
| calculations/capital_valuation/              | Existing workspace member for capital valuation                            |
| platform/integrations/                       | Existing integration infrastructure                                        |
| platform/offline-sync/                       | Existing offline synchronisation infrastructure                            |
| platform/cache/                              | Existing caching infrastructure                                            |
| adapters/database/                           | Existing database adapter infrastructure                                   |

The last seven entries are verified workspace members; their complete internal implementations have not yet been audited for this design.

### 1.3 Important weaknesses identified in existing code

The current Treasury foreign-exchange service contains a fixed exchange-rate table:

```rust
const SPOT: &[(&str, &str)] = &[
    ("USD", "1"),
    ("EUR", "0.92"),
    ("GBP", "0.79"),
    ("ZWL", "15.5"),
    ("ZAR", "18.5"),
    ("BWP", "13.6"),
    ("KES", "152"),
    ("NGN", "1600"),
    ("GHS", "15.2"),
    ("CNY", "7.25"),
    ("JPY", "149.5"),
];
```

These are values found in the repository, not verified current exchange rates.

| Existing behaviour                                          | Required architectural improvement                                      |
| ----------------------------------------------------------- | ----------------------------------------------------------------------- |
| Eleven hardcoded currencies                                 | Support every registered currency pair where observations are available |
| Fixed exchange rates                                        | Introduce sourced, timestamped observations                             |
| USD as the sole table base                                  | Support arbitrary base and quote currencies                             |
| No observation history in the service                       | Preserve historical market observations                                 |
| No source identity in the table                             | Require provider and provenance references                              |
| No freshness metadata                                       | Distinguish current, delayed, historical and stale observations         |
| Invalid decimal helper can return zero                      | Return explicit validation errors                                       |
| Exchange-rate output rounded to six places                  | Preserve original observation precision internally                      |
| Amount output rounded to two places                         | Apply appropriate monetary and reporting precision policies             |
| Investment portfolio queries use a fixed 2,000-record limit | Reconcile with paginated, scalable storage queries                      |

The existing `common/src/fx.rs` also contains accounting-specific rules for choosing closing, average and historical exchange rates.

Those rules must not be duplicated inside Market Data. Market Data shall supply the observations; Accounting shall determine which rates are appropriate under the applicable accounting requirements.

### 1.4 Repository evidence

* [Existing foreign-exchange service](https://github.com/Benwellonedge28/Vimbai/blob/5dee2ba5ac2c3365464422ec540243aaed6d05e4/rust/crates/domains/treasury/src/foreign_exchange.rs)

* [Existing common FX calculations](https://github.com/Benwellonedge28/Vimbai/blob/5dee2ba5ac2c3365464422ec540243aaed6d05e4/rust/crates/common/src/fx.rs)

* [Investment monitoring implementation](https://github.com/Benwellonedge28/Vimbai/blob/5dee2ba5ac2c3365464422ec540243aaed6d05e4/rust/crates/domains/finance/src/investment_monitoring.rs)

* [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/5dee2ba5ac2c3365464422ec540243aaed6d05e4/rust/crates/kernel/ledger-core/src/lib.rs)

* [Rust workspace manifest](https://github.com/Benwellonedge28/Vimbai/blob/5dee2ba5ac2c3365464422ec540243aaed6d05e4/rust/Cargo.toml)

* [Repository engineering constitution](https://github.com/Benwellonedge28/Vimbai/blob/5dee2ba5ac2c3365464422ec540243aaed6d05e4/AGENTS.md)

### 2\. Institutional purpose

Market Data shall become Vimbai's universal infrastructure for answering questions about observable economic conditions.

It shall answer questions such as:

* What was the exchange rate between two currencies at a particular time?

* What was the quoted price of a financial instrument?

* What interest rates were published by a central bank?

* What was the market price of gold, maize, electricity or crude oil?

* What was the published inflation rate?

* Which market data provider supplied an observation?

* Was an observation independently verified, delayed, estimated or manually entered?

* What market information was available when a financial decision was made?

* Has an observation subsequently been corrected?

* Can historical financial calculations be reproduced using the original market observations?

The crate shall support both financial and non-financial economic observations.

Market Data shall own observations about economic conditions, not the economic assets, financial transactions or accounting decisions themselves.

### 3\. Fundamental design objectives

| Objective            | Mandatory requirement                                             |
| -------------------- | ----------------------------------------------------------------- |
| Universality         | Support markets and economic observations worldwide               |
| Independence         | No mandatory dependence on a commercial provider                  |
| Sovereignty          | Independently administered market data infrastructure             |
| Offline-first        | Previously acquired observations remain available offline         |
| Real-time support    | Support streaming observations where available                    |
| Historical integrity | Preserve original observations and corrections                    |
| Exactness            | Preserve financial decimal precision                              |
| Determinism          | Reproduce historical data resolution                              |
| Traceability         | Every observation has identifiable provenance                     |
| Extensibility        | Add providers and observation types without redesign              |
| Scalability          | Support individual observations through billions of observations  |
| Resilience           | Provider failures must not disable unrelated Vimbai functionality |
| Privacy              | Protect private and organisation-specific observations            |
| Interoperability     | Support standard market data exchange formats                     |
| Licensing            | Respect provider distribution and usage restrictions              |
| Security             | Authenticate sources and validate untrusted data                  |
| Modularity           | Avoid duplication of existing components                          |
| Portability          | Support different hardware and deployment environments            |
| Longevity            | Preserve historical market identities and data semantics          |
| Safety               | Safe Rust throughout crate-owned implementation                   |

### 4\. Architectural responsibility boundaries

### 4.1 Authoritative ownership

| Responsibility                          | Authoritative component                              |
| --------------------------------------- | ---------------------------------------------------- |
| Currency identity                       | Currency                                             |
| Financial instrument identity           | Financial Instruments                                |
| Commodity identity                      | Commodities                                          |
| Measurement units                       | Units                                                |
| Jurisdiction identity                   | Jurisdiction                                         |
| Trading calendars and business dates    | Calendar                                             |
| Market classification                   | Classification                                       |
| Market data standards references        | Standards                                            |
| Market observation identity             | Market Data                                          |
| Exchange-rate observations              | Market Data                                          |
| Financial instrument price observations | Market Data                                          |
| Commodity price observations            | Market Data                                          |
| Published economic indicators           | Market Data                                          |
| Market data source metadata             | Market Data                                          |
| Observation quality and freshness       | Market Data                                          |
| Historical observation resolution       | Market Data                                          |
| Observed benchmark values               | Market Data                                          |
| Published yield curves                  | Market Data                                          |
| Constructed valuation curves            | Valuation or Financial Mathematics                   |
| Financial arithmetic                    | Financial Mathematics and existing shared primitives |
| Monetary arithmetic                     | Existing authoritative Money implementation          |
| Fair-value determination                | Valuation                                            |
| Accounting measurement basis            | Accounting                                           |
| Portfolio holdings                      | Investment and existing Finance components           |
| Treasury operations                     | Treasury                                             |
| Financial risk calculations             | Risk and existing calculation components             |
| Statistical methodology                 | Statistics                                           |
| Network connections                     | Integration adapters                                 |
| Database persistence                    | Storage infrastructure                               |
| General-purpose caching                 | Platform Cache                                       |
| Synchronisation transport               | Offline Sync                                         |
| Authentication and authorisation        | Security and access control                          |
| Financial recording                     | Ledger Core and Ledger Services                      |

### 4.2 Conceptual architecture

External and internal sources

Central banks · Exchanges · Statistical authorities · Commercial providers · Organisations · Manual observations

Integration adapters

Connections · Authentication · Transport · Provider-specific protocols

### vimbai_market_data

Observations

Normalisation

Validation

Source registry

Quality

Time series

Historical data

Resolution

Provenance

Streaming contracts

Snapshots

Licensing

Valuation

Financial Mathematics

Accounting

Treasury

Investment

Risk

Statistics

Intelligence

Application orchestration

Authorised financial operations, Ledger Core and reporting

Market Data must not import Accounting, Treasury, Investment or Ledger Core.

Those components may consume its public observation contracts through approved dependency and orchestration boundaries.

### 5\. Universal market data coverage

The crate shall accommodate all reliably documented markets and observation categories.

| Category              | Observations                                                |
| --------------------- | ----------------------------------------------------------- |
| Foreign exchange      | Spot, bid, ask, reference, fixing and forward rates         |
| Money markets         | Interbank rates, short-term rates, deposit rates            |
| Fixed income          | Bond prices, quoted yields, spreads                         |
| Equity markets        | Share prices, bids, offers, volumes                         |
| Derivatives           | Futures prices, option premiums, swap quotations            |
| Investment funds      | Published NAVs and unit prices                              |
| Commodities           | Physical and exchange-traded commodity prices               |
| Precious metals       | Gold, silver, platinum and other metals                     |
| Energy                | Electricity, petroleum, natural gas and other energy prices |
| Agriculture           | Crops, livestock and agricultural inputs                    |
| Real estate           | Observed transaction prices and published indices           |
| Digital assets        | Cryptoasset and tokenised instrument prices                 |
| Environmental markets | Carbon credits and emission allowances                      |
| Freight and logistics | Freight rates and transportation indices                    |
| Labour markets        | Published wages and employment indicators                   |
| Macroeconomics        | GDP, inflation, employment and trade statistics             |
| Central banking       | Policy rates and published monetary indicators              |
| Credit markets        | Published credit spreads and credit-related observations    |
| Volatility markets    | Quoted and published volatility observations                |
| Private markets       | Authorised private transaction and price observations       |
| Local markets         | Regional, informal and community market prices              |
| Custom markets        | Independently defined observation categories                |

The crate must not assume that every economic market is an electronic financial exchange.

A farmer recording the local selling price of maize must be supported alongside a financial institution consuming international securities quotations.

### 6\. Comprehensive proposed directory structure

The following structure represents the proposed implementation of `rust/crates/common/market_data/`.

None of these new files is being represented as already implemented.

```text
rust/crates/common/market_data/
│
├── Cargo.toml
├── README.md
├── MARKET-DATA-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── observation_id.rs
│   │   ├── series_id.rs
│   │   ├── source_id.rs
│   │   ├── provider_id.rs
│   │   ├── feed_id.rs
│   │   ├── market_id.rs
│   │   ├── venue_id.rs
│   │   ├── benchmark_id.rs
│   │   ├── dataset_id.rs
│   │   ├── revision_id.rs
│   │   ├── snapshot_id.rs
│   │   ├── namespace.rs
│   │   └── external_identifier.rs
│   │
│   ├── observation/
│   │   ├── mod.rs
│   │   ├── observation.rs
│   │   ├── observation_type.rs
│   │   ├── observation_value.rs
│   │   ├── observation_reference.rs
│   │   ├── observation_revision.rs
│   │   ├── observation_status.rs
│   │   ├── observation_context.rs
│   │   ├── observation_dimensions.rs
│   │   ├── precision.rs
│   │   ├── uncertainty.rs
│   │   ├── missing_value.rs
│   │   └── correction.rs
│   │
│   ├── markets/
│   │   ├── mod.rs
│   │   ├── market.rs
│   │   ├── market_type.rs
│   │   ├── market_reference.rs
│   │   ├── market_segment.rs
│   │   ├── market_status.rs
│   │   ├── market_session.rs
│   │   ├── market_location.rs
│   │   ├── market_history.rs
│   │   ├── local_market.rs
│   │   ├── private_market.rs
│   │   └── custom_market.rs
│   │
│   ├── venues/
│   │   ├── mod.rs
│   │   ├── venue.rs
│   │   ├── venue_reference.rs
│   │   ├── exchange.rs
│   │   ├── over_the_counter.rs
│   │   ├── electronic_market.rs
│   │   ├── physical_market.rs
│   │   ├── venue_status.rs
│   │   ├── venue_alias.rs
│   │   └── venue_history.rs
│   │
│   ├── sources/
│   │   ├── mod.rs
│   │   ├── source.rs
│   │   ├── source_type.rs
│   │   ├── source_authority.rs
│   │   ├── source_registry.rs
│   │   ├── source_capabilities.rs
│   │   ├── source_reliability.rs
│   │   ├── source_priority.rs
│   │   ├── source_health.rs
│   │   ├── source_conflict.rs
│   │   ├── source_history.rs
│   │   └── source_verification.rs
│   │
│   ├── providers/
│   │   ├── mod.rs
│   │   ├── provider.rs
│   │   ├── provider_reference.rs
│   │   ├── provider_manifest.rs
│   │   ├── provider_capabilities.rs
│   │   ├── provider_schema.rs
│   │   ├── provider_mapping.rs
│   │   ├── provider_contract.rs
│   │   ├── provider_status.rs
│   │   ├── provider_entitlement.rs
│   │   ├── provider_registry.rs
│   │   └── provider_compatibility.rs
│   │
│   ├── instruments/
│   │   ├── mod.rs
│   │   ├── instrument_reference.rs
│   │   ├── listing_reference.rs
│   │   ├── contract_reference.rs
│   │   ├── underlying_reference.rs
│   │   ├── provider_symbol.rs
│   │   ├── symbol_mapping.rs
│   │   ├── symbol_history.rs
│   │   └── instrument_resolution.rs
│   │
│   ├── prices/
│   │   ├── mod.rs
│   │   ├── price.rs
│   │   ├── price_type.rs
│   │   ├── price_basis.rs
│   │   ├── price_currency.rs
│   │   ├── price_unit.rs
│   │   ├── bid.rs
│   │   ├── ask.rs
│   │   ├── midpoint.rs
│   │   ├── last_price.rs
│   │   ├── settlement_price.rs
│   │   ├── reference_price.rs
│   │   ├── indicative_price.rs
│   │   ├── executable_quote.rs
│   │   ├── transaction_price.rs
│   │   ├── adjusted_price.rs
│   │   └── price_validation.rs
│   │
│   ├── foreign_exchange/
│   │   ├── mod.rs
│   │   ├── currency_pair.rs
│   │   ├── quotation_direction.rs
│   │   ├── exchange_rate.rs
│   │   ├── exchange_rate_type.rs
│   │   ├── spot_rate.rs
│   │   ├── forward_rate.rs
│   │   ├── fixing_rate.rs
│   │   ├── reference_rate.rs
│   │   ├── official_rate.rs
│   │   ├── commercial_rate.rs
│   │   ├── cash_rate.rs
│   │   ├── remittance_rate.rs
│   │   ├── local_market_rate.rs
│   │   ├── bid_ask_rate.rs
│   │   ├── inverse_rate.rs
│   │   ├── cross_rate.rs
│   │   ├── rate_path.rs
│   │   ├── rate_observation.rs
│   │   ├── rate_resolution.rs
│   │   ├── rate_history.rs
│   │   └── rate_validation.rs
│   │
│   ├── interest_rates/
│   │   ├── mod.rs
│   │   ├── interest_rate_observation.rs
│   │   ├── rate_convention.rs
│   │   ├── policy_rate.rs
│   │   ├── deposit_rate.rs
│   │   ├── lending_rate.rs
│   │   ├── interbank_rate.rs
│   │   ├── overnight_rate.rs
│   │   ├── reference_rate.rs
│   │   ├── risk_free_rate.rs
│   │   ├── term_rate.rs
│   │   ├── forward_rate_observation.rs
│   │   └── rate_fixing.rs
│   │
│   ├── fixed_income/
│   │   ├── mod.rs
│   │   ├── bond_quote.rs
│   │   ├── clean_price.rs
│   │   ├── dirty_price.rs
│   │   ├── quoted_yield.rs
│   │   ├── yield_type.rs
│   │   ├── quoted_spread.rs
│   │   ├── sovereign_yield.rs
│   │   ├── corporate_yield.rs
│   │   ├── treasury_bill_quote.rs
│   │   └── quotation_convention.rs
│   │
│   ├── equities/
│   │   ├── mod.rs
│   │   ├── equity_quote.rs
│   │   ├── equity_trade.rs
│   │   ├── opening_price.rs
│   │   ├── closing_price.rs
│   │   ├── adjusted_close.rs
│   │   ├── auction_price.rs
│   │   ├── market_volume.rs
│   │   └── published_market_cap.rs
│   │
│   ├── derivatives/
│   │   ├── mod.rs
│   │   ├── futures_quote.rs
│   │   ├── futures_settlement.rs
│   │   ├── forward_quote.rs
│   │   ├── option_quote.rs
│   │   ├── option_premium.rs
│   │   ├── swap_quote.rs
│   │   ├── quoted_volatility.rs
│   │   ├── open_interest.rs
│   │   └── contract_month.rs
│   │
│   ├── funds/
│   │   ├── mod.rs
│   │   ├── fund_quote.rs
│   │   ├── published_nav.rs
│   │   ├── unit_price.rs
│   │   ├── subscription_price.rs
│   │   ├── redemption_price.rs
│   │   └── published_distribution.rs
│   │
│   ├── commodities/
│   │   ├── mod.rs
│   │   ├── commodity_quote.rs
│   │   ├── quotation_basis.rs
│   │   ├── quality_reference.rs
│   │   ├── delivery_location.rs
│   │   ├── delivery_period.rs
│   │   ├── physical_price.rs
│   │   ├── wholesale_price.rs
│   │   ├── retail_price.rs
│   │   ├── agricultural_price.rs
│   │   ├── energy_price.rs
│   │   ├── metal_price.rs
│   │   └── commodity_price_history.rs
│   │
│   ├── digital_assets/
│   │   ├── mod.rs
│   │   ├── digital_asset_quote.rs
│   │   ├── token_price.rs
│   │   ├── stablecoin_quote.rs
│   │   ├── trading_pair.rs
│   │   ├── network_reference.rs
│   │   └── decentralised_market_quote.rs
│   │
│   ├── environmental/
│   │   ├── mod.rs
│   │   ├── carbon_credit_quote.rs
│   │   ├── emission_allowance_quote.rs
│   │   ├── renewable_certificate_quote.rs
│   │   └── environmental_market_reference.rs
│   │
│   ├── property/
│   │   ├── mod.rs
│   │   ├── property_price_observation.rs
│   │   ├── rental_observation.rs
│   │   ├── transaction_observation.rs
│   │   └── published_property_index.rs
│   │
│   ├── local_markets/
│   │   ├── mod.rs
│   │   ├── local_price.rs
│   │   ├── retail_observation.rs
│   │   ├── wholesale_observation.rs
│   │   ├── community_observation.rs
│   │   ├── informal_market_observation.rs
│   │   └── local_market_context.rs
│   │
│   ├── economic_indicators/
│   │   ├── mod.rs
│   │   ├── indicator.rs
│   │   ├── indicator_definition.rs
│   │   ├── indicator_observation.rs
│   │   ├── indicator_frequency.rs
│   │   ├── publication_schedule.rs
│   │   ├── release.rs
│   │   ├── revision.rs
│   │   │
│   │   ├── monetary/
│   │   │   ├── mod.rs
│   │   │   ├── money_supply.rs
│   │   │   ├── monetary_reserves.rs
│   │   │   └── credit_aggregate.rs
│   │   │
│   │   ├── inflation/
│   │   │   ├── mod.rs
│   │   │   ├── consumer_price_index.rs
│   │   │   ├── producer_price_index.rs
│   │   │   ├── inflation_rate.rs
│   │   │   └── price_deflator.rs
│   │   │
│   │   ├── national_accounts/
│   │   │   ├── mod.rs
│   │   │   ├── gross_domestic_product.rs
│   │   │   ├── national_income.rs
│   │   │   ├── consumption.rs
│   │   │   └── investment.rs
│   │   │
│   │   ├── labour/
│   │   │   ├── mod.rs
│   │   │   ├── employment.rs
│   │   │   ├── unemployment.rs
│   │   │   ├── wages.rs
│   │   │   └── labour_cost.rs
│   │   │
│   │   ├── trade/
│   │   │   ├── mod.rs
│   │   │   ├── imports.rs
│   │   │   ├── exports.rs
│   │   │   ├── trade_balance.rs
│   │   │   └── balance_of_payments.rs
│   │   │
│   │   └── public_finance/
│   │       ├── mod.rs
│   │       ├── public_debt.rs
│   │       ├── fiscal_balance.rs
│   │       ├── government_revenue.rs
│   │       └── government_expenditure.rs
│   │
│   ├── benchmarks/
│   │   ├── mod.rs
│   │   ├── benchmark.rs
│   │   ├── benchmark_reference.rs
│   │   ├── benchmark_administrator.rs
│   │   ├── benchmark_methodology_reference.rs
│   │   ├── benchmark_observation.rs
│   │   ├── benchmark_fixing.rs
│   │   ├── benchmark_status.rs
│   │   ├── benchmark_replacement.rs
│   │   └── benchmark_history.rs
│   │
│   ├── indices/
│   │   ├── mod.rs
│   │   ├── index_reference.rs
│   │   ├── index_observation.rs
│   │   ├── price_index.rs
│   │   ├── total_return_index.rs
│   │   ├── commodity_index.rs
│   │   ├── bond_index.rs
│   │   ├── equity_index.rs
│   │   ├── index_constituent_reference.rs
│   │   ├── index_base_period.rs
│   │   └── index_revision.rs
│   │
│   ├── curves/
│   │   ├── mod.rs
│   │   ├── published_curve.rs
│   │   ├── curve_reference.rs
│   │   ├── curve_type.rs
│   │   ├── curve_point.rs
│   │   ├── curve_tenor.rs
│   │   ├── yield_curve.rs
│   │   ├── discount_curve_observation.rs
│   │   ├── forward_curve_observation.rs
│   │   ├── credit_spread_curve.rs
│   │   └── curve_snapshot.rs
│   │
│   ├── volatility/
│   │   ├── mod.rs
│   │   ├── volatility_observation.rs
│   │   ├── volatility_convention.rs
│   │   ├── implied_volatility_quote.rs
│   │   ├── published_historical_volatility.rs
│   │   ├── volatility_surface_observation.rs
│   │   └── volatility_index_reference.rs
│   │
│   ├── quotes/
│   │   ├── mod.rs
│   │   ├── quote.rs
│   │   ├── quote_side.rs
│   │   ├── quote_size.rs
│   │   ├── quote_status.rs
│   │   ├── quote_condition.rs
│   │   ├── quote_expiry.rs
│   │   └── quote_revision.rs
│   │
│   ├── trades/
│   │   ├── mod.rs
│   │   ├── market_trade_observation.rs
│   │   ├── trade_reference.rs
│   │   ├── trade_price.rs
│   │   ├── trade_quantity.rs
│   │   ├── trade_condition.rs
│   │   ├── trade_correction.rs
│   │   └── trade_cancellation.rs
│   │
│   ├── order_books/
│   │   ├── mod.rs
│   │   ├── order_book_observation.rs
│   │   ├── book_level.rs
│   │   ├── book_side.rs
│   │   ├── market_depth.rs
│   │   ├── book_snapshot.rs
│   │   ├── book_delta.rs
│   │   ├── sequence_validation.rs
│   │   └── book_reconstruction.rs
│   │
│   ├── candles/
│   │   ├── mod.rs
│   │   ├── ohlc.rs
│   │   ├── ohlcv.rs
│   │   ├── interval.rs
│   │   ├── candle_status.rs
│   │   ├── candle_builder.rs
│   │   ├── candle_revision.rs
│   │   └── aggregation_policy.rs
│   │
│   ├── corporate_actions/
│   │   ├── mod.rs
│   │   ├── action_reference.rs
│   │   ├── announcement_observation.rs
│   │   ├── dividend_observation.rs
│   │   ├── split_observation.rs
│   │   ├── rights_issue_observation.rs
│   │   ├── merger_observation.rs
│   │   ├── delisting_observation.rs
│   │   ├── adjustment_factor.rs
│   │   └── adjustment_provenance.rs
│   │
│   ├── time_series/
│   │   ├── mod.rs
│   │   ├── series.rs
│   │   ├── series_definition.rs
│   │   ├── series_reference.rs
│   │   ├── series_point.rs
│   │   ├── series_frequency.rs
│   │   ├── series_window.rs
│   │   ├── series_revision.rs
│   │   ├── series_cursor.rs
│   │   ├── series_gap.rs
│   │   ├── series_alignment.rs
│   │   ├── series_resampling.rs
│   │   ├── series_aggregation.rs
│   │   └── series_validation.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── observation_time.rs
│   │   ├── publication_time.rs
│   │   ├── receipt_time.rs
│   │   ├── effective_time.rs
│   │   ├── knowledge_time.rs
│   │   ├── valid_interval.rs
│   │   ├── sequence.rs
│   │   ├── watermark.rs
│   │   └── temporal_resolution.rs
│   │
│   ├── normalisation/
│   │   ├── mod.rs
│   │   ├── normaliser.rs
│   │   ├── decimal_normalisation.rs
│   │   ├── currency_mapping.rs
│   │   ├── instrument_mapping.rs
│   │   ├── unit_mapping.rs
│   │   ├── timestamp_mapping.rs
│   │   ├── quotation_mapping.rs
│   │   ├── indicator_mapping.rs
│   │   ├── missing_value_mapping.rs
│   │   └── normalisation_report.rs
│   │
│   ├── ingestion/
│   │   ├── mod.rs
│   │   ├── ingestion_contract.rs
│   │   ├── observation_envelope.rs
│   │   ├── ingestion_batch.rs
│   │   ├── ingestion_receipt.rs
│   │   ├── idempotency_key.rs
│   │   ├── deduplication.rs
│   │   ├── sequence_tracking.rs
│   │   ├── rejection.rs
│   │   ├── quarantine.rs
│   │   ├── reconciliation.rs
│   │   └── ingestion_report.rs
│   │
│   ├── streaming/
│   │   ├── mod.rs
│   │   ├── stream_contract.rs
│   │   ├── subscription.rs
│   │   ├── subscription_filter.rs
│   │   ├── stream_event.rs
│   │   ├── stream_sequence.rs
│   │   ├── stream_cursor.rs
│   │   ├── stream_checkpoint.rs
│   │   ├── backpressure_contract.rs
│   │   ├── replay_contract.rs
│   │   ├── gap_detection.rs
│   │   ├── late_observation.rs
│   │   ├── stream_status.rs
│   │   └── recovery_contract.rs
│   │
│   ├── quality/
│   │   ├── mod.rs
│   │   ├── quality_status.rs
│   │   ├── quality_flag.rs
│   │   ├── quality_policy.rs
│   │   ├── quality_assessment.rs
│   │   ├── completeness.rs
│   │   ├── consistency.rs
│   │   ├── accuracy_evidence.rs
│   │   ├── timeliness.rs
│   │   ├── outlier_flag.rs
│   │   ├── source_disagreement.rs
│   │   ├── confidence.rs
│   │   └── quality_report.rs
│   │
│   ├── freshness/
│   │   ├── mod.rs
│   │   ├── freshness_policy.rs
│   │   ├── freshness_status.rs
│   │   ├── expected_frequency.rs
│   │   ├── delayed_observation.rs
│   │   ├── stale_observation.rs
│   │   ├── expired_observation.rs
│   │   ├── market_session_awareness.rs
│   │   └── freshness_resolution.rs
│   │
│   ├── resolution/
│   │   ├── mod.rs
│   │   ├── observation_query.rs
│   │   ├── resolution_context.rs
│   │   ├── resolution_policy.rs
│   │   ├── resolution_result.rs
│   │   ├── exact_time.rs
│   │   ├── latest_available.rs
│   │   ├── historical_as_of.rs
│   │   ├── nearest_observation.rs
│   │   ├── source_selection.rs
│   │   ├── fallback_policy.rs
│   │   ├── conflict_resolution.rs
│   │   ├── derived_observation.rs
│   │   ├── resolution_evidence.rs
│   │   └── unresolved_observation.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_observation.rs
│   │   ├── historical_series.rs
│   │   ├── historical_revision.rs
│   │   ├── historical_market.rs
│   │   ├── historical_symbol.rs
│   │   ├── historical_source.rs
│   │   ├── data_vintage.rs
│   │   ├── point_in_time.rs
│   │   └── historical_reconstruction.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── registry_reader.rs
│   │   ├── registry_builder.rs
│   │   ├── series_registration.rs
│   │   ├── lookup.rs
│   │   ├── query.rs
│   │   │
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── source_index.rs
│   │   │   ├── provider_index.rs
│   │   │   ├── market_index.rs
│   │   │   ├── instrument_index.rs
│   │   │   ├── currency_pair_index.rs
│   │   │   ├── indicator_index.rs
│   │   │   ├── series_index.rs
│   │   │   └── temporal_index.rs
│   │   │
│   │   ├── snapshots/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs
│   │   │   ├── manifest.rs
│   │   │   ├── snapshot_reference.rs
│   │   │   ├── snapshot_comparison.rs
│   │   │   └── snapshot_retention.rs
│   │   │
│   │   └── overlays/
│   │       ├── mod.rs
│   │       ├── public.rs
│   │       ├── licensed.rs
│   │       ├── organisation.rs
│   │       ├── book.rs
│   │       ├── local.rs
│   │       ├── federated.rs
│   │       └── resolution.rs
│   │
│   ├── repository/
│   │   ├── mod.rs
│   │   ├── observation_reader.rs
│   │   ├── observation_writer.rs
│   │   ├── series_reader.rs
│   │   ├── series_writer.rs
│   │   ├── snapshot_reader.rs
│   │   ├── query_contract.rs
│   │   ├── pagination.rs
│   │   ├── partition_reference.rs
│   │   ├── retention_contract.rs
│   │   └── transaction_contract.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── offline_dataset.rs
│   │   ├── offline_snapshot.rs
│   │   ├── manual_observation.rs
│   │   ├── manual_source.rs
│   │   ├── local_import.rs
│   │   ├── availability_status.rs
│   │   ├── synchronisation_manifest.rs
│   │   └── reconciliation_contract.rs
│   │
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_observation_type.rs
│   │   ├── custom_series.rs
│   │   ├── custom_indicator.rs
│   │   ├── custom_source.rs
│   │   ├── custom_market.rs
│   │   ├── custom_schema.rs
│   │   └── custom_validation.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── market_discovery.rs
│   │   ├── source_discovery.rs
│   │   ├── provider_discovery.rs
│   │   ├── series_discovery.rs
│   │   ├── instrument_discovery.rs
│   │   ├── observation_discovery.rs
│   │   └── availability_discovery.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── identity.rs
│   │   ├── observation.rs
│   │   ├── decimal.rs
│   │   ├── price.rs
│   │   ├── exchange_rate.rs
│   │   ├── interest_rate.rs
│   │   ├── quotation.rs
│   │   ├── currency.rs
│   │   ├── instrument.rs
│   │   ├── unit.rs
│   │   ├── timestamp.rs
│   │   ├── series.rs
│   │   ├── source.rs
│   │   ├── provider.rs
│   │   ├── revision.rs
│   │   ├── snapshot.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── observation_provenance.rs
│   │   ├── source_reference.rs
│   │   ├── publication_reference.rs
│   │   ├── raw_payload_reference.rs
│   │   ├── acquisition_record.rs
│   │   ├── transformation_record.rs
│   │   ├── derivation_lineage.rs
│   │   ├── verification_evidence.rs
│   │   ├── correction_history.rs
│   │   └── provenance_resolution.rs
│   │
│   ├── licensing/
│   │   ├── mod.rs
│   │   ├── license_reference.rs
│   │   ├── usage_rights.rs
│   │   ├── redistribution_rights.rs
│   │   ├── historical_retention_rights.rs
│   │   ├── derived_data_rights.rs
│   │   ├── display_rights.rs
│   │   ├── entitlement_reference.rs
│   │   ├── attribution.rs
│   │   └── license_validation.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_representation.rs
│   │   ├── digest_reference.rs
│   │   ├── signature_envelope.rs
│   │   ├── manifest_validation.rs
│   │   └── verifier.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── json.rs
│   │   ├── csv.rs
│   │   ├── xml.rs
│   │   ├── sdmx.rs
│   │   ├── fix_market_data.rs
│   │   ├── fdc3_reference.rs
│   │   ├── columnar_contract.rs
│   │   ├── import.rs
│   │   └── export.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_currency_pair.rs
│   │   ├── legacy_exchange_rate.rs
│   │   ├── legacy_price.rs
│   │   ├── legacy_spot_table.rs
│   │   ├── legacy_investment_price.rs
│   │   ├── migration_plan.rs
│   │   └── migration_report.rs
│   │
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── update_package.rs
│   │   ├── update_manifest.rs
│   │   ├── observation_delta.rs
│   │   ├── staging.rs
│   │   ├── verification.rs
│   │   ├── activation.rs
│   │   ├── rollback.rs
│   │   └── recovery.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── missing_observations.rs
│       ├── stale_observations.rs
│       ├── conflicting_sources.rs
│       ├── invalid_quotes.rs
│       ├── sequence_gaps.rs
│       ├── unavailable_providers.rs
│       ├── unresolved_instruments.rs
│       ├── licensing_issues.rs
│       ├── registry_health.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── schemas/
│   │   ├── observations/
│   │   ├── providers/
│   │   ├── sources/
│   │   ├── series/
│   │   └── snapshots/
│   │
│   ├── markets/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   └── international/
│   │
│   ├── sources/
│   │   ├── central_banks/
│   │   ├── statistical_authorities/
│   │   ├── exchanges/
│   │   ├── commodity_markets/
│   │   ├── benchmark_administrators/
│   │   └── public_datasets/
│   │
│   ├── conventions/
│   │   ├── foreign_exchange/
│   │   ├── fixed_income/
│   │   ├── derivatives/
│   │   ├── commodities/
│   │   └── economic_indicators/
│   │
│   ├── indicator_definitions/
│   ├── benchmark_references/
│   ├── provider_templates/
│   ├── quality_policies/
│   ├── resolution_policies/
│   ├── historical_reference_data/
│   ├── sample_datasets/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── observation_model/
│   ├── source_model/
│   ├── provider_model/
│   ├── foreign_exchange/
│   ├── financial_markets/
│   ├── commodity_markets/
│   ├── economic_indicators/
│   ├── temporal_model/
│   ├── historical_reproduction/
│   ├── streaming/
│   ├── quality/
│   ├── licensing/
│   ├── offline/
│   ├── security/
│   ├── interoperability/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── observations/
│   ├── markets/
│   ├── venues/
│   ├── sources/
│   ├── providers/
│   ├── prices/
│   ├── foreign_exchange/
│   ├── interest_rates/
│   ├── fixed_income/
│   ├── equities/
│   ├── derivatives/
│   ├── funds/
│   ├── commodities/
│   ├── digital_assets/
│   ├── environmental/
│   ├── economic_indicators/
│   ├── benchmarks/
│   ├── curves/
│   ├── volatility/
│   ├── quotes/
│   ├── trades/
│   ├── order_books/
│   ├── candles/
│   ├── corporate_actions/
│   ├── time_series/
│   ├── temporal/
│   ├── ingestion/
│   ├── streaming/
│   ├── quality/
│   ├── freshness/
│   ├── resolution/
│   ├── historical/
│   ├── registry/
│   ├── repository/
│   ├── offline/
│   ├── licensing/
│   ├── provenance/
│   ├── integrity/
│   ├── interoperability/
│   ├── compatibility/
│   ├── recovery/
│   ├── concurrency/
│   ├── property/
│   ├── fuzz/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── observation_validation.rs
    ├── decimal_normalisation.rs
    ├── observation_ingestion.rs
    ├── exchange_rate_resolution.rs
    ├── time_series_query.rs
    ├── historical_resolution.rs
    ├── order_book_reconstruction.rs
    ├── candle_aggregation.rs
    ├── stream_replay.rs
    ├── snapshot_resolution.rs
    └── concurrent_readers.rs
```

### 6.1 Structural requirements

The directory structure is organised around reusable capabilities, not around individual providers.

Adding a new central bank, stock exchange, commodity market or commercial provider must ordinarily require only provider metadata, mappings and an integration adapter.

The core Market Data crate must not contain a separate hardcoded implementation for every provider or country.

Production observation archives must reside in approved storage infrastructure rather than accumulating indefinitely inside the Git repository.

The `data/` directory shall primarily contain schemas, reference metadata, conventions, policies and legally distributable test or baseline datasets.

### 7\. Canonical identity architecture

| Identifier    | Responsibility                                       |
| ------------- | ---------------------------------------------------- |
| ObservationId | Permanent observation identity                       |
| SeriesId      | Identifies a consistently defined observation series |
| SourceId      | Original source identity                             |
| ProviderId    | Data distribution provider identity                  |
| FeedId        | Particular data feed                                 |
| MarketId      | Market identity                                      |
| VenueId       | Trading or observation venue                         |
| BenchmarkId   | Benchmark identity                                   |
| DatasetId     | Dataset identity                                     |
| RevisionId    | Immutable observation revision                       |
| SnapshotId    | Reproducible observation snapshot                    |

Market Data must distinguish the original source from the provider distributing the information.

For example, a commercial provider distributing a central bank's published policy rate is not necessarily the original authority for that rate.

External identifiers and provider symbols must remain namespaced and historically resolvable.

### 8\. Canonical observation model

The following Rust contracts illustrate the proposed architecture. They are not existing repository types.

```rust
#![forbid(unsafe_code)]

pub struct MarketObservation {
    identity: ObservationId,
    revision: RevisionId,
    series: SeriesId,
    subject: ObservationSubject,
    value: ObservationValue,
    temporal: ObservationTemporalContext,
    source: SourceReference,
    quality: ObservationQuality,
    provenance: ObservationProvenance,
    licensing: LicenseReference,
}

pub struct ObservationTemporalContext {
    observed_at: ObservationTime,
    effective_at: EffectiveTime,
    published_at: Option<PublicationTime>,
    received_at: ReceiptTime,
    sequence: Option<SourceSequence>,
}

pub struct ObservationReference {
    observation: ObservationId,
    revision: RevisionId,
    snapshot: SnapshotId,
}
```

Constructors must validate all applicable invariants.

The actual identifier, decimal and temporal primitives shall be reconciled with the existing common implementation and the eight preceding foundation designs.

### 8.1 Observation dimensions

An observation may possess several dimensions simultaneously.

| Dimension        | Example                          |
| ---------------- | -------------------------------- |
| Subject          | Gold                             |
| Observation type | Wholesale price                  |
| Currency         | USD                              |
| Quantity basis   | One troy ounce                   |
| Market           | Physical precious metals         |
| Location         | Specified delivery market        |
| Quality          | Specified purity                 |
| Source           | Registered provider              |
| Effective time   | Specified observation time       |
| Publication time | Time published                   |
| Revision         | Original or corrected            |
| Quality status   | Verified, indicative or disputed |
| Licensing        | Applicable usage rights          |

The numerical value alone is insufficient to identify an economic observation.

### 9\. Exact numerical representation

Market Data shall preserve the precision supplied by the authoritative source.

A price, exchange rate, percentage, yield, index level and monetary amount are different semantic types.

| Value                   | Required representation                        |
| ----------------------- | ---------------------------------------------- |
| Monetary amount         | Existing authoritative Money contract          |
| Exchange rate           | Exact decimal ratio with currency orientation  |
| Interest rate           | Exact decimal with rate convention             |
| Price                   | Exact decimal with currency and quantity basis |
| Yield                   | Exact decimal with yield convention            |
| Volume                  | Quantity with applicable unit                  |
| Index level             | Exact decimal with index definition            |
| Statistical observation | Appropriate validated numerical representation |
| Missing observation     | Explicit missing-value state                   |

Vimbai must not create another independent arbitrary-precision arithmetic engine inside Market Data.

It shall reuse approved numerical primitives.

The existing six-decimal monetary wire convention must not impose a six-decimal limit on market observations.

For example:

```text
Observed exchange rate: 0.000000127456
Observed interest rate: 0.0375125
Observed commodity price: 125.875
```

These values must retain their original precision internally.

Any rounding required for financial posting shall occur at the appropriate monetary, accounting or wire boundary.

### 10\. Foreign-exchange architecture

The Market Data crate shall support arbitrary registered currency pairs.

It must not be restricted to USD-based tables.

### 10.1 Currency pair contract

```rust
pub struct CurrencyPair {
    base: CurrencyReference,
    quote: CurrencyReference,
}

pub struct ExchangeRateObservation {
    pair: CurrencyPair,
    rate: ExactDecimal,
    quotation_type: ExchangeRateType,
    temporal: ObservationTemporalContext,
    source: SourceReference,
    quality: ObservationQuality,
}
```

The meaning shall be explicit:

```text
BASE/QUOTE = units of QUOTE per one unit of BASE
```

For example, an illustrative USD/ZAR rate of 18 means one USD corresponds to eighteen ZAR.

It must never be silently interpreted in the opposite direction.

### 10.2 Exchange-rate categories

| Rate         | Purpose                                                      |
| ------------ | ------------------------------------------------------------ |
| Spot         | Exchange quotation for applicable spot settlement            |
| Bid          | Price at which the quoting party buys                        |
| Ask          | Price at which the quoting party sells                       |
| Midpoint     | Derived midpoint between compatible bid and ask observations |
| Official     | Published official exchange rate                             |
| Reference    | Published reference rate                                     |
| Fixing       | Rate determined under a specified fixing methodology         |
| Forward      | Exchange quotation for future settlement                     |
| Cash         | Applicable physical-cash quotation                           |
| Commercial   | Quotation supplied for a commercial transaction context      |
| Local market | Observation from a specified local market                    |
| Remittance   | Quotation for a specified remittance context                 |
| Historical   | Observation retained for historical resolution               |
| Manual       | Explicitly entered observation                               |
| Derived      | Rate calculated from identified observations                 |

These categories shall be extensible and must not be treated as interchangeable.

### 11\. Exchange-rate resolution demonstration

The following interactive example demonstrates quotation direction, direct conversion, inverse rates and cross rates. It uses hypothetical inputs, not live market data.

### Exchange-rate resolution

Illustrative values — USD is the base currency in this example.Amount in USD

USD/ZAR rate

USD/EUR rate

Converted to ZAR

### 1,850

Converted to EUR

### 92

Inverse ZAR/USD

### 0.05405405

Cross rate EUR/ZAR

### 20.10869565

Production calculations must use exact decimal arithmetic, compatible timestamps and documented rate derivation policies. This demonstration uses ordinary browser arithmetic.

Market Data may expose inverse and cross-rate observations using approved arithmetic.

It must preserve the complete derivation path and must not represent a calculated cross rate as a directly observed market quotation.

Actual currency conversion of financial amounts shall remain with the approved shared financial calculation contracts.

### 12\. Multiple exchange-rate environments

Some countries and markets may have multiple observable exchange rates.

Vimbai must accommodate official, interbank, commercial, cash, restricted, local and other reliably documented exchange-rate environments.

### Illustrative multiple-rate environment

Official reference

25.00

Commercial quotation

27.00

Cash market quotation

29.00

Local market observation

31.00

Hypothetical rates for the same currency pair. They are not actual exchange rates.

The crate shall preserve each observation independently.

It must not decide that one exchange rate is legally or financially appropriate for every purpose.

Accounting, Treasury and Compliance shall determine the applicable rate according to authoritative requirements, transaction circumstances and approved policies.

### 13\. Zimbabwe and worldwide currency coverage

For Zimbabwe, the architecture must accommodate observations involving historical and current currency identities, including ZWD, ZWN, ZWR, ZWL, ZWG, USD and other applicable registered currencies.

Historical currencies must remain resolvable after withdrawal or redenomination.

The Currency crate shall own their identities, legal-tender metadata and redenomination relationships.

Market Data shall own their historical price and exchange-rate observations.

The same architecture shall apply to every country, territory, monetary union and independently registered currency.

A currency being registered does not guarantee that a reliable market quotation exists for it.

Unavailable exchange rates must remain explicitly unavailable.

### 14\. Financial instrument market data

Market Data shall support observations concerning all instrument categories defined by Financial Instruments.

| Instrument                | Relevant observations                              |
| ------------------------- | -------------------------------------------------- |
| Government bonds          | Prices, yields, spreads and trading volume         |
| Corporate bonds           | Prices, yields and credit spreads                  |
| Treasury bills            | Prices and quoted discount rates                   |
| Ordinary shares           | Bid, ask, last trade and closing price             |
| Preference shares         | Market prices and published distributions          |
| Convertible bonds         | Market quotations                                  |
| ETFs                      | Market prices and published NAV                    |
| Mutual funds              | Published unit prices and NAV                      |
| Futures                   | Contract prices, settlement and open interest      |
| Options                   | Premiums and quoted implied volatility             |
| Swaps                     | Published swap quotations                          |
| Deposits                  | Published deposit rates                            |
| Islamic instruments       | Applicable market quotations and published returns |
| Private instruments       | Authorised private market observations             |
| Digital instruments       | Market quotations                                  |
| Environmental instruments | Market prices                                      |

Financial Instruments shall own the contractual definition.

Market Data shall own the observation concerning that instrument.

### 15\. Fixed-income quotation architecture

Bond quotations require explicit quotation conventions.

A bond may be quoted as:

| Quotation         | Meaning                                         |
| ----------------- | ----------------------------------------------- |
| Clean price       | Price excluding accrued interest                |
| Dirty price       | Price including accrued interest                |
| Percentage of par | Price expressed relative to nominal value       |
| Absolute price    | Monetary price per specified quantity           |
| Yield to maturity | Quoted yield under specified conventions        |
| Current yield     | Quoted annual income relative to price          |
| Credit spread     | Quoted difference against a reference benchmark |
| Discount yield    | Yield quoted using a discount convention        |

The Market Data crate must preserve the convention under which the observation was supplied.

It must not independently implement accrued-interest calculations, bond valuation, effective-interest amortisation or yield-to-maturity solvers.

Those calculations belong to the approved financial calculation components.

### 16\. Interest rates and benchmarks

The crate shall support policy rates, overnight rates, lending rates, deposit rates, interbank rates, published risk-free rates and other documented interest-rate observations.

Examples of benchmark families include SOFR, SONIA, €STR, SARON and historical LIBOR observations.

A benchmark must retain:

* Its permanent identity and administrator.

* Currency and applicable market.

* Methodology and standards references.

* Publication frequency and effective date.

* Historical observations and revisions.

* Discontinuation and replacement relationships.

* Applicable licensing restrictions.

Historical benchmark observations must not disappear when the benchmark is discontinued.

A contractual benchmark replacement shall remain the responsibility of Financial Instruments, Contracts and the relevant business domain.

### 17\. Yield curves and market surfaces

Market Data shall support externally published curves and their individual observation points.

### Illustrative government yield curve

Yield by maturity — hypothetical observations

Supported structures shall include published yield curves, discount curves, forward curves, credit-spread curves and volatility surfaces.

Each curve shall preserve its publication methodology, timestamp, currency, tenor convention and source.

Market Data stores published curve observations. Valuation and Financial Mathematics construct, interpolate and calibrate model curves.

A curve generated by a model must never be misrepresented as directly observed market data.

### 18\. Commodity market observations

Commodity prices must preserve physical and commercial context.

For example, a gold price is incomplete without its currency, quantity basis, purity, market and observation date.

| Commodity   | Relevant quotation basis                          |
| ----------- | ------------------------------------------------- |
| Gold        | Currency per troy ounce or other declared unit    |
| Silver      | Currency per declared mass                        |
| Crude oil   | Currency per barrel and specified grade           |
| Natural gas | Currency per energy or volume unit                |
| Electricity | Currency per energy unit                          |
| Maize       | Currency per kilogram, tonne or declared quantity |
| Wheat       | Currency per quantity and grade                   |
| Livestock   | Currency per animal or weight                     |
| Timber      | Currency per volume or other declared basis       |
| Water       | Currency per volume                               |

Commodities shall define the resource and its characteristics.

Units shall define the measurement system and conversions.

Market Data shall record the observed quotation.

Inventory and Assets shall retain responsibility for actual quantities owned.

### 19\. Economic indicators

Vimbai shall support published economic observations from national and international statistical authorities.

| Indicator             | Required metadata                         |
| --------------------- | ----------------------------------------- |
| GDP                   | Geography, period, currency, price basis  |
| Inflation             | Index basis, period, methodology          |
| Consumer price index  | Base period, geography, basket reference  |
| Unemployment          | Population definition and methodology     |
| Government debt       | Coverage, currency, measurement basis     |
| Money supply          | Monetary aggregate definition             |
| Imports and exports   | Classification, period, currency          |
| Exchange reserves     | Reporting authority and measurement basis |
| Wages                 | Population, industry, period and units    |
| Population statistics | Geography, period and methodology         |

Statistics shall own statistical calculations and methodology implementation.

Market Data shall preserve published statistical observations and their revisions.

A published GDP figure and a GDP estimate calculated by Vimbai must remain distinguishable.

### 20\. Economic data vintages

Economic indicators are frequently revised after initial publication.

Vimbai must preserve what was originally published and what became known later.

### Illustrative economic indicator revisions

Three published vintages of the same quarterly growth estimateHypothetical values. All three releases remain historically identifiable.

A report produced using the initial release must remain reproducible even after subsequent revisions.

The latest revision must not silently replace the original information used in a historical decision.

### 21\. Market quotations and trade observations

Market Data shall distinguish quotations from completed market trades.

| Observation      | Meaning                                                                     |
| ---------------- | --------------------------------------------------------------------------- |
| Bid              | Quoted buying price                                                         |
| Ask              | Quoted selling price                                                        |
| Last trade       | Price of a reported market transaction                                      |
| Indicative quote | Non-binding market indication                                               |
| Executable quote | Quotation identified by its source as executable under specified conditions |
| Settlement price | Published settlement observation                                            |
| Closing price    | Published or policy-defined closing observation                             |
| Reference price  | Price supplied for a defined reference purpose                              |

An observed trade in an external market does not mean that a Vimbai user participated in that trade.

The crate must not create financial journal entries from external market trades.

### 22\. Market depth and order-book observations

Market Data may represent order-book snapshots and updates from external venues.

### Illustrative market depth

Hypothetical instrument — quoted prices and available quantities

Bids

99.95

120

99.90

240

99.85

360

99.80

480

Asks

100.05

140

100.10

280

100.15

320

100.20

450

Best bid–ask spread

0.10

Order-book reconstruction shall validate source sequence numbers, snapshot consistency and missing updates.

This is observational market depth, not an order-matching engine.

Vimbai shall not need to become a stock exchange, broker or trading platform to support this functionality.

### 23\. OHLC and OHLCV observations

The crate shall support:

* Open price.

* High price.

* Low price.

* Close price.

* Volume.

* Observation interval.

* Completeness and revision status.

### Illustrative OHLC market series

Hypothetical eight-day series. Candle construction must follow the applicable market session and aggregation policy.

Market Data may construct observational summaries from underlying trades.

It must reuse approved numerical and statistical primitives rather than creating an independent statistics engine.

Intervals must be configurable and must not be restricted to fixed daily, weekly or monthly periods.

### 24\. Corporate actions and adjusted observations

Corporate actions may affect historical market price interpretation.

Examples include stock splits, reverse splits, dividends, rights issues, mergers, spin-offs and delistings.

The Financial Instruments crate and relevant domain components shall own authoritative corporate action definitions.

Market Data shall preserve published announcements, observed adjustment factors and adjusted price series.

| Price series               | Required behaviour                               |
| -------------------------- | ------------------------------------------------ |
| Raw price                  | Preserve original observation                    |
| Split-adjusted price       | Preserve adjustment factors and lineage          |
| Dividend-adjusted price    | Preserve methodology and distribution references |
| Total-return series        | Preserve published or derived methodology        |
| Historical adjusted series | Preserve applicable revision                     |

An adjusted price must not overwrite the original historical quotation.

### 25\. Source and provider architecture

The crate must support unlimited independently registered providers.

Potential source families include:

| Source family              | Examples                                         |
| -------------------------- | ------------------------------------------------ |
| Central banks              | RBZ, Federal Reserve, ECB, Bank of England, SARB |
| International institutions | IMF, World Bank, BIS                             |
| Statistical authorities    | ZIMSTAT and other national statistical agencies  |
| Financial exchanges        | National and international exchanges             |
| Commodity exchanges        | Agricultural, metals and energy exchanges        |
| Benchmark administrators   | Official benchmark publication sources           |
| Commercial providers       | Licensed financial data services                 |
| Financial institutions     | Authorised bank and dealer quotations            |
| Organisations              | Internal observations                            |
| Individuals                | Manually recorded observations                   |
| Community markets          | Local market observations                        |

These are intended integration categories and examples, not verified existing Vimbai provider connections.

No particular provider shall be mandatory.

### 26\. Provider extension contract

Adding a provider should not require rewriting the Market Data crate.

```rust
pub trait MarketDataNormaliser {
    fn normalise(
        &self,
        input: ProviderObservationEnvelope,
        context: &NormalisationContext,
    ) -> Result<NormalisedObservation, MarketDataError>;
}

pub trait ObservationReader {
    fn resolve(
        &self,
        query: &ObservationQuery,
        policy: &ResolutionPolicy,
    ) -> Result<ResolutionResult, MarketDataError>;
}
```

These are illustrative contracts.

Provider-specific network implementations shall live in the approved integration or adapter layer.

Market Data shall own the canonical observation format and validation requirements.

### 26.1 Adding another provider

* Register provider identity and capabilities.

* Establish licensing and usage rights.

* Define source and symbol mappings.

* Implement the appropriate external integration adapter.

* Normalise incoming observations.

* Validate precision, identities and temporal semantics.

* Verify provider conformance and failure behaviour.

* Enable the provider through authorised configuration.

The canonical market observation engine remains unchanged.

### 27\. Real-time streaming architecture

Vimbai shall support real-time market data streams where providers and deployment conditions permit.

Provider feed

WebSocket, FIX, polling or another supported transport

Integration adapter

Connection management and authentication

Normalisation

Canonical observations and source mapping

Validation

Precision, sequence, identity and quality checks

Ingestion

Deduplication, revision handling and quarantine

Persistence

Approved transactional storage

Distribution

Existing event and subscription infrastructure

Consumers

Accounting, valuation, risk, treasury and reporting

Streaming shall support sequence validation, out-of-order observations, duplicate delivery, late observations, reconnection, replay, checkpoints, backpressure and gap recovery.

The Market Data crate shall define these domain-specific contracts.

It must not duplicate Vimbai's general networking, event bus or synchronisation infrastructure.

### 28\. Streaming consistency and recovery

| Failure condition     | Required behaviour                                  |
| --------------------- | --------------------------------------------------- |
| Duplicate message     | Idempotent observation processing                   |
| Missing sequence      | Detect and request recovery through adapter         |
| Out-of-order message  | Apply documented ordering policy                    |
| Provider disconnect   | Preserve checkpoint and availability status         |
| Incomplete order book | Mark incomplete until reconstructed                 |
| Invalid observation   | Reject or quarantine                                |
| Consumer overload     | Apply configured backpressure                       |
| Process restart       | Resume from durable checkpoint                      |
| Storage failure       | Do not acknowledge uncommitted observations         |
| Source correction     | Append correction revision                          |
| Source cancellation   | Preserve cancellation evidence                      |
| Schema change         | Reject unsupported schema or use approved migration |

Market Data ingestion must not promise exactly-once network delivery.

Instead, it shall provide idempotent processing and durable checkpoint semantics when integrated with the appropriate storage and transport components.

### 29\. Temporal architecture

Every observation may have multiple distinct times.

| Timestamp        | Meaning                                       |
| ---------------- | --------------------------------------------- |
| Observation time | When the market condition was observed        |
| Effective time   | When the value applies                        |
| Publication time | When the source published it                  |
| Receipt time     | When Vimbai received it                       |
| Processing time  | When Vimbai processed it                      |
| Knowledge time   | When the observation became available for use |
| Revision time    | When a correction became known                |
| Expiration time  | When a quotation ceases to be valid           |

For example, an exchange rate applicable on Monday may only be published on Tuesday.

A report prepared on Monday must not use Tuesday's publication as though it were already known.

Calendar shall provide temporal primitives and trading calendar functionality.

Market Data shall define observation-specific temporal semantics.

### 30\. Historical point-in-time resolution

Market Data must support both:

* The observation applicable to a particular historical time.

* The observation known to Vimbai at a particular historical knowledge time.

```rust
pub struct HistoricalObservationQuery {
    series: SeriesId,
    effective_at: EffectiveTime,
    known_at: KnowledgeTime,
    policy: ResolutionPolicyReference,
}
```

This is essential for historical financial statements, independent verification, audit, risk analysis and reproducible decision-making.

Future information must not leak into historical analyses.

### 31\. Observation quality

Every observation shall have explicit quality metadata.

| Quality state        | Meaning                                        |
| -------------------- | ---------------------------------------------- |
| Verified             | Required verification evidence exists          |
| Source authenticated | Source identity has been authenticated         |
| Unverified           | Independent verification is unavailable        |
| Indicative           | Non-binding market indication                  |
| Estimated            | Supplied as an estimate                        |
| Derived              | Calculated from identified inputs              |
| Manual               | Entered by an authorised user                  |
| Delayed              | Supplied after the expected real-time interval |
| Stale                | Exceeds applicable freshness policy            |
| Disputed             | Conflicting observations exist                 |
| Corrected            | Replaced by an identified revision             |
| Cancelled            | Source has cancelled the observation           |
| Missing              | No usable observation is available             |

Quality must be represented across independent dimensions.

For example, an observation may simultaneously be source-authenticated, delayed and indicative.

A single quality score must not conceal those distinctions.

### 32\. Freshness and market availability

A market price that is ten minutes old may be stale for one application but entirely acceptable for another.

Freshness policies shall depend on the observation type, market session, source frequency, intended use and organisational requirements.

### Illustrative freshness policy

Observation age

15 minutes

Maximum permitted age

5 minutes

1 hour

24 hours

Observation status

Within the configured age threshold

Fresh

Production freshness also depends on market sessions, publication schedules and source status.

No universal hardcoded freshness period shall apply to every market.

A market being closed does not automatically make its last official closing observation invalid.

### 33\. Multi-source resolution

Vimbai must be able to receive observations for the same subject from several sources.

Source A

### 100.20

Source B

### 100.35

Source C

### 102.80

Resolution policy

Authority · Time · Quotation basis · Quality · Licensing · Intended use

Selected observation or unresolved conflict

Preserve evidence explaining the outcome.

The crate must not automatically average incompatible prices.

Source disagreement shall be detected only after comparing compatible observation semantics.

A high-quality observation for one market must not automatically replace a lower-quality observation from a different market when the latter is the relevant one.

### 34\. Missing data and fallback policies

The following outcomes must remain distinct.

| Outcome             | Meaning                                            |
| ------------------- | -------------------------------------------------- |
| Available           | Requested observation exists                       |
| Historical fallback | Earlier observation selected under explicit policy |
| Alternative source  | Compatible observation from another source         |
| Derived             | Calculated from approved observations              |
| Stale               | Observation exceeds freshness policy               |
| Conflicting         | Compatible sources disagree                        |
| Unavailable         | No acceptable observation exists                   |
| Restricted          | Observation exists but usage is not authorised     |
| Unsupported         | Requested observation semantics are not supported  |

The crate must never silently substitute:

* Zero for an unavailable price.

* USD for an unknown currency.

* One for an unavailable exchange rate.

* Today's price for a historical price.

* An estimate for an authoritative observation.

* An unrelated market quotation for a missing local quotation.

Fallbacks must be explicit, configurable and traceable.

### 35\. Offline-first market data

An offline device must remain capable of using previously acquired observations.

| Operation                                   | Internet required?                                     |
| ------------------------------------------- | ------------------------------------------------------ |
| Installed exchange-rate lookup              | No                                                     |
| Historical price lookup                     | No                                                     |
| Previously downloaded time-series query     | No                                                     |
| Manual price entry                          | No                                                     |
| Manual exchange-rate entry                  | No                                                     |
| Local CSV import                            | No                                                     |
| Historical report reproduction              | No, if required data is retained                       |
| Local observation validation                | No                                                     |
| Local market data export                    | No                                                     |
| Receiving newly published remote quotations | Yes, unless imported through another offline mechanism |

A device without internet must not be prevented from recording legitimate financial transactions merely because live market data is unavailable.

However, the application must explicitly identify where required financial measurements cannot be completed reliably.

### 36\. Manual market observations

Users must be able to enter their own market observations.

This is particularly important for local agricultural markets, informal markets, privately negotiated transactions, offline exchange-rate observations and organisations operating without commercial data subscriptions.

A manual observation shall preserve:

| Field               | Purpose                                                |
| ------------------- | ------------------------------------------------------ |
| Subject             | Currency, commodity, instrument or indicator           |
| Value               | Observed amount                                        |
| Currency and unit   | Quotation basis                                        |
| Market              | Relevant economic context                              |
| Observation date    | When the observation applied                           |
| Recorded date       | When it was entered                                    |
| Author reference    | Authorised recorder                                    |
| Source description  | Where the information came from                        |
| Supporting evidence | Document or evidence reference                         |
| Quality             | Manual and applicable verification status              |
| Scope               | Private, Book, organisation or authorised shared scope |

Manual observations must never be presented as independently verified external market data unless the required verification has occurred.

### 37\. Custom observation types

The architecture must accommodate future economic concepts without requiring a new Rust module for every observation category.

Custom types may describe local service prices, computing resource prices, water prices, community exchange rates, digital resource prices, private instrument quotations and emerging environmental markets.

Custom schemas shall declare their dimensions, units, numerical semantics, validation constraints and provenance requirements.

They must not introduce arbitrary executable code into the trusted Market Data foundation.

### 38\. Market data storage contracts

Market Data shall remain database-neutral.

Its repository interfaces must support:

| Capability              | Requirement                               |
| ----------------------- | ----------------------------------------- |
| Observation persistence | Durable validated observations            |
| Revision persistence    | Preserve corrections and cancellations    |
| Historical lookup       | Effective-time and knowledge-time queries |
| Series lookup           | Indexed series retrieval                  |
| Range queries           | Paginated and streaming observations      |
| Snapshot resolution     | Consistent reproducible data selection    |
| Retention               | Configurable and licence-aware            |
| Partitioning            | Deployment-specific scalable storage      |
| Recovery                | Preserve committed data and checkpoints   |

SQLite, PostgreSQL and other approved storage implementations shall be handled by the relevant adapters.

Market Data must not implement its own database engine.

### 39\. Immutable snapshots

A market data snapshot identifies the exact observations or immutable revisions used by a consuming operation.

For example:

```text
MarketDataSnapshot
├── Snapshot identity
├── Observation references
│   ├── Exchange rate revision
│   ├── Bond price revision
│   ├── Benchmark rate revision
│   └── Inflation index revision
├── Resolution policy revision
├── Effective-time context
├── Knowledge-time context
├── Source provenance references
└── Integrity manifest
```

Snapshots need not duplicate entire observation archives.

They may reference immutable observations through content-addressed or equivalent approved mechanisms.

Historical financial calculations must retain enough information to reproduce their original market inputs, subject to applicable retention and licensing requirements.

### 40\. Data corrections and immutability

Market data providers may issue corrections.

The system must preserve the relationship between original and corrected observations.

Original observation · Revision 1

### 100.25

Published at original release time

Correction · Revision 2

### 100.52

Published later with correction evidence

Both revisions remain historically identifiable. Values are illustrative.

A market data correction must not automatically modify a previously recorded ledger entry.

Accounting shall determine whether an adjustment, restatement or other financial treatment is necessary.

### 41\. Market data provenance

Every authoritative observation must retain sufficient evidence of its origin.

| Provenance element    | Responsibility                            |
| --------------------- | ----------------------------------------- |
| Original source       | Identifies the originating authority      |
| Provider              | Identifies the distributor                |
| Feed                  | Identifies the acquisition channel        |
| Publication reference | Identifies the relevant release           |
| Raw payload reference | Preserves source evidence where permitted |
| Acquisition time      | Records receipt                           |
| Normalisation record  | Explains transformation                   |
| Derivation lineage    | Identifies underlying observations        |
| Verification evidence | Records validation and authentication     |
| Revision history      | Explains corrections                      |
| Licensing reference   | Establishes permitted usage               |

A derived observation must preserve its input references.

An authenticated source is not necessarily proof that the source's economic value is accurate.

### 42\. Licensing and commercial data rights

Market data is not universally free to acquire, redistribute or retain.

The crate must support distinctions between public data, openly licensed data, delayed data, subscription data, real-time licensed data, private observations and restricted institutional data.

| Right                | Required treatment                            |
| -------------------- | --------------------------------------------- |
| Acquisition          | Verify authorised access                      |
| Display              | Respect display permissions                   |
| Redistribution       | Prevent unauthorised redistribution           |
| Historical retention | Respect applicable retention terms            |
| Derived data         | Preserve applicable derived-data restrictions |
| Internal use         | Respect organisational scope                  |
| Export               | Validate permitted export rights              |
| Attribution          | Preserve required source attribution          |

Vimbai's subscription entitlements and third-party market data licensing are separate concerns.

The ability to recognise a currency or financial instrument must not require a commercial market data subscription.

Access to particular external real-time feeds may nevertheless require a separate licence.

### 43\. Valuation integration

Market Data shall provide observations to the proposed Valuation foundation.

| Market Data supplies             | Valuation determines                  |
| -------------------------------- | ------------------------------------- |
| Observed bond price              | Applicable asset value                |
| Quoted yield                     | Discounted cash-flow valuation        |
| Published exchange rate          | Converted valuation                   |
| Commodity quotation              | Value of specified commodity holdings |
| Property transaction observation | Applicable property valuation         |
| Published curve                  | Model-based valuation inputs          |
| Quoted volatility                | Option valuation inputs               |
| Credit spread observation        | Applicable valuation adjustment       |

Market Data must not assume that a quoted price is automatically an appropriate fair value.

Valuation shall determine the applicable valuation methodology and its limitations.

Accounting shall determine which measurement basis is required.

### 44\. Financial Mathematics integration

Financial Mathematics shall own reusable calculation algorithms.

Market Data shall provide inputs such as observed rates, published prices, quoted yields and benchmark values.

The Market Data crate must not independently implement:

| Calculation                  | Proposed owner                            |
| ---------------------------- | ----------------------------------------- |
| Compound interest            | Financial Mathematics                     |
| Present value                | Financial Mathematics                     |
| Future value                 | Financial Mathematics                     |
| Effective interest           | Financial Mathematics                     |
| Annuity calculations         | Financial Mathematics                     |
| Bond pricing                 | Approved financial calculation components |
| Discount factor construction | Financial Mathematics or Valuation        |
| Yield solving                | Financial Mathematics                     |
| Option pricing               | Valuation                                 |
| Portfolio optimisation       | Investment and Risk                       |

Simple observation normalisation and deterministic quotation derivation may remain in Market Data, using approved shared arithmetic.

### 45\. Accounting integration

Accounting shall consume market observations for applicable recognition and measurement operations.

For example, a foreign-currency invoice may require a transaction-date exchange rate, while a monetary balance may require a reporting-date rate.

* Accounting identifies the applicable financial measurement requirement.

* Standards supplies the authoritative framework references.

* Accounting requests an appropriately scoped market observation.

* Market Data resolves the observation and its evidence.

* Approved financial calculation components calculate the required amount.

* Accounting constructs the appropriate journal or reporting measurement.

* Ledger Core validates authoritative recording invariants where posting is required.

* Reporting exposes the resulting financial information and applicable limitations.

The existing `common/src/fx.rs` accounting translation logic must be reconciled with Accounting and the approved calculation architecture.

Market Data must not duplicate that logic.

### 46\. Ledger Core non-duplication

The Market Data crate shall not implement:

| Responsibility                    | Owner                                 |
| --------------------------------- | ------------------------------------- |
| Double-entry accounting           | Ledger Core                           |
| Journal balancing                 | Ledger Core                           |
| Debit and credit validation       | Ledger Core                           |
| Financial transaction ordering    | Ledger infrastructure                 |
| Ledger hash chains                | Ledger Core                           |
| Financial reversals               | Ledger Core                           |
| Authoritative financial balances  | Ledger infrastructure                 |
| Financial transaction atomicity   | Ledger and storage infrastructure     |
| Financial transaction idempotency | Ledger and application infrastructure |
| Ledger recovery                   | Ledger and storage infrastructure     |

Market observation ingestion may require its own observation deduplication and revision semantics.

These are not substitutes for ledger transaction idempotency or financial immutability.

Receiving a new market price must never automatically create a financial transaction.

### 47\. Continuous accounting and reporting

Vimbai shall support financial information at any supported minute, hour, day, month or year.

Market Data shall enable this by providing appropriate point-in-time observations.

| Reporting request              | Market data requirement                  |
| ------------------------------ | ---------------------------------------- |
| Current portfolio report       | Latest acceptable price observations     |
| Historical financial statement | Historically applicable observations     |
| Daily treasury report          | Applicable daily rates and benchmarks    |
| Interim financial report       | Applicable reporting-date observations   |
| Historical restatement         | Explicitly selected revised observations |
| Government economic report     | Applicable statistical data vintages     |
| Commodity inventory report     | Applicable commodity quotations          |
| Multi-currency report          | Appropriate exchange-rate observations   |

Market updates may invalidate or refresh derived report views through existing event infrastructure.

They must not continuously rewrite authoritative historical ledger entries.

A report shall disclose unavailable or stale measurements rather than presenting fabricated precision.

### 48\. Investment integration

The existing Finance investment monitoring implementation stores holdings and performs portfolio measurements.

Market Data shall provide external or manually entered price observations to that functionality.

Investment shall retain ownership of portfolio composition, ownership quantities, acquisition costs, realised gains, unrealised gains, investment performance and portfolio decisions.

A market price is shared reference information.

A holding is an organisation-specific financial position.

These concepts must remain separate.

### 49\. Treasury integration

Treasury shall consume exchange rates, interest rates, forward quotations, benchmark observations and credit-market information.

It shall retain ownership of:

| Treasury responsibility | Market Data contribution             |
| ----------------------- | ------------------------------------ |
| Currency exposure       | Exchange-rate observations           |
| Liquidity management    | Relevant interest-rate observations  |
| Hedging                 | Forward and derivative quotations    |
| Debt management         | Bond yields and benchmark rates      |
| Cash management         | Applicable deposit and lending rates |
| Treasury reporting      | Historical market observations       |

The existing hardcoded Treasury `SPOT` table shall eventually be replaced by authorised market observation resolution.

Treasury must not become dependent on a single external provider.

### 50\. Risk integration

Risk shall consume market observations for market risk, credit risk, liquidity risk, foreign-exchange exposure and other applicable analyses.

Market Data shall provide the observed inputs.

Risk shall own value-at-risk, expected shortfall, stress testing, sensitivity analysis, scenario generation and exposure assessment.

Hypothetical stress scenarios must remain separate from observed market data.

A simulated market crash must never appear in the authoritative observation registry as an actual market event.

### 51\. Vimbai Intelligence integration

Market Data shall provide deterministic economic information to Vimbai Intelligence.

| Intelligence capability            | Market Data contribution               |
| ---------------------------------- | -------------------------------------- |
| Detect stale exchange rates        | Freshness metadata                     |
| Detect unusual prices              | Observation history and quality flags  |
| Identify conflicting sources       | Source comparison                      |
| Detect missing quotations          | Availability status                    |
| Explain financial changes          | Historical observations                |
| Monitor inflation                  | Published indicator series             |
| Identify unusual market conditions | Relevant observation streams           |
| Assist financial forecasting       | Historical data references             |
| Assist purchasing decisions        | Commodity and local price observations |
| Detect provider failure            | Source and stream diagnostics          |

Intelligence may produce recommendations, alerts and explanations.

It must not invent market observations or replace unavailable values with unsupported predictions.

Forecasts shall be clearly identified as forecasts.

### 52\. Multimodal and OCR+ integration

Vimbai's Multimodal and OCR+ components may extract market information from:

Bank statements, foreign-exchange receipts, printed price lists, commodity market notices, central bank publications, investment statements, financial reports and historical documents.

* Multimodal extracts a candidate observation.

* Market Data resolves the currency, instrument or commodity reference.

* Normalisation validates the numerical value and quotation basis.

* Source evidence and extraction confidence are retained.

* An authorised workflow confirms uncertain information.

* The validated observation becomes available to consuming components.

Market Data shall not implement OCR or multimodal recognition itself.

### 53\. Integration with all common foundations

| Common foundation     | Integration                                                        |
| --------------------- | ------------------------------------------------------------------ |
| Currency              | Currency and currency-pair references                              |
| Financial Instruments | Instrument and listing references                                  |
| Units                 | Measurement and quantity basis                                     |
| Commodities           | Commodity identity and quality references                          |
| Jurisdiction          | Market and source jurisdiction                                     |
| Calendar              | Market sessions and observation time                               |
| Classification        | Market and economic classifications                                |
| Standards             | Quotation and exchange standards                                   |
| Market Data           | Observations and provenance                                        |
| Valuation             | Consumes market observations                                       |
| Financial Mathematics | Consumes rates and prices                                          |
| Actuarial             | Consumes published economic and financial assumptions              |
| Economic Events       | References relevant observed market events                         |
| Contracts             | References benchmark and price observations                        |
| Statistics            | Consumes published observations and supplies reusable calculations |

The dependency graph must be reconciled before implementation.

Where shared contracts are necessary, they must be introduced through approved acyclic foundation interfaces rather than circular Cargo dependencies.

### 54\. Standards and interoperability

The Market Data crate shall accommodate relevant international standards and exchange formats.

| Standard or format | Intended role                                 |
| ------------------ | --------------------------------------------- |
| ISO 4217           | Currency references                           |
| ISO 6166           | Securities identification                     |
| ISO 10962          | Financial instrument classification           |
| ISO 10383          | Market identification                         |
| ISO 8601           | Temporal representation                       |
| ISO 20022          | Relevant financial data interchange           |
| FIX                | Financial market data messages                |
| SDMX               | Statistical observation interchange           |
| FDC3               | Financial desktop interoperability references |
| JSON               | Structured observation interchange            |
| CSV                | Tabular import and export                     |
| XML                | Applicable provider and statistical formats   |
| Columnar formats   | Efficient large-scale observation interchange |

Standards shall own authoritative standards references.

Market Data shall own the semantics of imported market observations.

Transport protocol implementations and general-purpose parsers shall remain with approved libraries and adapters.

### 55\. Security architecture

| Threat                      | Required protection                                |
| --------------------------- | -------------------------------------------------- |
| Forged market observations  | Source authentication and provenance               |
| Provider impersonation      | Approved identity and trust verification           |
| Price manipulation          | Source comparison and quality diagnostics          |
| Malicious payload           | Validated parsing and resource budgets             |
| Observation replay          | Sequence and idempotency validation                |
| Historical tampering        | Immutable revisions and integrity references       |
| Cross-tenant data leakage   | Existing tenancy isolation                         |
| Unauthorised feed access    | Existing authorisation infrastructure              |
| Credential theft            | Approved secrets management                        |
| False data corrections      | Authenticated correction evidence                  |
| Oversized imports           | Configurable processing budgets                    |
| Unauthorised redistribution | Licensing enforcement through authorised workflows |
| Provider outage             | Explicit availability and recovery policies        |

The crate shall enforce:

```rust
#![forbid(unsafe_code)]
```

It must not duplicate cryptographic algorithms, key management, authentication, RBAC, ABAC or zero-trust enforcement.

### 56\. Scalability architecture

Vimbai must support deployment environments ranging from a single offline device to large distributed organisations.

Offline mobile

Selected series, local observations and resource-aware retention

Desktop

Larger historical datasets and local analytics

Self-hosted server

Organisation-wide ingestion and persistent market data

Enterprise

Multiple feeds, concurrent consumers and partitioned datasets

Distributed infrastructure

Federated registries, independent deployments and scalable observation streams

The crate shall not assume unlimited RAM, continuous electricity, permanent internet access or a particular processor architecture.

Large datasets must be processed incrementally.

### 56.1 Resource management

| Resource           | Required behaviour                             |
| ------------------ | ---------------------------------------------- |
| Memory             | Bounded buffers and incremental processing     |
| Storage            | Configurable retention and selective datasets  |
| CPU                | Resource-aware validation and aggregation      |
| Network            | Selective subscriptions and resumable transfer |
| Battery            | Deployment-controlled refresh schedules        |
| Concurrency        | Configurable worker and processing budgets     |
| Historical queries | Pagination and streaming                       |
| Cache              | Existing platform cache infrastructure         |

No arbitrary hardcoded limits shall exist on currencies, providers, markets, series, observations, instruments or historical periods.

Explicit representation bounds and configurable defensive resource budgets remain mandatory.

### 57\. Market data storage growth

The following calculator illustrates why selective subscriptions and retention policies are necessary.

### Market data capacity estimator

Observations per second

Average bytes per observation

Retention period in days

Total observations

### 2,592,000,000

Raw storage estimate

### 518.40 GB

Assumes continuous ingestion at the entered rate. Excludes indexes, replication, compression, metadata and storage-engine overhead.

A personal device should not be required to download the same datasets as an institutional deployment.

Users and administrators shall be able to select relevant markets, instruments, observation frequencies and retention policies.

### 58\. Distributed and federated operation

Market Data must support independent registries and datasets across multiple deployments.

A self-hosted organisation may use its own approved providers without depending on Vimbai's managed infrastructure.

Federated deployments shall preserve source namespaces, observation identities, revisions, licensing restrictions and trust boundaries.

Failure of one provider, organisation or deployment must not bring down unrelated Vimbai Books or organisations.

Synchronisation transport shall remain with existing Offline Sync infrastructure.

Market Data shall define the observation-specific synchronisation and reconciliation semantics.

### 59\. Error architecture

```text
MarketDataError
├── UnknownObservation
├── UnknownSeries
├── UnknownSource
├── UnknownProvider
├── UnknownMarket
├── UnknownVenue
├── UnknownInstrument
├── UnknownCurrency
├── UnknownUnit
├── UnknownBenchmark
├── InvalidObservation
├── InvalidDecimal
├── InvalidPrice
├── InvalidExchangeRate
├── InvalidQuotationDirection
├── InvalidInterestRateConvention
├── InvalidPriceBasis
├── InvalidQuantity
├── InvalidTimestamp
├── InvalidSequence
├── InvalidRevision
├── InvalidSnapshot
├── DuplicateObservation
├── ConflictingObservation
├── ConflictingSource
├── AmbiguousInstrument
├── AmbiguousQuotation
├── MissingObservation
├── MissingReferenceData
├── MissingProvenance
├── MissingVerificationEvidence
├── StaleObservation
├── ExpiredQuotation
├── IncompleteSeries
├── SequenceGap
├── ProviderUnavailable
├── MarketUnavailable
├── UnsupportedObservationType
├── UnsupportedProviderSchema
├── UnsupportedQuotationConvention
├── UnresolvedCurrencyPair
├── UnresolvedInstrument
├── UnresolvedRatePath
├── LicensingRestriction
├── EntitlementRequired
├── IntegrityFailure
├── SignatureVerificationFailure
├── ResourceBudgetExceeded
├── StorageFailure
├── SnapshotUnavailable
├── UpdateRejected
└── CompatibilityFailure
```

Errors shall be typed, machine-readable, localisable and suitable for deterministic handling by consuming components.

Invalid or unavailable observations must never silently become zero.

### 60\. Integration with every Vimbai Book

| Book                       | Market data capabilities                                   |
| -------------------------- | ---------------------------------------------------------- |
| Personal                   | Exchange rates, investment prices, inflation               |
| Household                  | Consumer prices, local prices and exchange rates           |
| Community                  | Local economic observations and community market prices    |
| Sole Trader                | Supplier prices, commodity quotations and exchange rates   |
| Company                    | Financial markets, treasury and economic indicators        |
| Government                 | Economic statistics, public debt and monetary observations |
| Nonprofit                  | Exchange rates and economic context                        |
| Financial Institution      | Financial instruments, curves, rates and market streams    |
| International Organisation | Multi-jurisdiction market and economic observations        |
| Agricultural organisation  | Agricultural prices and input costs                        |
| Future Books               | Reusable observation infrastructure                        |

Adding another Book must not require rewriting the Market Data crate.

Basic market observation contracts shall remain independent of monetisation logic.

### 61\. Migration of existing Vimbai functionality

### 61.1 Existing Treasury foreign-exchange table

```text
domains/treasury/src/foreign_exchange.rs
```

Required migration:

| Existing responsibility        | Proposed destination                         |
| ------------------------------ | -------------------------------------------- |
| Fixed SPOT table               | Sourced Market Data observations             |
| Currency identification        | Currency                                     |
| Rate quotation semantics       | Market Data                                  |
| Rate resolution                | Market Data                                  |
| Currency conversion arithmetic | Approved shared financial calculations       |
| Hedging calculations           | Treasury and existing calculation components |
| API response formatting        | Wire and application adapters                |

The existing hardcoded values must not be migrated as verified historical observations unless their provenance and applicable dates can be established.

They may be retained as clearly labelled compatibility test fixtures.

### 61.2 Existing common FX implementation

```text
common/src/fx.rs
```

Exchange differences, accounting translation adjustments and rate selection according to accounting item characteristics must be reconciled with Accounting and the existing calculation components.

Market Data shall provide the actual observations used by those calculations.

### 61.3 Existing investment monitoring

```text
domains/finance/src/investment_monitoring.rs
```

Market price observations should be separated from holding-specific state.

Existing acquisition costs, holdings and performance history must remain preserved.

The fixed 2,000-record query behaviour must be addressed in the owning domain and storage query architecture, not hidden inside Market Data.

### 62\. Proposed implementation sequence

| Phase | Required work                                          |
| ----- | ------------------------------------------------------ |
| M1    | Complete repository governance inspection              |
| M2    | Audit all market-data consumers                        |
| M3    | Reconcile preceding common foundation designs          |
| M4    | Establish canonical observation identities             |
| M5    | Establish exact numerical and quotation contracts      |
| M6    | Establish acyclic dependencies                         |
| M7    | Implement temporal observation semantics               |
| M8    | Implement source and provider registries               |
| M9    | Implement market and venue references                  |
| M10   | Implement observation validation                       |
| M11   | Implement currency-pair and exchange-rate observations |
| M12   | Implement price and quotation contracts                |
| M13   | Implement interest-rate observations                   |
| M14   | Implement financial instrument observations            |
| M15   | Implement commodity observations                       |
| M16   | Implement economic indicators                          |
| M17   | Implement benchmark and curve observations             |
| M18   | Implement time-series contracts                        |
| M19   | Implement historical revisions and vintages            |
| M20   | Implement quality and freshness policies               |
| M21   | Implement multi-source resolution                      |
| M22   | Implement storage interfaces                           |
| M23   | Implement immutable snapshots                          |
| M24   | Implement ingestion and deduplication                  |
| M25   | Implement streaming contracts                          |
| M26   | Implement offline observation packages                 |
| M27   | Implement manual and custom observations               |
| M28   | Implement licensing and provenance                     |
| M29   | Implement interoperability contracts                   |
| M30   | Integrate approved external adapters                   |
| M31   | Migrate existing Treasury exchange-rate behaviour      |
| M32   | Reconcile existing common FX calculations              |
| M33   | Integrate Finance and Investment                       |
| M34   | Integrate Valuation and Financial Mathematics          |
| M35   | Integrate Accounting and Reporting                     |
| M36   | Integrate Risk and Statistics                          |
| M37   | Verify concurrency, recovery and scalability           |
| M38   | Complete independent verification                      |

Implementation shall strengthen existing Vimbai functionality rather than create a competing market data subsystem disconnected from the existing architecture.

### 63\. Fundamental invariants

| Invariant            | Mandatory guarantee                                         |
| -------------------- | ----------------------------------------------------------- |
| Identity             | Observations resolve unambiguously                          |
| Precision            | Original numerical precision is preserved                   |
| Quotation            | Currency orientation and price basis are explicit           |
| Provenance           | Every authoritative observation is traceable                |
| Temporal correctness | Historical queries do not consume future knowledge          |
| Revision integrity   | Corrections preserve previous observations                  |
| Determinism          | Identical inputs and policies produce identical resolutions |
| Availability         | Missing data is represented explicitly                      |
| Quality              | Estimated and observed values remain distinguishable        |
| Freshness            | Stale observations are identified                           |
| Isolation            | Private observations cannot leak across tenants             |
| Licensing            | Restricted data usage remains controlled                    |
| Idempotency          | Replayed observations do not create unintended duplicates   |
| Recovery             | Failed ingestion preserves committed state                  |
| Non-duplication      | Specialist calculations remain with their owners            |
| Financial integrity  | Market updates cannot silently alter ledger history         |

### 64\. Testing and verification

| Verification suite  | Required coverage                            |
| ------------------- | -------------------------------------------- |
| Identity            | Stable identities and namespace collisions   |
| Numerical precision | Exact decimal preservation                   |
| Currency pairs      | Direction and inverse-rate correctness       |
| Cross rates         | Compatible observation paths                 |
| Prices              | Currency, unit and quotation basis           |
| Fixed income        | Clean and dirty quotation distinctions       |
| Interest rates      | Rate conventions                             |
| Commodity prices    | Grade, unit and delivery context             |
| Economic indicators | Frequency and revision semantics             |
| Temporal            | Effective-time and knowledge-time resolution |
| Historical          | Reproducible data vintages                   |
| Quality             | Conflicting and uncertain observations       |
| Freshness           | Market-session-aware policies                |
| Ingestion           | Duplicate and malformed observations         |
| Streaming           | Replay, gaps and out-of-order delivery       |
| Order books         | Snapshot and delta reconstruction            |
| Snapshots           | Consistent historical resolution             |
| Licensing           | Restricted usage and export                  |
| Provenance          | Source and derivation evidence               |
| Security            | Forged packages and malicious input          |
| Offline             | Operation without network access             |
| Recovery            | Process and storage failures                 |
| Concurrency         | Consistent concurrent readers and writers    |
| Property testing    | Numerical and structural invariants          |
| Fuzz testing        | Malformed provider payloads                  |
| Scale testing       | Large observation archives and streams       |
| Integration         | Existing Vimbai consumers                    |

Benchmarks shall use documented hardware and deployment profiles.

Performance claims must be supported by actual measurements.

### 65\. Acceptance targets

| Metric                                     | Target       |
| ------------------------------------------ | ------------ |
| Approved observation contract coverage     | 100%         |
| Provenance for authoritative observations  | 100%         |
| Preservation of source precision           | 100%         |
| Historical revision traceability           | 100%         |
| Supported provider conformance tests       | 100% passing |
| Reproducibility for retained snapshots     | 100%         |
| Silent missing-value substitutions         | 0            |
| Unauthorised namespace overwrites          | 0            |
| Unauthorised data redistribution           | 0            |
| Fabricated market observations             | 0            |
| Silent historical observation replacement  | 0            |
| Unintended duplicate observations          | 0            |
| Duplicate accounting engines               | 0            |
| Duplicate Ledger Core implementations      | 0            |
| Duplicate monetary arithmetic engines      | 0            |
| Unsafe crate-owned Rust                    | 0            |
| Arbitrary hardcoded market-count limits    | 0            |
| Mandatory commercial provider dependencies | 0            |

These are proposed acceptance criteria, not achieved implementation results.

Complete coverage of every private market, historical observation and commercial feed worldwide cannot be guaranteed. The architecture must instead support continuous expansion without redesign.

### 66\. Individual file design requirements

Every proposed implementation file shall possess its own design contract.

| Section             | Required information                    |
| ------------------- | --------------------------------------- |
| PURPOSE             | Reason for existence                    |
| STATUS              | Design and implementation readiness     |
| SCOPE               | Responsibilities owned                  |
| NON_SCOPE           | Explicitly excluded responsibilities    |
| PUBLIC_CONTRACTS    | Types and interfaces                    |
| DEPENDENCIES        | Approved dependency relationships       |
| INVARIANTS          | Mandatory correctness guarantees        |
| DATA_MODEL          | Canonical representation                |
| ALGORITHMS          | Computational behaviour                 |
| NUMERICAL_SEMANTICS | Precision and rounding rules            |
| QUOTATION_SEMANTICS | Currency, units and price conventions   |
| TEMPORAL_SEMANTICS  | Observation and knowledge times         |
| REVISION_SEMANTICS  | Corrections and historical preservation |
| ERROR_SEMANTICS     | Failure behaviour                       |
| SECURITY            | Trust boundaries                        |
| CONCURRENCY         | Concurrent operation                    |
| RESOURCE_MANAGEMENT | Processing budgets                      |
| PROVENANCE          | Source and evidence requirements        |
| LICENSING           | Permitted usage                         |
| INTEROPERABILITY    | External representations                |
| COMPATIBILITY       | Existing consumer obligations           |
| VERIFICATION        | Required tests and evidence             |
| ACCEPTANCE_CRITERIA | Completion conditions                   |
| FREEZE_CRITERIA     | Conditions for stable contracts         |

Empty modules, fabricated observations, placeholder algorithms and unverified provider integrations shall not satisfy implementation acceptance.

### 67\. D4 design readiness checklist

### Market Data design acceptance

0/32

### 0%

Complete repository governance inspection

Complete market-data consumer audit

Canonical observation identity contracts

Exact decimal and quotation contracts

Currency-pair semantics

Source and provider architecture

Market and venue references

Financial instrument observation contracts

Commodity observation contracts

Economic indicator contracts

Benchmark and curve contracts

Time-series architecture

Temporal and knowledge-time semantics

Historical revision architecture

Streaming and recovery contracts

Quality and freshness policies

Multi-source resolution

Offline and manual observations

Custom observation schemas

Immutable snapshots

Database-neutral persistence contracts

Provenance and licensing

Security and trust boundaries

Accounting integration

Ledger Core non-duplication

Treasury migration

Investment integration

Valuation and calculation reconciliation

Acyclic dependency verification

Individual file specifications

Verification specifications

Independent D4 assessment

Future acceptance checklist. Selecting an item does not constitute independent verification.

### 68\. Expanded common foundation architecture

Market Data becomes the ninth specialist common foundation discussed.

```text
rust/crates/common/
│
├── Cargo.toml
│
├── currency/
│   ├── Cargo.toml
│   ├── CURRENCY-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── financial_instruments/
│   ├── Cargo.toml
│   ├── FINANCIAL-INSTRUMENTS.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── units/
│   ├── Cargo.toml
│   ├── UNITS-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── commodities/
│   ├── Cargo.toml
│   ├── COMMODITIES-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── jurisdiction/
│   ├── Cargo.toml
│   ├── JURISDICTION-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── calendar/
│   ├── Cargo.toml
│   ├── CALENDAR-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── classification/
│   ├── Cargo.toml
│   ├── CLASSIFICATION-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── standards/
│   ├── Cargo.toml
│   ├── STANDARDS-DESIGN.md
│   ├── src/
│   ├── data/
│   └── tests/
│
├── market_data/
│   ├── Cargo.toml
│   ├── MARKET-DATA-DESIGN.md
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

This is the proposed expanded implementation structure, not the current repository tree.

### 69\. Progress across the 15 common foundations

Foundation design coverage, including this document

### 9 of 15 — 60%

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

Design drafted

Valuation

Remaining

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

Eight design documents are verified in the repository. Market Data is drafted here. This is not implementation progress.

### 70\. Overall institutional architecture

Currency

Which monetary denomination exists?

Financial Instruments

Which contractual financial instrument exists?

Units

How is the quantity measured?

Commodities

Which physical resource exists?

Jurisdiction

Which territorial or legal context applies?

Calendar

When does the observation apply?

Classification

How is the subject categorised?

Standards

Which authoritative specifications apply?

Market Data

What economic condition was actually observed?

Valuation

What is the applicable economic value?

Financial Mathematics

How are the required amounts calculated?

Accounting

How should the economic event be recognised?

Ledger Core

How is authoritative financial recording protected?

Each component answers a different question and must preserve its own architectural responsibility.

### 71\. Repository verification and outstanding work

| Verification item                                   | Status                                                  |
| --------------------------------------------------- | ------------------------------------------------------- |
| Actual repository accessed                          | Verified                                                |
| Repository commit identified                        | Verified                                                |
| Common directory inspected                          | Verified                                                |
| Market Data directory existence                     | Not present                                             |
| Eight preceding foundation designs                  | Present                                                 |
| Workspace manifest                                  | Fully inspected                                         |
| Ledger Core public interface                        | Fully inspected                                         |
| Existing common FX implementation                   | Partially inspected                                     |
| Treasury foreign-exchange implementation            | Partially inspected                                     |
| Finance investment monitoring implementation        | Partially inspected                                     |
| Repository AGENTS.md                                | Partially inspected                                     |
| Existing market-risk calculations                   | Workspace membership verified; source audit outstanding |
| Existing capital valuation calculations             | Workspace membership verified; source audit outstanding |
| Existing treasury FX calculations                   | Workspace membership verified; source audit outstanding |
| Complete provider integration audit                 | Outstanding                                             |
| Existing database and streaming integration audit   | Outstanding                                             |
| Complete preceding foundation design reconciliation | Outstanding                                             |
| Provider licensing verification                     | Outstanding                                             |
| Authoritative dataset acquisition                   | Outstanding                                             |
| Individual file design contracts                    | Outstanding                                             |
| D4 certification                                    | Not achieved                                            |
| Repository modifications                            | None                                                    |

The Repository Manager initially rejected a bulk read because of its output budget. Smaller requests succeeded, allowing the source excerpts used in this design to be inspected.

The proposed package name, directory structure, observation contracts, provider model, streaming contracts and migration sequence are architectural decisions introduced in this document.

The entire repository has not yet been fully inspected. Therefore, this document is a comprehensive repository-grounded proposed architecture, not a frozen implementation specification.

### 72\. Ultimate objective

The `vimbai_market_data` crate shall become Vimbai's universal economic observation infrastructure.

It shall allow Vimbai to understand and retain information about:

* Every registered currency and available exchange-rate environment.

* Financial instruments and their market quotations.

* Commodities and physical economic resources.

* Interest rates, benchmarks and published curves.

* Economic indicators and statistical publications.

* International, national, regional and local markets.

* Public, private, commercial and community observations.

* Historical, current, delayed and real-time information.

* Future observation categories without fundamental redesign.

It shall operate from a single offline mobile device to distributed institutional infrastructure, while preserving precision, provenance, privacy, licensing, historical reproducibility and operational resilience.

Market Data shall own what was observed. Valuation shall determine what something is worth. Financial Mathematics shall perform the required calculations. Accounting shall determine how it is financially recognised. Ledger Core shall preserve authoritative financial recording invariants.

This separation will allow Vimbai to become powerful global financial infrastructure without needing to become a bank, broker, stock exchange, payment processor or financial custodian.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/market_data/MARKET-DATA-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/market_data/MARKET-DATA-DESIGN.md#L13). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: A display ticker is a discovery key, not a qualified instrument identity or verified price; unresolved venue mapping stays ambiguous. See [M01](MARKET-DATA-ACCEPTANCE-166.md#m01) (proposed NotRun).

File-specific proposed acceptance (NotRun): M01: two synthetic issuers share label ABC at venues X and Y; omitted venue yields two candidate identities and no qualified selected observation.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns shared market-data observations and provenance schema.

## Does not own

This file does not own securities execution, external settlement, statutory verification or authoritative journal posting.

## Invariants

Revision 41 source observation at 2187ba166dcc (blob bae53cddb130fea9e866167b79fc828ba6ac73ac): Market Data directory contains design rather than a live quote adapter at the pinned commit.
Proposed protected behavior: Bind quote currency, instrument, event time, receipt time, source, revision, staleness rule and usage scope. Historical display must not imply live qualification.

## Integration

```text
authorized observations and versioned assumptions
   ↓
shared market-data observations and provenance schema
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

Proposed acceptance IDs IV02, IV05, IV12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---



### Rev166: Market Data file-level implementation readiness

The pinned map contains 599 Rust paths. This overlay adds the remaining 599 colocated contracts and preserves original source and design content. [Acceptance and compatibility](MARKET-DATA-ACCEPTANCE-166.md) documents the qualified boundary; new acceptance is NotRun. This area remains design-only. No source or workflow changed.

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
| FC-364 | `curves/observations.rs` | `curves/published_curve.rs`, `curves/curve_point.rs`, `curves/curve_snapshot.rs` |
| FC-366 | `datasets/portability.rs` | `interoperability/export.rs`, `offline/offline_dataset.rs` |
| FC-367 | `exchange_rates/authority.rs` | `sources/source_authority.rs`, `foreign_exchange/rate_observation.rs`, `foreign_exchange/rate_validation.rs` |
| FC-370 | `observations/identity.rs` | `identity/observation_id.rs`, `observation/observation.rs` |
| FC-372 | `observations/time.rs` | `temporal/observation_time.rs`, `temporal/receipt_time.rs`, `temporal/knowledge_time.rs`, `historical/point_in_time.rs` |
| FC-373 | `quality/eligibility.rs` | `freshness/freshness_policy.rs`, `quality/quality_policy.rs`, `resolution/resolution_policy.rs` |
| FC-376 | `quotes/normalisation.rs` | `normalisation/quotation_mapping.rs`, `normalisation/unit_mapping.rs`, `normalisation/normalisation_report.rs` |
| FC-377 | `selection/evidence.rs` | `resolution/source_selection.rs`, `resolution/conflict_resolution.rs`, `resolution/resolution_evidence.rs` |
| FC-380 | `series/revisions.rs` | `observation/observation_revision.rs`, `time_series/series_revision.rs`, `historical/historical_revision.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| A price or rate that is missing | "Unavailable". Never zero, never one, never the nearest date unless the caller's policy says so |
| Two sources that disagree | Reported as ambiguous unless a stated policy ranks them. The order they arrived in does not count |
| Approving a rate for posting | Banking does that (ADR-012). An observation here is not an approval |
| Curves | Published points are here. Drawing a line between them is Financial Mathematics |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `markets/custom_market.rs` | `custom/custom_market.rs` |

### Still open

- No data provider or licence is chosen. The fixed rate table in today's performance measures must not be used for posting.

No test named in this design has been run.
