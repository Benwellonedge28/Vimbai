**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Financial Instruments Infrastructure

### Comprehensive design specification for `common/financial_instruments/`

The purpose of `vimbai_financial_instruments` shall be to provide Vimbai with a universal, extensible foundation for identifying, defining, classifying, validating and preserving financial instruments and their contractual characteristics worldwide.

It shall support individuals, households, communities, businesses, financial institutions, governments, sovereign wealth funds and international organisations.

The crate must remain independent of accounting recognition, monetary arithmetic, ledger posting, investment portfolio management, payment processing and market execution.

The architectural objective is that introducing a new financial instrument or instrument category should not require rewriting Vimbai's accounting engine or Ledger Core.

### 1\. Repository verification

| Property           | Verified information                      |
| ------------------ | ----------------------------------------- |
| Repository         | Benwellonedge28/Vimbai                    |
| Inspected commit   | e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c  |
| Proposed directory | rust/crates/common/financial_instruments/ |
| Proposed package   | vimbai_financial_instruments              |
| Architecture layer | Common foundation                         |
| Language           | Safe Rust                                 |
| Rust edition       | Existing workspace edition 2021           |
| Target readiness   | D4                                        |
| Document           | FINANCIAL-INSTRUMENTS-DESIGN.md           |

### 1.1 Existing common directory

The actual repository now contains the currency design document from our preceding discussion.

```text
rust/crates/common/
├── Cargo.toml
├── currency/
│   └── CURRENCY-DESIGN.md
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

There is currently no independent `financial_instruments/` crate under this directory, and the currency directory contains a design document rather than an implemented independent crate.

Source: [Verified common directory](https://github.com/Benwellonedge28/Vimbai/tree/e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c/rust/crates/common).

### 1.2 Existing financial instrument functionality

Financial instrument functionality already exists across several Vimbai crates.

| Existing repository component                | Responsibility identified                            |
| -------------------------------------------- | ---------------------------------------------------- |
| domains/equity/src/debentures.rs             | Debenture classes, issuance, interest and redemption |
| domains/equity/src/share_classes.rs          | Authorised share capital and voting rights           |
| domains/equity/src/shares.rs                 | Share operations                                     |
| domains/equity/src/share_events.rs           | Share-related events                                 |
| domains/equity/src/share_redemption.rs       | Share redemption                                     |
| domains/finance/src/investment_monitoring.rs | Investment portfolios, holdings and performance      |
| domains/finance/src/trade_finance.rs         | Trade finance functionality                          |
| domains/treasury/src/debt_management.rs      | Loans and repayment schedules                        |
| domains/treasury/src/foreign_exchange.rs     | Foreign exchange operations                          |
| calculations/ifrs/src/instruments.rs         | IFRS 9 classification, measurement and impairment    |
| calculations/capital_valuation/              | Valuation and capital calculations                   |
| calculations/market_risk/                    | Existing market-risk calculation crate               |
| calculations/treasury_fx/                    | Existing treasury and FX calculation crate           |
| kernel/ledger-core/                          | Trusted ledger kernel                                |

Some responsibilities above are identified from directory and filename evidence; the principal instrument-related source files were additionally inspected.

### 1.3 Important findings from actual source code

| Component             | Observed implementation                                                    | Design implication                                                          |
| --------------------- | -------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| Debentures            | Unknown coupon frequency defaults to monthly                               | Contractual frequencies must be explicitly validated                        |
| Debentures            | Flat 20% interest tax assumption                                           | Tax rules must remain outside instrument definitions                        |
| Debentures            | Interest accrual accepts caller-supplied outstanding quantity              | Outstanding positions must come from authoritative domain state             |
| Share classes         | Three fixed voting-right categories                                        | Rights definitions require extensibility                                    |
| Share classes         | Class records lack a company association according to source documentation | Canonical issuer identity must be explicit                                  |
| Investment monitoring | Portfolio and holding lookups use a fixed 2,000-record list                | Scalable indexed retrieval is needed in the owning domain                   |
| Treasury debt         | Missing currency defaults to USD                                           | Financial instruments must have explicit denomination or unresolved status  |
| IFRS instruments      | Instrument types and categories use strings                                | Introduce validated canonical definitions and adapters                      |
| IFRS instruments      | Effective interest rates and several risk inputs use f64                   | Exact contractual rates must be distinguished from approximate model inputs |
| Ledger Core           | Double-entry validation, hash chains and reversal validation               | These responsibilities must not be duplicated                               |

Relevant source files: [Debentures](https://github.com/Benwellonedge28/Vimbai/blob/e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c/rust/crates/domains/equity/src/debentures.rs), [Share classes](https://github.com/Benwellonedge28/Vimbai/blob/e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c/rust/crates/domains/equity/src/share_classes.rs), [Investment monitoring](https://github.com/Benwellonedge28/Vimbai/blob/e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c/rust/crates/domains/finance/src/investment_monitoring.rs), [IFRS instruments](https://github.com/Benwellonedge28/Vimbai/blob/e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c/rust/crates/calculations/ifrs/src/instruments.rs), [Debt management](https://github.com/Benwellonedge28/Vimbai/blob/e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c/rust/crates/domains/treasury/src/debt_management.rs) and [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/e19ddb8775b4bf67f0ab47ed88d989c1d9852b4c/rust/crates/kernel/ledger-core/src/lib.rs).

The new crate must consolidate shared financial instrument definitions, not replace existing operational and calculation crates.

### 2\. Purpose and architectural mandate

The `vimbai_financial_instruments` crate shall provide the authoritative representation of financial instruments, securities, contractual financial rights, financial obligations and associated instrument reference data throughout Vimbai.

The crate shall understand what a financial instrument is, how it is identified, what its contractual terms mean, how it is classified and how its definition evolves throughout its existence.

It shall not determine how much an organisation owns, how much it owes, how much an instrument is worth today or which accounting entries must be posted.

Those responsibilities belong to their respective domain, calculation and ledger components.

### 2.1 Fundamental objectives

| Objective               | Requirement                                                 |
| ----------------------- | ----------------------------------------------------------- |
| Universal coverage      | Support every recognised financial instrument category      |
| Extensibility           | Introduce instruments without rewriting existing components |
| Global applicability    | Support all countries, territories and financial systems    |
| Historical preservation | Preserve matured, redeemed and delisted instruments         |
| Offline-first           | Core instrument operations without internet                 |
| Sovereignty             | Independently managed instrument registries                 |
| Determinism             | Reproducible definitions and validation                     |
| Exactness               | Exact representation of contractual monetary terms          |
| Interoperability        | International financial identification standards            |
| Modularity              | No duplicated domain responsibilities                       |
| Scalability             | No arbitrary hardcoded instrument limits                    |
| Security                | Authenticated reference data and isolated namespaces        |
| Resilience              | Failed imports cannot corrupt active registries             |
| Compatibility           | Preserve existing Vimbai functionality                      |
| Accessibility           | Instrument recognition independent of subscription tiers    |

### 3\. Architectural boundaries

### 3.1 Responsibility ownership

The new crate shall integrate with existing Vimbai components rather than introduce competing implementations.

| Responsibility                      | Authoritative component                 |
| ----------------------------------- | --------------------------------------- |
| Instrument identity                 | Financial Instruments                   |
| Instrument definitions              | Financial Instruments                   |
| Contractual financial terms         | Financial Instruments                   |
| Instrument reference classification | Financial Instruments                   |
| Instrument lifecycle definitions    | Financial Instruments                   |
| Securities identifiers              | Financial Instruments                   |
| Currency definitions                | Currency                                |
| Exact monetary arithmetic           | Existing Common / Money                 |
| General contractual infrastructure  | Contracts, if independently established |
| Share issuance and redemption       | Existing Equity domain                  |
| Debenture operations                | Existing Equity domain                  |
| Investment portfolios               | Existing Finance domain                 |
| Investment holdings                 | Existing Finance domain                 |
| Loan management                     | Existing Treasury domain                |
| Treasury operations                 | Existing Treasury domain                |
| Banking operations                  | Existing Banking domain                 |
| Financial asset accounting          | Accounting / IFRS calculations          |
| Expected credit losses              | IFRS calculations                       |
| Capital valuation                   | Existing Capital Valuation calculations |
| Market-risk calculations            | Existing Market Risk calculations       |
| Foreign exchange                    | Existing FX infrastructure              |
| Ledger posting                      | Ledger Core and Ledger Services         |
| Financial reporting                 | Reporting and Accounting                |
| Asset lifecycle management          | Existing Assets domain                  |
| Permissions                         | RBAC, ABAC and Security                 |
| Persistent storage                  | Database and storage infrastructure     |
| Synchronisation                     | Offline Sync infrastructure             |

### 3.2 Architectural relationship

Conceptual consumption layers. This is not a verified Cargo dependency graph; the proposed foundation crates must be reconciled with existing dependencies.

### 3.3 Prohibited responsibilities

The crate shall not independently implement:

* Double-entry bookkeeping or journal posting.

* Ledger balances or ledger hash chains.

* Financial statement generation.

* Portfolio management and holdings.

* Securities trading and brokerage.

* Payment execution or settlement execution.

* Cryptocurrency custody.

* Financial instrument valuation engines.

* Expected credit loss calculations.

* Tax calculations.

* General-purpose contract execution.

* Organisation or user management.

* Database engines.

* Cryptographic primitives.

* Market price retrieval.

### 4\. Universal financial instrument coverage

### 4.1 Debt securities

| Instrument                  | Required support |
| --------------------------- | ---------------- |
| Government bonds            | Yes              |
| Sovereign bonds             | Yes              |
| Municipal bonds             | Yes              |
| Corporate bonds             | Yes              |
| Supranational bonds         | Yes              |
| Treasury bonds              | Yes              |
| Treasury bills              | Yes              |
| Treasury notes              | Yes              |
| Debentures                  | Yes              |
| Commercial paper            | Yes              |
| Medium-term notes           | Yes              |
| Zero-coupon bonds           | Yes              |
| Fixed-rate bonds            | Yes              |
| Floating-rate bonds         | Yes              |
| Inflation-linked bonds      | Yes              |
| Callable bonds              | Yes              |
| Puttable bonds              | Yes              |
| Convertible bonds           | Yes              |
| Perpetual bonds             | Yes              |
| Subordinated debt           | Yes              |
| Secured bonds               | Yes              |
| Unsecured bonds             | Yes              |
| Covered bonds               | Yes              |
| Green bonds                 | Yes              |
| Social bonds                | Yes              |
| Sustainability-linked bonds | Yes              |
| Catastrophe bonds           | Yes              |
| Distressed debt             | Yes              |
| Private debt securities     | Yes              |

### 4.2 Equity instruments

Support shall include ordinary shares, preference shares, participating shares, redeemable shares, convertible shares, non-voting shares, multiple-vote shares, restricted shares, private equity interests, partnership interests, cooperative shares, depositary receipts and other documented ownership instruments.

Voting rights, dividend rights, liquidation preferences, conversion rights and redemption terms shall be independently representable.

### 4.3 Credit instruments

The crate shall support definitions for personal loans, commercial loans, syndicated loans, mortgages, revolving credit facilities, overdrafts, credit lines, microfinance instruments, promissory notes, receivables financing and other contractual credit arrangements.

Actual outstanding balances, disbursements, repayments and loan schedules remain operational responsibilities.

### 4.4 Derivative instruments

| Category               | Examples                                         |
| ---------------------- | ------------------------------------------------ |
| Futures                | Commodity, currency, interest rate, equity       |
| Forwards               | FX forwards, commodity forwards                  |
| Options                | Calls, puts, European, American, Bermudan        |
| Swaps                  | Interest rate, currency, commodity               |
| Credit derivatives     | Credit default swaps, total return swaps         |
| Structured derivatives | Barrier, Asian, digital and basket options       |
| Volatility instruments | Variance and volatility swaps                    |
| Warrants               | Equity and other contractual warrants            |
| Embedded derivatives   | Conversion and index-linked contractual features |

### 4.5 Investment funds

The crate shall support mutual funds, exchange-traded funds, unit trusts, money-market funds, index funds, hedge funds, private equity funds, venture capital funds, real estate investment trusts and other collective investment instruments.

The instrument definition describes the fund interest and its terms, not the fund's portfolio holdings.

### 4.6 Structured financial instruments

Support shall include asset-backed securities, mortgage-backed securities, collateralised debt obligations, collateralised loan obligations, structured notes, credit-linked notes, principal-protected notes and securitised financial instruments.

### 4.7 Islamic financial instruments

Support shall include:

| Instrument or arrangement   | Definition coverage                                |
| --------------------------- | -------------------------------------------------- |
| Sukuk                       | Certificates and underlying contractual structures |
| Murabaha                    | Cost-plus sale financing terms                     |
| Mudarabah                   | Profit-sharing investment terms                    |
| Musharakah                  | Partnership financing terms                        |
| Ijarah                      | Lease-based financing terms                        |
| Salam                       | Forward purchase contractual terms                 |
| Istisna                     | Manufacturing or construction financing terms      |
| Wakalah                     | Agency-based investment terms                      |
| Qard                        | Loan contractual terms                             |
| Takaful-related instruments | Relevant financial rights and obligations          |

Accounting classification and Sharia compliance determinations must remain with appropriate accounting and compliance components.

### 4.8 Digital financial instruments

The crate shall support tokenised bonds, tokenised shares, tokenised fund units, digital securities, tokenised contractual rights, asset-backed tokens and other documented digital financial instruments.

A digital token's technical representation must not determine its accounting classification.

### 4.9 Trade finance instruments

Support shall include letters of credit, bills of exchange, bank guarantees, documentary credit arrangements, trade receivables, bankers' acceptances and related financial contracts.

### 4.10 Other financial and economic instruments

Support shall accommodate environmental instruments, royalty interests, revenue-sharing agreements, pension-related financial rights, insurance-linked securities and other contractual financial interests.

However, not every economic resource or contractual arrangement qualifies as a financial instrument under IFRS, IPSAS or national accounting standards.

The registry must distinguish general instrument classification from accounting-standard-specific classification.

### 5\. Comprehensive target directory structure

```text
rust/crates/common/financial_instruments/
│
├── Cargo.toml
├── README.md
├── FINANCIAL-INSTRUMENTS-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── instrument_id.rs
│   │   ├── definition_id.rs
│   │   ├── issue_id.rs
│   │   ├── series_id.rs
│   │   ├── class_id.rs
│   │   ├── tranche_id.rs
│   │   ├── namespace.rs
│   │   ├── external_identifier.rs
│   │   ├── canonical_identity.rs
│   │   ├── identity_resolution.rs
│   │   └── collision.rs
│   │
│   ├── definition/
│   │   ├── mod.rs
│   │   ├── instrument.rs
│   │   ├── instrument_type.rs
│   │   ├── instrument_family.rs
│   │   ├── instrument_template.rs
│   │   ├── attributes.rs
│   │   ├── metadata.rs
│   │   ├── effective_period.rs
│   │   ├── version.rs
│   │   ├── completeness.rs
│   │   └── extensions.rs
│   │
│   ├── standards/
│   │   ├── mod.rs
│   │   ├── isin/
│   │   │   ├── mod.rs
│   │   │   ├── identifier.rs
│   │   │   ├── validation.rs
│   │   │   ├── checksum.rs
│   │   │   └── mapping.rs
│   │   ├── cfi/
│   │   │   ├── mod.rs
│   │   │   ├── code.rs
│   │   │   ├── category.rs
│   │   │   ├── group.rs
│   │   │   ├── attributes.rs
│   │   │   └── validation.rs
│   │   ├── fisn/
│   │   │   ├── mod.rs
│   │   │   ├── short_name.rs
│   │   │   └── validation.rs
│   │   ├── figi/
│   │   │   ├── mod.rs
│   │   │   ├── identifier.rs
│   │   │   └── validation.rs
│   │   ├── cusip/
│   │   ├── sedol/
│   │   ├── upi/
│   │   ├── dti/
│   │   ├── mic_reference/
│   │   ├── lei_reference/
│   │   ├── local_identifiers/
│   │   └── cross_reference/
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── taxonomy.rs
│   │   ├── instrument_category.rs
│   │   ├── instrument_group.rs
│   │   ├── contractual_characteristics.rs
│   │   ├── negotiability.rs
│   │   ├── transferability.rs
│   │   ├── seniority.rs
│   │   ├── security_status.rs
│   │   ├── listing_status.rs
│   │   ├── maturity_class.rs
│   │   ├── underlying_class.rs
│   │   ├── classification_mapping.rs
│   │   └── custom_classification.rs
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── reader.rs
│   │   ├── builder.rs
│   │   ├── registration.rs
│   │   ├── lookup.rs
│   │   ├── catalogue.rs
│   │   ├── query.rs
│   │   ├── pagination.rs
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── identity.rs
│   │   │   ├── external_identifier.rs
│   │   │   ├── issuer.rs
│   │   │   ├── classification.rs
│   │   │   ├── currency.rs
│   │   │   ├── jurisdiction.rs
│   │   │   ├── maturity.rs
│   │   │   └── temporal.rs
│   │   ├── snapshots/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs
│   │   │   ├── snapshot_id.rs
│   │   │   ├── manifest.rs
│   │   │   ├── version.rs
│   │   │   ├── comparison.rs
│   │   │   └── retention.rs
│   │   ├── federation/
│   │   │   ├── mod.rs
│   │   │   ├── registry_identity.rs
│   │   │   ├── namespace_authority.rs
│   │   │   ├── registry_reference.rs
│   │   │   ├── conflict.rs
│   │   │   └── reconciliation.rs
│   │   └── overlay/
│   │       ├── mod.rs
│   │       ├── local.rs
│   │       ├── organisation.rs
│   │       ├── private.rs
│   │       └── resolution.rs
│   │
│   ├── instruments/
│   │   ├── mod.rs
│   │   │
│   │   ├── debt/
│   │   │   ├── mod.rs
│   │   │   ├── debt_instrument.rs
│   │   │   ├── bonds/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── bond.rs
│   │   │   │   ├── government.rs
│   │   │   │   ├── sovereign.rs
│   │   │   │   ├── municipal.rs
│   │   │   │   ├── corporate.rs
│   │   │   │   ├── supranational.rs
│   │   │   │   ├── fixed_rate.rs
│   │   │   │   ├── floating_rate.rs
│   │   │   │   ├── zero_coupon.rs
│   │   │   │   ├── inflation_linked.rs
│   │   │   │   ├── callable.rs
│   │   │   │   ├── puttable.rs
│   │   │   │   ├── convertible.rs
│   │   │   │   ├── perpetual.rs
│   │   │   │   ├── covered.rs
│   │   │   │   ├── subordinated.rs
│   │   │   │   └── sustainability_linked.rs
│   │   │   ├── debentures/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── debenture.rs
│   │   │   │   ├── secured.rs
│   │   │   │   ├── unsecured.rs
│   │   │   │   ├── redeemable.rs
│   │   │   │   └── convertible.rs
│   │   │   ├── money_market/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── treasury_bill.rs
│   │   │   │   ├── commercial_paper.rs
│   │   │   │   ├── bankers_acceptance.rs
│   │   │   │   └── short_term_note.rs
│   │   │   └── notes/
│   │   │       ├── mod.rs
│   │   │       ├── treasury_note.rs
│   │   │       ├── medium_term_note.rs
│   │   │       └── promissory_note.rs
│   │   │
│   │   ├── equity/
│   │   │   ├── mod.rs
│   │   │   ├── equity_instrument.rs
│   │   │   ├── ordinary_share.rs
│   │   │   ├── preference_share.rs
│   │   │   ├── participating_share.rs
│   │   │   ├── redeemable_share.rs
│   │   │   ├── convertible_share.rs
│   │   │   ├── restricted_share.rs
│   │   │   ├── non_voting_share.rs
│   │   │   ├── multiple_vote_share.rs
│   │   │   ├── private_equity.rs
│   │   │   ├── cooperative_share.rs
│   │   │   ├── partnership_interest.rs
│   │   │   └── depositary_receipt.rs
│   │   │
│   │   ├── credit/
│   │   │   ├── mod.rs
│   │   │   ├── credit_instrument.rs
│   │   │   ├── loan.rs
│   │   │   ├── mortgage.rs
│   │   │   ├── syndicated_loan.rs
│   │   │   ├── revolving_credit.rs
│   │   │   ├── credit_line.rs
│   │   │   ├── overdraft.rs
│   │   │   ├── microfinance.rs
│   │   │   ├── receivable.rs
│   │   │   └── factoring.rs
│   │   │
│   │   ├── deposits/
│   │   │   ├── mod.rs
│   │   │   ├── demand_deposit.rs
│   │   │   ├── term_deposit.rs
│   │   │   ├── savings_deposit.rs
│   │   │   └── certificate_of_deposit.rs
│   │   │
│   │   ├── derivatives/
│   │   │   ├── mod.rs
│   │   │   ├── derivative.rs
│   │   │   ├── futures/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── contract.rs
│   │   │   │   ├── commodity.rs
│   │   │   │   ├── currency.rs
│   │   │   │   ├── equity.rs
│   │   │   │   └── interest_rate.rs
│   │   │   ├── forwards/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── contract.rs
│   │   │   │   ├── foreign_exchange.rs
│   │   │   │   ├── commodity.rs
│   │   │   │   └── non_deliverable.rs
│   │   │   ├── options/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── contract.rs
│   │   │   │   ├── call.rs
│   │   │   │   ├── put.rs
│   │   │   │   ├── exercise_style.rs
│   │   │   │   ├── barrier.rs
│   │   │   │   ├── asian.rs
│   │   │   │   ├── digital.rs
│   │   │   │   └── basket.rs
│   │   │   ├── swaps/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── contract.rs
│   │   │   │   ├── interest_rate.rs
│   │   │   │   ├── currency.rs
│   │   │   │   ├── commodity.rs
│   │   │   │   ├── total_return.rs
│   │   │   │   ├── credit_default.rs
│   │   │   │   ├── variance.rs
│   │   │   │   └── volatility.rs
│   │   │   ├── warrants/
│   │   │   └── embedded/
│   │   │
│   │   ├── funds/
│   │   │   ├── mod.rs
│   │   │   ├── fund_interest.rs
│   │   │   ├── mutual_fund.rs
│   │   │   ├── exchange_traded_fund.rs
│   │   │   ├── unit_trust.rs
│   │   │   ├── index_fund.rs
│   │   │   ├── money_market_fund.rs
│   │   │   ├── hedge_fund.rs
│   │   │   ├── private_equity_fund.rs
│   │   │   ├── venture_capital_fund.rs
│   │   │   └── real_estate_investment_trust.rs
│   │   │
│   │   ├── structured/
│   │   │   ├── mod.rs
│   │   │   ├── structured_note.rs
│   │   │   ├── asset_backed.rs
│   │   │   ├── mortgage_backed.rs
│   │   │   ├── collateralised_debt.rs
│   │   │   ├── collateralised_loan.rs
│   │   │   ├── credit_linked.rs
│   │   │   ├── principal_protected.rs
│   │   │   ├── tranche.rs
│   │   │   └── waterfall_terms.rs
│   │   │
│   │   ├── islamic_finance/
│   │   │   ├── mod.rs
│   │   │   ├── sukuk.rs
│   │   │   ├── murabaha.rs
│   │   │   ├── mudarabah.rs
│   │   │   ├── musharakah.rs
│   │   │   ├── ijarah.rs
│   │   │   ├── salam.rs
│   │   │   ├── istisna.rs
│   │   │   ├── wakalah.rs
│   │   │   └── qard.rs
│   │   │
│   │   ├── trade_finance/
│   │   │   ├── mod.rs
│   │   │   ├── letter_of_credit.rs
│   │   │   ├── bill_of_exchange.rs
│   │   │   ├── documentary_credit.rs
│   │   │   ├── bank_guarantee.rs
│   │   │   └── trade_receivable.rs
│   │   │
│   │   ├── digital/
│   │   │   ├── mod.rs
│   │   │   ├── tokenised_security.rs
│   │   │   ├── tokenised_bond.rs
│   │   │   ├── tokenised_equity.rs
│   │   │   ├── tokenised_fund.rs
│   │   │   ├── asset_backed_token.rs
│   │   │   ├── network_reference.rs
│   │   │   └── token_reference.rs
│   │   │
│   │   ├── environmental/
│   │   │   ├── mod.rs
│   │   │   ├── carbon_credit.rs
│   │   │   ├── emission_allowance.rs
│   │   │   └── environmental_certificate.rs
│   │   │
│   │   ├── insurance_linked/
│   │   │   ├── mod.rs
│   │   │   ├── catastrophe_bond.rs
│   │   │   └── insurance_linked_security.rs
│   │   │
│   │   ├── hybrid/
│   │   │   ├── mod.rs
│   │   │   ├── compound_instrument.rs
│   │   │   ├── conversion_feature.rs
│   │   │   └── component_reference.rs
│   │   │
│   │   └── custom/
│   │       ├── mod.rs
│   │       ├── custom_instrument.rs
│   │       ├── custom_template.rs
│   │       ├── schema.rs
│   │       ├── registration.rs
│   │       └── validation.rs
│   │
│   ├── contractual_terms/
│   │   ├── mod.rs
│   │   ├── terms.rs
│   │   ├── term_id.rs
│   │   ├── term_version.rs
│   │   ├── denomination.rs
│   │   ├── face_value.rs
│   │   ├── nominal_value.rs
│   │   ├── notional_value.rs
│   │   ├── issue_price.rs
│   │   ├── redemption_price.rs
│   │   ├── contractual_rate.rs
│   │   ├── payment_frequency.rs
│   │   ├── day_count_reference.rs
│   │   ├── calendar_reference.rs
│   │   ├── business_day_convention.rs
│   │   ├── settlement_terms.rs
│   │   ├── transfer_terms.rs
│   │   ├── amendment.rs
│   │   ├── termination.rs
│   │   └── conditions/
│   │       ├── mod.rs
│   │       ├── condition.rs
│   │       ├── trigger.rs
│   │       ├── threshold.rs
│   │       ├── observation_reference.rs
│   │       └── conditional_terms.rs
│   │
│   ├── cash_flow_terms/
│   │   ├── mod.rs
│   │   ├── cash_flow_definition.rs
│   │   ├── payment_terms.rs
│   │   ├── principal_terms.rs
│   │   ├── coupon_terms.rs
│   │   ├── dividend_terms.rs
│   │   ├── distribution_terms.rs
│   │   ├── fee_terms.rs
│   │   ├── fixed_rate.rs
│   │   ├── floating_rate.rs
│   │   ├── index_linked.rs
│   │   ├── variable_rate.rs
│   │   ├── step_up.rs
│   │   ├── step_down.rs
│   │   ├── payment_in_kind.rs
│   │   ├── deferred_payment.rs
│   │   ├── contingent_payment.rs
│   │   └── schedule_definition.rs
│   │
│   ├── parties/
│   │   ├── mod.rs
│   │   ├── party_reference.rs
│   │   ├── issuer_reference.rs
│   │   ├── counterparty_reference.rs
│   │   ├── guarantor_reference.rs
│   │   ├── trustee_reference.rs
│   │   ├── custodian_reference.rs
│   │   ├── calculation_agent_reference.rs
│   │   ├── paying_agent_reference.rs
│   │   └── party_role.rs
│   │
│   ├── rights/
│   │   ├── mod.rs
│   │   ├── financial_right.rs
│   │   ├── payment_right.rs
│   │   ├── voting_right.rs
│   │   ├── dividend_right.rs
│   │   ├── conversion_right.rs
│   │   ├── redemption_right.rs
│   │   ├── participation_right.rs
│   │   ├── liquidation_right.rs
│   │   ├── subscription_right.rs
│   │   └── transfer_right.rs
│   │
│   ├── obligations/
│   │   ├── mod.rs
│   │   ├── contractual_obligation.rs
│   │   ├── principal_obligation.rs
│   │   ├── interest_obligation.rs
│   │   ├── delivery_obligation.rs
│   │   ├── contingent_obligation.rs
│   │   ├── guarantee_terms.rs
│   │   └── performance_condition.rs
│   │
│   ├── collateral_terms/
│   │   ├── mod.rs
│   │   ├── collateral_reference.rs
│   │   ├── collateral_type.rs
│   │   ├── eligibility_terms.rs
│   │   ├── security_interest.rs
│   │   ├── priority.rs
│   │   ├── margin_terms.rs
│   │   ├── haircut_terms.rs
│   │   └── release_conditions.rs
│   │
│   ├── covenants/
│   │   ├── mod.rs
│   │   ├── covenant.rs
│   │   ├── financial_covenant.rs
│   │   ├── affirmative_covenant.rs
│   │   ├── negative_covenant.rs
│   │   ├── reporting_covenant.rs
│   │   ├── cross_default.rs
│   │   ├── cure_period.rs
│   │   └── waiver_terms.rs
│   │
│   ├── maturity/
│   │   ├── mod.rs
│   │   ├── maturity_definition.rs
│   │   ├── fixed_maturity.rs
│   │   ├── perpetual.rs
│   │   ├── extension_terms.rs
│   │   ├── early_redemption.rs
│   │   ├── partial_redemption.rs
│   │   └── termination_conditions.rs
│   │
│   ├── underlying/
│   │   ├── mod.rs
│   │   ├── underlying_reference.rs
│   │   ├── instrument_reference.rs
│   │   ├── currency_reference.rs
│   │   ├── commodity_reference.rs
│   │   ├── index_reference.rs
│   │   ├── benchmark_reference.rs
│   │   ├── basket.rs
│   │   └── reference_validation.rs
│   │
│   ├── issuance/
│   │   ├── mod.rs
│   │   ├── issue_definition.rs
│   │   ├── series_definition.rs
│   │   ├── class_definition.rs
│   │   ├── tranche_definition.rs
│   │   ├── programme_reference.rs
│   │   └── offering_terms.rs
│   │
│   ├── markets/
│   │   ├── mod.rs
│   │   ├── market_reference.rs
│   │   ├── listing_reference.rs
│   │   ├── trading_symbol.rs
│   │   ├── quotation_convention.rs
│   │   ├── lot_size.rs
│   │   ├── tick_size.rs
│   │   ├── listing_period.rs
│   │   └── settlement_convention.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── status.rs
│   │   ├── transition.rs
│   │   ├── announcement.rs
│   │   ├── issuance.rs
│   │   ├── activation.rs
│   │   ├── amendment.rs
│   │   ├── suspension.rs
│   │   ├── maturity.rs
│   │   ├── redemption.rs
│   │   ├── conversion.rs
│   │   ├── restructuring.rs
│   │   ├── default.rs
│   │   ├── cancellation.rs
│   │   ├── delisting.rs
│   │   └── history.rs
│   │
│   ├── corporate_actions/
│   │   ├── mod.rs
│   │   ├── action_definition.rs
│   │   ├── dividend.rs
│   │   ├── stock_split.rs
│   │   ├── reverse_split.rs
│   │   ├── rights_issue.rs
│   │   ├── bonus_issue.rs
│   │   ├── tender_offer.rs
│   │   ├── buyback.rs
│   │   ├── merger.rs
│   │   ├── spin_off.rs
│   │   ├── conversion.rs
│   │   ├── redemption.rs
│   │   ├── record_date.rs
│   │   ├── ex_date.rs
│   │   └── effective_date.rs
│   │
│   ├── relationships/
│   │   ├── mod.rs
│   │   ├── relationship.rs
│   │   ├── predecessor.rs
│   │   ├── successor.rs
│   │   ├── underlying.rs
│   │   ├── component.rs
│   │   ├── equivalent_listing.rs
│   │   └── graph_validation.rs
│   │
│   ├── jurisdiction/
│   │   ├── mod.rs
│   │   ├── jurisdiction_reference.rs
│   │   ├── governing_law.rs
│   │   ├── issuance_jurisdiction.rs
│   │   ├── listing_jurisdiction.rs
│   │   └── legal_reference.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_definition.rs
│   │   ├── historical_identifier.rs
│   │   ├── historical_terms.rs
│   │   ├── historical_listing.rs
│   │   ├── historical_issuer.rs
│   │   ├── historical_lookup.rs
│   │   └── timeline.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── search.rs
│   │   ├── filter.rs
│   │   ├── identifier_search.rs
│   │   ├── issuer_search.rs
│   │   ├── name_search.rs
│   │   ├── classification_search.rs
│   │   └── ambiguity.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── identity.rs
│   │   ├── definition.rs
│   │   ├── classification.rs
│   │   ├── currency.rs
│   │   ├── contractual_terms.rs
│   │   ├── payment_terms.rs
│   │   ├── maturity.rs
│   │   ├── parties.rs
│   │   ├── relationships.rs
│   │   ├── lifecycle.rs
│   │   ├── completeness.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── prospectus_reference.rs
│   │   ├── contract_reference.rs
│   │   ├── publication.rs
│   │   ├── evidence.rs
│   │   ├── field_provenance.rs
│   │   ├── verification_status.rs
│   │   ├── licensing.rs
│   │   └── source_history.rs
│   │
│   ├── integrity/
│   │   ├── mod.rs
│   │   ├── canonical_representation.rs
│   │   ├── digest_reference.rs
│   │   ├── manifest_validation.rs
│   │   ├── signature_envelope.rs
│   │   ├── verifier.rs
│   │   └── integrity_report.rs
│   │
│   ├── interoperability/
│   │   ├── mod.rs
│   │   ├── canonical_schema.rs
│   │   ├── schema_version.rs
│   │   ├── external_mapping.rs
│   │   ├── import.rs
│   │   ├── export.rs
│   │   ├── json.rs
│   │   ├── csv.rs
│   │   └── reference_data_mapping.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_debenture.rs
│   │   ├── legacy_share_class.rs
│   │   ├── legacy_investment.rs
│   │   ├── legacy_loan.rs
│   │   ├── legacy_ifrs_asset.rs
│   │   ├── migration_mapping.rs
│   │   └── compatibility_report.rs
│   │
│   ├── updates/
│   │   ├── mod.rs
│   │   ├── update_package.rs
│   │   ├── update_manifest.rs
│   │   ├── change_set.rs
│   │   ├── delta.rs
│   │   ├── staging.rs
│   │   ├── verification.rs
│   │   ├── activation.rs
│   │   ├── rollback.rs
│   │   ├── conflict.rs
│   │   └── recovery.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── registry_health.rs
│       ├── coverage_report.rs
│       ├── integrity_status.rs
│       ├── compatibility_status.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── standards/
│   │   ├── isin/
│   │   ├── cfi/
│   │   ├── fisn/
│   │   ├── figi/
│   │   ├── cusip/
│   │   ├── sedol/
│   │   ├── upi/
│   │   └── dti/
│   ├── classifications/
│   ├── templates/
│   │   ├── debt/
│   │   ├── equity/
│   │   ├── credit/
│   │   ├── deposits/
│   │   ├── derivatives/
│   │   ├── funds/
│   │   ├── structured/
│   │   ├── islamic_finance/
│   │   ├── trade_finance/
│   │   ├── digital/
│   │   └── hybrid/
│   ├── contractual_terms/
│   ├── reference_datasets/
│   ├── historical/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── standards/
│   ├── instrument_specifications/
│   ├── data_governance/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── standards/
│   ├── completeness/
│   ├── classification/
│   ├── registry/
│   ├── debt/
│   ├── equity/
│   ├── credit/
│   ├── deposits/
│   ├── derivatives/
│   ├── funds/
│   ├── structured/
│   ├── islamic_finance/
│   ├── trade_finance/
│   ├── digital/
│   ├── hybrid/
│   ├── contractual_terms/
│   ├── rights/
│   ├── obligations/
│   ├── collateral_terms/
│   ├── corporate_actions/
│   ├── lifecycle/
│   ├── historical/
│   ├── provenance/
│   ├── integrity/
│   ├── updates/
│   ├── recovery/
│   ├── compatibility/
│   ├── interoperability/
│   ├── concurrency/
│   ├── property/
│   ├── fuzz/
│   ├── offline/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── lookup.rs
    ├── classification.rs
    ├── registry_loading.rs
    ├── contractual_validation.rs
    ├── historical_lookup.rs
    └── concurrent_readers.rs
```

The structure represents proposed responsibilities, not existing files. Directories must be expanded into independently justified implementations and must not be populated with empty placeholder modules.

Instrument-specific modules should reuse composable contractual primitives. For example, a callable floating-rate corporate bond must not require three competing bond implementations.

### 6\. International standards

The crate shall support international and regional instrument identification standards without making any single standard mandatory for all instruments.

| Standard         | Responsibility                                       |
| ---------------- | ---------------------------------------------------- |
| ISO 6166 — ISIN  | International securities identification              |
| ISO 10962 — CFI  | Financial instrument classification                  |
| ISO 18774 — FISN | Financial instrument short names                     |
| ISO 4914 — UPI   | OTC derivative product identification                |
| ISO 24165 — DTI  | Digital token identification                         |
| FIGI             | Financial instrument identification                  |
| CUSIP            | Securities identification                            |
| SEDOL            | Securities identification                            |
| ISO 10383 — MIC  | Financial market references                          |
| ISO 17442 — LEI  | Legal entity references                              |
| ISO 4217         | Currency references                                  |
| ISO 20022        | Financial messaging interoperability                 |
| FpML             | Financial product representation interoperability    |
| FIX              | Financial instrument reference-data interoperability |

### 6.1 Accounting standards integration

The crate shall provide the contractual facts required by accounting standards, including IFRS 9, IFRS 7, IAS 32, IFRS 13, IPSAS 41, applicable AAOIFI standards and national accounting frameworks.

It must not implement those accounting standards independently of the existing accounting and calculation crates.

For example, an instrument's contractual characteristics may support an IFRS 9 SPPI assessment, but the assessment itself belongs to the IFRS accounting infrastructure.

### 7\. Canonical instrument identity

A financial instrument's identity must remain independent of its name, ticker, trading venue, market price or accounting treatment.

### 7.1 Identity hierarchy

| Identity               | Purpose                                 |
| ---------------------- | --------------------------------------- |
| InstrumentId           | Permanent canonical instrument identity |
| InstrumentDefinitionId | Immutable definition revision           |
| InstrumentFamilyId     | Related instrument family               |
| IssueId                | Specific instrument issuance            |
| SeriesId               | Instrument series                       |
| ClassId                | Share or instrument class               |
| TrancheId              | Specific contractual tranche            |
| ListingId              | Trading venue listing                   |
| RegistrySnapshotId     | Exact reference-data snapshot           |

A share may be listed on several exchanges under different trading symbols without becoming several independent financial instruments.

Similarly, two unrelated instruments using the same ticker must not be treated as identical.

### 7.2 Namespaced identifiers

```text
isin/
figi/
cusip/
sedol/
upi/
dti/
issuer/
private/
organisation/
historical/
custom/
```

Namespaces must be extensible and independently verifiable.

### 7.3 Identifier validation

The crate shall validate applicable identifier syntax, checksum rules, namespace authority, temporal validity, identifier collisions and cross-reference consistency.

A syntactically valid ISIN does not establish that the instrument exists. Existence and authoritative registration must be verified separately.

### 8\. Canonical financial instrument definition

The following illustrates the proposed Rust data contract.

```rust
pub struct FinancialInstrumentDefinition {
    pub instrument_id: InstrumentId,
    pub definition_id: InstrumentDefinitionId,

    pub identifiers: InstrumentIdentifiers,
    pub classification: InstrumentClassification,

    pub names: InstrumentNames,
    pub issuance: IssuanceDefinition,

    pub denomination: DenominationTerms,
    pub contractual_terms: ContractualTerms,
    pub cash_flow_terms: CashFlowTerms,

    pub parties: Vec<InstrumentPartyReference>,
    pub rights: Vec<FinancialRight>,
    pub obligations: Vec<ContractualObligation>,

    pub collateral_terms: Vec<CollateralTerms>,
    pub covenants: Vec<CovenantDefinition>,

    pub maturity: MaturityDefinition,
    pub underlying: Vec<UnderlyingReference>,

    pub lifecycle: InstrumentLifecycle,
    pub effective_period: EffectivePeriod,

    pub relationships: Vec<InstrumentRelationship>,
    pub jurisdictions: Vec<JurisdictionReference>,

    pub provenance: InstrumentProvenance,
    pub extensions: InstrumentExtensions,
}
```

These types are proposed contracts, not existing Rust types verified in the repository.

The definition must not contain portfolio balances, actual holdings, market valuations, impairment allowances or ledger entries.

### 8.1 Separation of instrument and position

| Instrument definition     | Organisation-specific position        |
| ------------------------- | ------------------------------------- |
| Bond face value           | Number of bonds owned                 |
| Coupon rate               | Interest received                     |
| Maturity date             | Outstanding investment balance        |
| Issuer                    | Investing organisation                |
| Redemption terms          | Actual redemption proceeds            |
| Contractual currency      | Functional reporting currency         |
| Instrument classification | Accounting measurement classification |

The same instrument definition may be referenced by millions of independent positions without duplicating its contractual terms.

### 9\. Composable instrument architecture

Vimbai must not require a new Rust implementation for every combination of financial instrument features.

For example, a bond could simultaneously be:

### Composite bond definition

Corporate issuer

Floating-rate coupon

Secured debt

Callable

Subordinated

Inflation-linked

Multi-currency settlement

Sustainability-linked

One canonical instrument definition

Validated composition of contractual characteristics

The architecture shall therefore use reusable contractual terms, typed capabilities, versioned templates and validated extensions.

New combinations of supported characteristics must be representable through data.

Entirely new computational semantics may require new reviewed implementation code in the appropriate calculation crate. Arbitrary executable code must not be accepted as an instrument definition.

### 10\. Comprehensive bond architecture

### 10.1 Bond definition

```rust
pub struct BondTerms {
    pub denomination: DenominationTerms,
    pub face_value: ExactAmount,

    pub issue_date: EffectiveDate,
    pub maturity: MaturityDefinition,

    pub coupon: CouponTerms,
    pub redemption: RedemptionTerms,

    pub seniority: SeniorityDefinition,
    pub collateral: Vec<CollateralReference>,

    pub optionality: Vec<ContractualOption>,
    pub covenants: Vec<CovenantDefinition>,
}
```

`ExactAmount` represents an intended shared exact-value contract; its final implementation must reuse or reconcile with existing `Money` primitives.

### 10.2 Required bond characteristics

| Characteristic            | Responsibility                       |
| ------------------------- | ------------------------------------ |
| Face value                | Contractual definition               |
| Issue price               | Original contractual issue terms     |
| Coupon rate               | Contractual rate definition          |
| Coupon frequency          | Payment schedule terms               |
| Day-count convention      | Shared calendar reference            |
| Maturity                  | Contractual maturity definition      |
| Redemption price          | Contractual redemption terms         |
| Call option               | Issuer redemption rights             |
| Put option                | Holder redemption rights             |
| Conversion                | Contractual conversion terms         |
| Collateral                | Referenced security arrangements     |
| Seniority                 | Contractual repayment priority       |
| Covenants                 | Contractual restrictions             |
| Default conditions        | Contractual default definitions      |
| Index linkage             | Reference index and adjustment terms |
| Sustainability conditions | Contractual performance-linked terms |

### 10.3 Illustrative bond

Illustrative instrument definition

### Government Bond — Example Series A

Face value

### $1,000

Annual coupon

### 8%

Contractual term

### 10 years

Coupon frequency

### Semiannual

Denomination

USD

Coupon type

Fixed

Redemption

At face value

Issuer

Example government

Classification

Debt security

Verification

Illustrative only

The financial instrument crate stores these terms. It does not calculate the bond's current market value, effective yield, impairment allowance or accounting carrying amount.

### 11\. Contractual cash-flow terms

The crate shall describe contractual payment structures independently of actual cash-flow execution.

| Cash-flow characteristic     | Support |
| ---------------------------- | ------- |
| Fixed payments               | Yes     |
| Floating payments            | Yes     |
| Variable payments            | Yes     |
| Principal repayment          | Yes     |
| Coupon payments              | Yes     |
| Dividend terms               | Yes     |
| Profit-sharing distributions | Yes     |
| Payment-in-kind              | Yes     |
| Deferred payments            | Yes     |
| Contingent payments          | Yes     |
| Index-linked payments        | Yes     |
| Step-up and step-down rates  | Yes     |
| Balloon payments             | Yes     |
| Amortising principal terms   | Yes     |
| Irregular payment schedules  | Yes     |
| Multi-currency payment legs  | Yes     |

The crate must distinguish contractual schedules from calculated schedules and actual settlements.

Actual payment amounts, accrued interest, outstanding principal and cash-flow projections shall be calculated by the owning financial calculation or domain component.

Unknown payment frequencies must not default to monthly, addressing the observed behaviour in the existing debenture implementation.

### 12\. Exact contractual arithmetic

Financial instrument definitions frequently contain monetary values, ratios, quantities, interest rates and conversion factors.

All authoritative contractual numeric values must have exact representations.

| Numeric field        | Representation requirement                                |
| -------------------- | --------------------------------------------------------- |
| Face value           | Exact decimal or applicable exact monetary representation |
| Issue price          | Exact decimal                                             |
| Coupon rate          | Exact decimal or rational                                 |
| Conversion ratio     | Exact rational where applicable                           |
| Participation rate   | Exact decimal or rational                                 |
| Strike price         | Exact monetary representation                             |
| Notional value       | Exact monetary representation                             |
| Share quantity       | Exact integer or fractional quantity                      |
| Contract multiplier  | Exact numeric representation                              |
| Collateral threshold | Exact monetary or ratio representation                    |

Floating-point values may be appropriate for certain statistical and numerical models, but must not become the authoritative representation of contractual monetary amounts.

The existing `vimbai_common::Money` implementation must not be duplicated.

Any precision limitations in existing wire adapters must be handled explicitly rather than silently truncating instrument terms.

### 13\. Rights and obligations

Financial instruments shall support independently defined contractual rights and obligations.

### 13.1 Financial rights

The rights module shall represent rights to receive cash, receive another financial asset, receive dividends, participate in profits, vote, convert an instrument, redeem an instrument, subscribe to additional securities or participate in liquidation proceeds.

### 13.2 Financial obligations

The obligations module shall represent contractual obligations to pay principal, pay interest, deliver an underlying asset, exchange financial instruments, satisfy guarantee conditions or perform other documented contractual commitments.

These definitions do not establish that a particular organisation currently holds the right or owes the obligation.

Actual ownership, counterparty exposure and outstanding obligations remain domain responsibilities.

### 14\. Collateral and security terms

The crate shall support secured and unsecured financial instruments.

Collateral definitions must reference economic resources without duplicating the underlying asset registry.

| Collateral term      | Meaning                                      |
| -------------------- | -------------------------------------------- |
| Collateral reference | Identifies the pledged resource              |
| Eligibility          | Permitted collateral characteristics         |
| Security interest    | Contractual security arrangement             |
| Priority             | Contractual priority of claims               |
| Margin requirement   | Contractual collateral requirement           |
| Haircut              | Contractually specified valuation adjustment |
| Substitution terms   | Conditions for replacing collateral          |
| Release conditions   | Conditions for releasing collateral          |

Actual collateral valuation, margin calculation, custody and enforcement remain outside the crate.

### 15\. Covenants and contractual conditions

The crate shall support financial covenants, affirmative covenants, negative covenants, reporting requirements, cross-default clauses, cure periods, waivers and contingent contractual conditions.

A covenant may reference a financial ratio, reporting obligation, external benchmark or contractual threshold.

For example, a bond may specify a maximum debt-to-equity ratio.

The instrument crate stores the threshold and contractual definition. Existing accounting, risk and financial calculation components evaluate whether the organisation satisfies it.

Vimbai Intelligence may consume the resulting evidence to identify possible breaches without requiring generative AI.

### 16\. Underlying instruments and economic resources

Derivatives and structured instruments may reference other instruments or economic resources.

Supported underlying references shall include currencies, securities, commodities, interest rates, market indices, inflation indices, credit instruments, environmental assets and baskets of underlying resources.

References must use canonical identities rather than copied definitions.

Circular or otherwise invalid underlying relationships must be detected where prohibited by the applicable instrument model.

The crate shall not duplicate the currency, commodities, units or market-data registries.

### 17\. Derivative architecture

### 17.1 Derivative definition

```rust
pub struct DerivativeTerms {
    pub underlying: Vec<UnderlyingReference>,

    pub notional: NotionalDefinition,
    pub contract_multiplier: ExactRatio,

    pub payment_legs: Vec<PaymentLegDefinition>,

    pub strike: Option<StrikeDefinition>,
    pub exercise: Option<ExerciseTerms>,

    pub maturity: MaturityDefinition,
    pub settlement: SettlementTerms,

    pub collateral: Vec<CollateralTerms>,
}
```

### 17.2 Required derivative characteristics

| Characteristic                | Support |
| ----------------------------- | ------- |
| Underlying instrument         | Yes     |
| Underlying commodity          | Yes     |
| Underlying currency           | Yes     |
| Multiple underlying assets    | Yes     |
| Contract multiplier           | Yes     |
| Notional amount               | Yes     |
| Strike price                  | Yes     |
| Exercise style                | Yes     |
| Expiration                    | Yes     |
| Physical settlement           | Yes     |
| Cash settlement               | Yes     |
| Multiple payment legs         | Yes     |
| Conditional settlement        | Yes     |
| Barrier conditions            | Yes     |
| Reference observation periods | Yes     |
| Embedded contractual options  | Yes     |

Derivative pricing, sensitivity calculations, hedge effectiveness, margin exposure and risk simulation remain calculation responsibilities.

### 18\. Equity instrument architecture

The new crate must expand shared equity definitions while preserving the existing Equity domain.

### 18.1 Equity class characteristics

An equity instrument definition shall support:

* Nominal or par value.

* No-par-value shares.

* Voting rights and voting ratios.

* Dividend preferences.

* Cumulative or non-cumulative distributions.

* Participation rights.

* Redemption rights.

* Conversion rights.

* Liquidation preferences.

* Transfer restrictions.

* Subscription rights.

* Multiple classes and series.

The existing fixed voting-right categories should be migrated into extensible contractual rights.

The new crate must not maintain the number of shares authorised, issued, repurchased or held by a particular organisation as operational state.

Those counters remain with the Equity domain, subject to its existing consistency and authorisation requirements.

### 19\. Structured and hybrid instruments

Complex instruments may contain several contractual components.

A convertible bond, for example, can contain debt characteristics and a contractual conversion feature.

The instrument crate defines component relationships. Accounting determines whether components require separation for recognition and measurement under the applicable standards.

Structured products must support tranche definitions, contractual payment priorities, underlying references and waterfall terms without implementing the actual distribution engine.

### 20\. Issuers and counterparties

The crate shall reference legal entities and contractual parties without duplicating Vimbai's organisation or identity systems.

| Party role        | Purpose                                    |
| ----------------- | ------------------------------------------ |
| Issuer            | Entity issuing the instrument              |
| Borrower          | Party receiving financing                  |
| Lender            | Contractual financing provider             |
| Guarantor         | Party providing a guarantee                |
| Trustee           | Referenced trustee                         |
| Custodian         | Referenced custody provider                |
| Paying agent      | Contractual payment agent                  |
| Calculation agent | Contractually designated calculation party |
| Counterparty      | Party to a financial contract              |

Public securities definitions should not contain unnecessary private holder information.

Private bilateral instruments may reference counterparties through access-controlled identities.

### 21\. Financial markets and listings

An instrument can have multiple listings and trading identifiers.

Listing metadata shall support market references, trading symbols, listing dates, delisting dates, quotation conventions, trading denominations, lot sizes, tick sizes and settlement conventions.

The crate shall not implement order books, trade matching, brokerage connectivity, market execution or live market-price retrieval.

General market identifiers should reference shared standards infrastructure when available.

### 22\. Instrument lifecycle

Illustrative lifecycle branches. Actual instruments may have different, overlapping or reversible statuses.

Lifecycle status must be temporal and extensible.

An instrument may be delisted while remaining legally outstanding. A defaulted bond may subsequently be restructured. A matured instrument may retain unresolved payment obligations.

The crate must not equate maturity, delisting, redemption and extinguishment.

### 23\. Corporate action definitions

The crate shall provide canonical definitions of instrument-related corporate actions.

| Corporate action | Reference-data responsibility         |
| ---------------- | ------------------------------------- |
| Dividend         | Distribution terms and relevant dates |
| Stock split      | Exact split ratio                     |
| Reverse split    | Exact consolidation ratio             |
| Rights issue     | Subscription rights and terms         |
| Bonus issue      | Distribution ratio                    |
| Tender offer     | Offer terms                           |
| Buyback          | Published buyback conditions          |
| Merger           | Instrument replacement relationships  |
| Spin-off         | Distribution relationships            |
| Conversion       | Conversion terms                      |
| Redemption       | Redemption conditions                 |
| Restructuring    | Amended contractual terms             |

Actual entitlement calculations, portfolio adjustments, ownership changes and accounting postings must remain in their owning components.

The existing `equity/src/share_events.rs` and `capital_valuation/src/corporate_events.rs` must be inspected further before migration to ensure their operational and calculation responsibilities remain intact.

### 24\. Historical preservation and temporal architecture

Every instrument definition shall support historical reconstruction.

Relevant temporal dimensions include issuance date, effective date, contractual amendment date, publication date, maturity date, recording date, verification date and historical definition revision.

The crate should distinguish effective time from knowledge time.

For example, a contractual amendment may become effective on 1 January but only be entered into Vimbai on 15 January.

The registry must preserve both facts.

This enables accounting and reporting components to distinguish the contractual position applicable at a historical date from information that became available later.

Historical revisions must never silently overwrite previously referenced instrument definitions.

### 25\. Universal instrument registry

Unlike official currencies, individual financial instruments are created continuously by governments, corporations, financial institutions and private counterparties.

Vimbai cannot guarantee that every individual instrument worldwide is bundled into every installation.

The required architecture is therefore:

| Registry layer            | Purpose                                               |
| ------------------------- | ----------------------------------------------------- |
| Baseline registry         | Instrument categories, schemas and reusable templates |
| Public reference registry | Licensed public instrument definitions                |
| Historical registry       | Matured, redeemed and delisted instruments            |
| Federated registry        | Independently managed reference data                  |
| Organisation registry     | Private organisation-specific instruments             |
| Local registry            | Offline and user-defined instruments                  |

All recognised instrument categories must be supported, while individual instrument definitions must be importable or registerable without recompilation.

### 25.1 Registry isolation

Private instruments must not automatically become visible to other organisations.

A locally registered loan, private security or bilateral derivative may contain commercially sensitive information.

Federated registries must support namespace isolation, controlled publication and deterministic conflict resolution.

### 25.2 Immutable snapshots

Activated instrument reference-data snapshots shall be immutable and independently identifiable.

Readers must be able to pin a snapshot for the duration of an operation.

A reference-data update must not change the contractual meaning of an already recorded financial transaction.

### 26\. Registry public interfaces

Illustrative public interfaces:

```rust
pub trait FinancialInstrumentRegistry {
    fn resolve(
        &self,
        query: &InstrumentQuery,
    ) -> Result<InstrumentResolution, InstrumentError>;

    fn definition(
        &self,
        id: &InstrumentDefinitionId,
    ) -> Result<InstrumentDefinitionRef, InstrumentError>;

    fn search(
        &self,
        query: &InstrumentSearch,
    ) -> Result<InstrumentSearchResult, InstrumentError>;

    fn snapshot_id(
        &self,
    ) -> &RegistrySnapshotId;
}
```

Additional interfaces shall support template registration, contractual validation, historical resolution, identifier mapping, registry import, snapshot comparison and authenticated update validation.

Ordinary lookup operations must not require network access, a database server or a business-domain runtime.

### 27\. Custom financial instruments

Vimbai must allow users and organisations to register instruments that do not have internationally recognised identifiers.

Examples include private loans, family financing agreements, community bonds, cooperative shares, private investment contracts, unlisted securities and local financing arrangements.

Custom definitions shall use versioned schemas and namespaced identities.

A new custom instrument type may combine supported contractual characteristics without modifying the accounting or ledger source code.

Unsupported contractual semantics must produce explicit errors rather than silently being treated as an existing instrument type.

### 28\. Data governance and authoritative sources

| Source                          | Responsibility                          |
| ------------------------------- | --------------------------------------- |
| National numbering agencies     | Securities identifiers                  |
| ANNA-related reference sources  | International instrument reference data |
| Securities exchanges            | Listing information                     |
| Central securities depositories | Applicable securities reference data    |
| Governments                     | Sovereign instrument terms              |
| Issuers                         | Prospectuses and contractual terms      |
| Regulatory filings              | Published instrument information        |
| Fund administrators             | Fund instrument definitions             |
| Contractual documents           | Private instrument terms                |
| Approved digital registries     | Tokenised instrument references         |

Every imported definition must retain source provenance, applicable publication dates, verification status, licensing information and integrity metadata.

A source may be authoritative for one field but not another.

For example, an exchange may be authoritative for listing status while an issuer's prospectus establishes contractual coupon terms.

The crate must not assume that commercial securities datasets can be redistributed without permission.

### 29\. Authenticated instrument updates

* Obtain an authoritative or authorised instrument definition.

* Verify source authenticity and licensing.

* Parse into the canonical schema.

* Resolve identifiers, currencies and party references.

* Validate contractual terms and relationships.

* Detect conflicting or duplicate definitions.

* Generate an immutable candidate revision.

* Verify integrity and compatibility.

* Atomically activate the validated reference-data snapshot.

* Preserve previous definitions and recovery evidence.

Network retrieval, storage, signing and distribution must use existing infrastructure.

Failed imports or invalid updates must not corrupt the active registry.

### 30\. Offline-first operation

| Operation                                    | Internet required              |
| -------------------------------------------- | ------------------------------ |
| Identify locally registered instruments      | No                             |
| Validate contractual terms                   | No                             |
| Register private instruments                 | No                             |
| Retrieve bundled instrument templates        | No                             |
| Resolve locally available identifiers        | No                             |
| Access imported historical definitions       | No                             |
| Import local reference-data packages         | No                             |
| Validate available signatures                | No                             |
| Retrieve new external instrument definitions | External connectivity required |
| Obtain live market prices                    | Market-data responsibility     |

Vimbai must support removable-storage imports, local file imports, self-hosted reference registries and authenticated peer distribution.

A user must be able to record a private loan or locally defined bond while entirely offline.

### 31\. Security and integrity

| Threat                                 | Required protection                   |
| -------------------------------------- | ------------------------------------- |
| Instrument identity substitution       | Canonical identity verification       |
| Forged securities identifiers          | Identifier and source verification    |
| Contractual term manipulation          | Immutable authenticated revisions     |
| Coupon-rate manipulation               | Exact-value validation and provenance |
| False issuer attribution               | Authoritative party references        |
| Malicious custom definitions           | Schema and semantic validation        |
| Unauthorised private instrument access | Existing security infrastructure      |
| Registry downgrade attacks             | Version and rollback policies         |
| Conflicting instrument definitions     | Deterministic reconciliation          |
| Malformed imports                      | Safe parsing and resource budgets     |
| Cross-organisation contamination       | Namespace isolation                   |
| Circular reference structures          | Relationship validation               |
| Historical definition replacement      | Immutable revision retention          |

The crate shall use approved cryptographic primitives rather than implementing its own cryptographic algorithms.

Untrusted instrument metadata must never execute arbitrary scripts or programs.

### 32\. Scalability and resource management

The crate must scale from a personal offline installation with a handful of instruments to institutional registries containing millions of definitions.

| Operation                  | Required characteristic                 |
| -------------------------- | --------------------------------------- |
| Canonical identity lookup  | Indexed                                 |
| External identifier lookup | Indexed                                 |
| Issuer search              | Indexed or storage-assisted             |
| Historical lookup          | Temporal indexing                       |
| Catalogue access           | Paginated or streaming                  |
| Dataset import             | Incremental and resource-aware          |
| Registry updates           | Atomic activation                       |
| Concurrent readers         | Snapshot consistency                    |
| Large reference datasets   | Storage-backed access where appropriate |
| Custom instruments         | No arbitrary fixed-count limit          |

The entire worldwide securities registry must not be loaded into memory on a low-resource mobile device.

The crate shall expose appropriate storage-neutral interfaces so deployments can use memory-resident, embedded or server-backed registries without duplicating the registry's semantics.

Resource budgets shall be configurable rather than fixed business limits.

### 33\. Integration with existing Vimbai components

### 33.1 Existing Equity domain

The following verified files must retain their operational responsibilities:

```text
rust/crates/domains/equity/src/
├── debentures.rs
├── issued_share_capital.rs
├── share_classes.rs
├── share_events.rs
├── share_premium.rs
├── share_redemption.rs
└── shares.rs
```

Shared debenture definitions, coupon terms, share-class characteristics and contractual rights should reference the new crate.

Issuance, outstanding quantities, redemption operations, journal preparation and organisation-specific state must remain in Equity.

### 33.2 Existing Finance domain

```text
rust/crates/domains/finance/src/
├── investment_monitoring.rs
├── trade_finance.rs
├── personal_finance.rs
├── discounting.rs
├── internal_rate_return.rs
└── net_present_value.rs
```

Investment holdings should reference canonical instrument identities.

Portfolio quantities, performance calculations, cost information and organisation-specific investment history remain outside the common instrument crate.

### 33.3 Existing Treasury domain

```text
rust/crates/domains/treasury/src/
├── debt_management.rs
├── foreign_exchange.rs
├── sovereign_treasury.rs
├── treasury_management.rs
├── treasury_policy.rs
├── treasury_reporting.rs
└── treasury_risk.rs
```

Treasury shall consume loan definitions, bond terms, debt maturity definitions and other financial instrument characteristics.

Treasury remains responsible for debt management, cash management, repayment operations and liquidity.

### 33.4 Existing IFRS calculations

The verified file:

```text
rust/crates/calculations/ifrs/src/instruments.rs
```

already defines financial asset inputs, IFRS classification results, expected credit loss calculations and measurement results.

The new crate must supply contractual facts without reproducing these calculation structures.

The following distinctions are mandatory:

| Financial instrument crate     | IFRS calculation infrastructure |
| ------------------------------ | ------------------------------- |
| Contractual coupon rate        | Effective interest calculation  |
| Principal terms                | Amortised cost calculation      |
| Contractual payment conditions | SPPI assessment                 |
| Instrument category            | Accounting classification       |
| Contractual maturity           | Measurement horizon             |
| Default terms                  | Expected credit loss assessment |
| Conversion feature             | Accounting component assessment |
| Contractual rights             | Recognition and derecognition   |

### 33.5 Existing Capital Valuation calculations

The existing `calculations/capital_valuation/` crate shall remain responsible for applicable valuation models, discounted cash flow, internal rate of return, time-value calculations and capital analysis.

The new crate supplies instrument definitions and contractual inputs.

It shall not introduce a second valuation engine.

### 34\. Integration with Ledger Core

The inspected Ledger Core contains:

```text
rust/crates/kernel/ledger-core/
├── Cargo.toml
├── Cargo.lock
├── LEDGER-DESIGN.md
└── src/
    ├── lib.rs
    ├── analytics.rs
    ├── double_entry.rs
    ├── hash_chain.rs
    └── reversal.rs
```

Its verified public interfaces include double-entry validation, monetary line validation, hash-chain functions and reversal validation.

The financial instrument crate must not duplicate any of these responsibilities.

### 34.1 End-to-end instrument transaction

* Financial instrument registry

    Resolve the instrument and its immutable contractual definition.

* Currency and Money

    Resolve denomination and validate exact monetary values.

* Business domain

    Validate ownership, transaction intent and operational state.

* Calculation infrastructure

    Calculate applicable cash flows, valuation or other financial amounts.

* Accounting

    Determine recognition, classification and journal treatment.

* Ledger Services and Ledger Core

    Validate and commit authorised financial postings.

* Reporting

    Update applicable financial statements and reports.

The application orchestration layer must coordinate these operations according to existing transaction and security contracts.

An instrument definition must not itself post a transaction.

### 34.2 Continuous accounting

Consistent with Vimbai's continuous accounting objective, financial instrument transactions must be capable of contributing to updated financial statements without waiting for monthly or annual closing periods.

Time-dependent accruals, market valuations and impairment measurements must be processed by the appropriate accounting and calculation infrastructure using available evidence and the applicable reporting date.

The instrument crate provides the immutable contractual definitions needed for reproducibility.

### 35\. Integration with other common infrastructure

| Component             | Integration                                    |
| --------------------- | ---------------------------------------------- |
| Currency              | Canonical denomination and settlement currency |
| Money                 | Exact contractual monetary values              |
| Units                 | Underlying resource quantities                 |
| Commodities           | Commodity reference identities                 |
| Jurisdiction          | Governing law and jurisdiction references      |
| Calendar              | Business-day and day-count conventions         |
| Classification        | Shared taxonomy infrastructure                 |
| Standards             | Standard identifiers and versions              |
| Market Data           | Benchmark and price reference identities       |
| Valuation             | Contractual inputs                             |
| Financial Mathematics | Calculation parameters                         |
| Contracts             | Shared contractual primitives                  |
| Statistics            | Statistical model inputs where applicable      |
| Economic Events       | Instrument references in economic events       |

Several of these common crates remain proposed rather than implemented.

Their creation must be coordinated to avoid circular dependencies or premature duplication.

### 36\. Financial intelligence integration

Vimbai Intelligence should consume structured instrument definitions to support deterministic financial intelligence.

Possible findings include missing coupon information, conflicting instrument identifiers, upcoming maturity dates, inconsistent currencies, invalid conversion ratios, missing issuer references, outdated contractual definitions, duplicate securities, incomplete collateral terms and unsupported instrument characteristics.

Intelligence may also combine instrument definitions with authorised domain evidence to identify missed payments, covenant breaches, liquidity pressures and exposure concentrations.

The instrument crate shall provide validation results and reference data, not implement a competing intelligence engine.

### 37\. Integration with Vimbai Books

| Book type                  | Example use                                 |
| -------------------------- | ------------------------------------------- |
| Personal                   | Shares, savings products, loans and bonds   |
| Household                  | Mortgages and collective investments        |
| Community                  | Community bonds and cooperative shares      |
| Sole Trader                | Credit facilities and promissory notes      |
| Company                    | Equity, debentures and treasury instruments |
| Government                 | Sovereign bonds and public debt             |
| Financial Institution      | Loans, securities and derivatives           |
| International Organisation | Supranational financing instruments         |
| Future books               | Extensible instrument support               |

Instrument recognition must not be limited by subscription tiers.

Advanced investment analytics, valuation services and specialist reporting may be subject to book-specific monetisation policies, but the common registry must remain independent of those policies.

### 38\. Error architecture

```text
InstrumentError
├── UnknownInstrument
├── AmbiguousInstrument
├── InvalidIdentifier
├── InvalidIdentifierChecksum
├── IdentifierCollision
├── NamespaceConflict
├── UnauthorisedNamespace
├── UnknownInstrumentType
├── UnsupportedInstrumentType
├── InvalidDefinition
├── IncompleteDefinition
├── InvalidClassification
├── InvalidCurrencyReference
├── InvalidPartyReference
├── InvalidContractualTerms
├── InvalidCouponTerms
├── InvalidPaymentFrequency
├── InvalidMaturity
├── InvalidConversionRatio
├── InvalidUnderlyingReference
├── InvalidCollateralReference
├── InvalidRelationship
├── CircularRelationship
├── InvalidLifecycleTransition
├── InvalidEffectivePeriod
├── DefinitionNotFound
├── SnapshotNotFound
├── SnapshotConflict
├── UnsupportedSchema
├── UnsupportedExtension
├── UntrustedSource
├── IntegrityFailure
├── SignatureVerificationFailure
├── RegistryUpdateRejected
├── ResourceBudgetExceeded
└── CompatibilityFailure
```

Errors must be typed, machine-readable and suitable for localisation.

Missing contractual information must not be silently replaced by invented values.

### 39\. Migration strategy

The new crate must be introduced incrementally.

| Phase | Required work                                                  |
| ----- | -------------------------------------------------------------- |
| M1    | Complete repository and consumer inspection                    |
| M2    | Identify existing instrument definitions and duplicated fields |
| M3    | Preserve current behavioural fixtures                          |
| M4    | Establish canonical identity and definition contracts          |
| M5    | Establish international identifier support                     |
| M6    | Introduce contractual primitives and instrument templates      |
| M7    | Implement immutable registry infrastructure                    |
| M8    | Introduce legacy compatibility mappings                        |
| M9    | Migrate debenture definitions                                  |
| M10   | Migrate share-class definitions                                |
| M11   | Migrate investment instrument references                       |
| M12   | Migrate loan and credit definitions                            |
| M13   | Integrate IFRS calculation inputs                              |
| M14   | Integrate applicable valuation and risk calculations           |
| M15   | Reconcile application, storage and wire consumers              |
| M16   | Verify Ledger Core compatibility                               |
| M17   | Remove duplicated authoritative definitions                    |
| M18   | Complete production-readiness verification                     |

Existing operational records must remain readable throughout migration.

Legacy financial records with incomplete instrument information must be preserved as explicitly incomplete or unresolved records until they can be reconciled.

Migration must not invent issuer identities, currencies, coupon frequencies or historical contractual terms.

### 40\. Testing and verification

### 40.1 Coverage requirements

| Verification                                              | Acceptance target      |
| --------------------------------------------------------- | ---------------------- |
| Required instrument families supported                    | 100% of approved scope |
| Required international identifier standards               | 100% of approved scope |
| Canonical identity collisions                             | 0                      |
| Silent contractual defaults                               | 0                      |
| Unresolved conflicts in activated authoritative snapshots | 0                      |
| Historical definition preservation                        | 100%                   |
| Duplicate ledger implementations                          | 0                      |
| Duplicate valuation engines                               | 0                      |
| Duplicate Money implementations                           | 0                      |
| Unsafe Rust in crate-owned code                           | 0                      |
| Arbitrary hardcoded instrument-count limits               | 0                      |

### 40.2 Required verification suites

| Suite             | Verification                                     |
| ----------------- | ------------------------------------------------ |
| Identity          | Namespaces, collisions and identifier resolution |
| Standards         | Syntax, checksums and standard conformance       |
| Debt              | Bond, debenture and note definitions             |
| Equity            | Share classes and contractual rights             |
| Credit            | Loan and facility terms                          |
| Derivatives       | Underlying references and contractual legs       |
| Funds             | Fund interests and distribution terms            |
| Structured        | Tranches and payment-priority definitions        |
| Islamic finance   | Contractual structure representation             |
| Historical        | Immutable revisions and temporal lookup          |
| Corporate actions | Event definition and relationship validation     |
| Security          | Malicious imports and namespace isolation        |
| Concurrency       | Consistent snapshots and atomic activation       |
| Recovery          | Failed update recovery                           |
| Offline           | Network-independent operation                    |
| Property          | Contractual and identity invariants              |
| Fuzz              | Malformed data and parser resilience             |
| Scale             | Large registry operation                         |
| Integration       | Compatibility with existing Vimbai consumers     |

### 40.3 Financial compatibility tests

Existing debenture, share, loan, investment and IFRS fixtures must be tested before and after migration.

Any intentional correction of legacy behaviour must be documented, reviewed and distinguished from accidental regressions.

For example, replacing an unknown coupon frequency's monthly default with an explicit validation error is an intentional correctness change requiring compatibility handling.

### 41\. Performance requirements

Performance targets shall be established against actual deployment profiles.

| Deployment                 | Expected capability                                |
| -------------------------- | -------------------------------------------------- |
| Offline mobile             | Small local registry with efficient lookup         |
| Personal computer          | Local investment and historical reference data     |
| Small business             | Organisation-specific financial instruments        |
| Enterprise                 | Large instrument registries and concurrent readers |
| Financial institution      | Extensive securities and derivative definitions    |
| Government                 | Sovereign debt and public financing instruments    |
| Distributed infrastructure | Federated, independently managed registries        |

Benchmark evidence must report hardware profile, dataset size, memory consumption, execution time, concurrency and storage configuration.

No unsupported universal throughput claim shall be used as evidence of production readiness.

### 42\. Documentation requirements

Every implemented source file shall have an associated design contract following the repository's applicable governance requirements.

The proposed documentation contract includes:

| Section             | Required information                  |
| ------------------- | ------------------------------------- |
| Purpose             | Reason the component exists           |
| Status              | Design and implementation readiness   |
| Scope               | Responsibilities owned                |
| Non-scope           | Responsibilities excluded             |
| Public contracts    | Types and interfaces                  |
| Dependencies        | Permitted dependency direction        |
| Invariants          | Mandatory correctness properties      |
| Data model          | Canonical representation              |
| Error semantics     | Expected failure behaviour            |
| Security            | Threats and trust boundaries          |
| Concurrency         | Snapshot and shared-state behaviour   |
| Resource management | Computational and memory requirements |
| Compatibility       | Existing and future consumers         |
| Verification        | Required test evidence                |
| Acceptance criteria | Conditions for completion             |
| Freeze criteria     | Conditions for interface stability    |

The complete applicable `AGENTS.md` requirements must be inspected before freezing the individual file specifications.

### 43\. D4 design readiness

The crate shall not be declared D4-ready merely because its directory structure has been specified.

| Requirement               | Completion evidence                     |
| ------------------------- | --------------------------------------- |
| Repository reconciliation | Complete relevant source audit          |
| Architectural boundaries  | Verified ownership of responsibilities  |
| Dependency architecture   | Acyclic dependency graph                |
| Canonical schemas         | Complete versioned data contracts       |
| Instrument templates      | Defined supported contractual semantics |
| Public interfaces         | Complete API specifications             |
| Historical architecture   | Reproducible definition revisions       |
| Security architecture     | Threat model and trust contracts        |
| Data governance           | Source and licensing policy             |
| Migration                 | Verified consumer migration contracts   |
| Verification              | Complete acceptance test specifications |
| Documentation             | Individual file design contracts        |

### 44\. Production-readiness checklist

### Financial instruments acceptance criteria

0/24

All approved financial instrument categories supported

International securities identifiers supported

Private and custom instruments supported

Canonical instrument identities implemented

Exact contractual numeric values supported

Currency integration verified

Historical definitions preserved

Contractual rights and obligations supported

Bond and debenture definitions reconciled

Equity definitions reconciled

Loan definitions reconciled

Investment references reconciled

IFRS calculation integration verified

Existing valuation engines preserved

No duplicated Ledger Core responsibilities

Authenticated registry updates implemented

Offline operation verified

Concurrent snapshot access verified

Organisation isolation verified

Legacy financial records preserved

All applicable source files documented

Safe Rust requirements satisfied

Workspace and integration tests passing

D4 and subsequent readiness gates independently verified

Verification checklist for future implementation. No item is represented as already completed.

### 45\. Final architectural decision

The `vimbai_financial_instruments` crate shall become Vimbai's universal financial instrument reference infrastructure.

Its authoritative responsibilities shall be:

Identification, definition, classification, contractual characteristics, financial rights, obligations, lifecycle metadata, historical preservation, provenance, validation and versioned registry management of financial instruments worldwide.

It shall support everything from a private loan between two individuals to sophisticated financial instruments issued by multinational corporations, governments and international financial institutions.

It must achieve this without becoming a second accounting engine, ledger, investment manager, valuation engine, payment processor, stock exchange or brokerage platform.

Adding a new instance of a supported financial instrument shall be a reference-data operation rather than a system-wide software engineering project.

### 46\. Repository verification and remaining work

| Verification item                                        | Status               |
| -------------------------------------------------------- | -------------------- |
| Actual repository accessed                               |                      |
| Commit pinned                                            |                      |
| Common directory inspected                               |                      |
| Existing currency design document identified             | Verified             |
| Workspace manifest inspected                             | Verified             |
| Finance directory inspected                              | Verified             |
| Equity directory inspected                               | Verified             |
| Treasury directory inspected                             | Verified             |
| IFRS calculation directory inspected                     | Verified             |
| Capital Valuation directory inspected                    | Verified             |
| Ledger Core directory inspected                          | Verified             |
| Principal financial instrument source sections inspected | Partial source audit |
| Ledger Core public interface inspected                   | Verified             |
| Complete financial instrument consumer audit             | Outstanding          |
| Complete applicable AGENTS.md inspection                 | Outstanding          |
| Currency design dependency reconciliation                | Outstanding          |
| Individual file design contracts                         | Outstanding          |
| D4 certification                                         | Not yet achieved     |
| Repository modifications                                 | None                 |

The existing repository evidence confirms that Vimbai already has substantial financial instrument functionality distributed across its Equity, Finance, Treasury and calculation crates.

The proposed design consolidates their shared definitions while preserving their operational responsibilities. The directory hierarchy, canonical types and new interfaces are architectural proposals, not claims that those files already exist.

The next implementation prerequisite is complete source-level reconciliation of the affected crates, so that the new common foundation strengthens existing Vimbai functionality without duplicating it.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md#L1111). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: Instrument identifier syntax and owner registry assignment are separate evidence; a display alias does not establish an issue relationship. See [D142-E](FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md#d142-e) (proposed NotRun).

File-specific proposed acceptance (NotRun): D142-E: use two opaque synthetic identifiers of the same valid shape, only one with a qualified registry record; syntax status matches but assignment qualification differs.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns canonical instrument vocabulary and identifiers.

## Does not own

This file does not own securities execution, external settlement, statutory verification or authoritative journal posting.

## Invariants

Revision 53 source observation at 2187ba166dcc (blob e72ed406ace20b4fbe4012841a8c694b2fe944f4): Common maintains an instrument design independently from Equity mutation.

Proposed protected behavior: Keep effective class ID, exact units, holder/control distinction and signed direction separate.

Revision 41 source observation at 2187ba166dcc (blob e72ed406ace20b4fbe4012841a8c694b2fe944f4): Instrument design is separate from Finance trade-instrument persistence.
Proposed protected behavior: Version instrument identifier mapping, quantity/contract multiplier, cash settlement unit and observation semantics; never join instruments by display symbols alone.

## Integration

```text
authorized observations and versioned assumptions
   ↓
canonical instrument vocabulary and identifiers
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

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

## Testing

Proposed acceptance IDs GCX01, GCX02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs IV01, IV02, IV13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---



### Rev142: Financial Instruments file-level contracts

[Acceptance and implementation gates](FINANCIAL-INSTRUMENTS-ACCEPTANCE-142.md): all 507 mapped Rust targets have colocated companion designs. Existing Common, Equity and Treasury behavior is preserved; runtime acceptance is NotRun.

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
| FC-280 | `classification/evidence.rs` | `classification/classification_mapping.rs`, `validation/classification.rs` |
| FC-283 | `history/revisions.rs` | `contractual_terms/term_version.rs`, `contractual_terms/amendment.rs`, `historical/historical_terms.rs` |
| FC-285 | `identity/registry.rs` | `identity/identity_resolution.rs`, `identity/instrument_id.rs`, `registry/lookup.rs` |
| FC-287 | `terms/cash_flows.rs` | `cash_flow_terms/cash_flow_definition.rs`, `cash_flow_terms/contingent_payment.rs` |
| FC-288 | `terms/collective.rs` | `instruments/funds/fund_interest.rs`, `instruments/funds/unit_trust.rs` |
| FC-289 | `terms/contingent.rs` | `contractual_terms/conditions/trigger.rs`, `contractual_terms/conditions/conditional_terms.rs`, `obligations/contingent_obligation.rs` |
| FC-290 | `terms/debt.rs` | `instruments/debt/`, `cash_flow_terms/coupon_terms.rs`, `cash_flow_terms/principal_terms.rs` |
| FC-291 | `terms/derivatives.rs` | `instruments/derivatives/`, `underlying/underlying_reference.rs` |
| FC-292 | `terms/equity.rs` | `instruments/equity/equity_instrument.rs`, `rights/financial_right.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Fund value, prices and holdings | Not here. Market Data, Valuation and Investment own them |
| Market Data identities | Market Data depends on this crate, so a benchmark is held here as an opaque id. A direct dependency would be a cycle |
| Classification for accounting | This crate supplies evidence. Accounting decides |
| Missing maturity | Different from "perpetual", which must be stated |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `contractual_terms/amendment.rs` | `lifecycle/amendment.rs` |
| `cash_flow_terms/fixed_rate.rs` | `instruments/debt/bonds/fixed_rate.rs` |
| `cash_flow_terms/floating_rate.rs` | `instruments/debt/bonds/floating_rate.rs` |

### Still open

- ISIN, CFI and FIGI data are licensed. No source is chosen.

No test named in this design has been run.
