**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Treasury Infrastructure

### TREASURY-DESIGN.md

Comprehensive architectural and engineering specification for `rust/crates/domains/treasury/`

The `vimbai_treasury` domain shall become Vimbai's authoritative infrastructure for treasury management, cash management, liquidity management, funding, financing, foreign exchange exposure, cash forecasting, financial resource allocation, treasury operations, treasury policies and sovereign treasury management.

It shall support everyone from individuals managing cash on an offline mobile device to households, communities, sole traders, companies, multinational corporations, financial institutions, pension funds, foundations, governments and international organisations.

Treasury shall operate independently of any particular currency, jurisdiction, banking institution, payment provider, accounting framework or deployment environment.

The crate shall remain:

* Implemented using Safe Rust.

* Offline-first, sovereign, federated and self-hostable.

* Secure, resilient, concurrent and independently verifiable.

* Deterministic under declared execution conditions.

* Extensible without hardcoded business limits.

* Capable of continuous processing and historical reconstruction.

* Resource-aware, from mobile devices to distributed institutional infrastructure.

* Compatible with international and national financial frameworks.

Treasury determines how financial resources are made available, managed, protected, funded and deployed to meet financial obligations. It must not become another Accounting, Investment, Assets, Liabilities, Actuarial, Banking, Payments or Ledger Core implementation.

### 1\. Repository verification

I accessed the actual Vimbai repository through the Mukandara Repository Manager and enumerated the existing Treasury crate.

| Property                   | Verified information                     |
| -------------------------- | ---------------------------------------- |
| Repository                 | Benwellonedge28/Vimbai                   |
| Inspected commit           | 2dcb66069ad1ee8e09803612b4d431f584951465 |
| Existing directory         | rust/crates/domains/treasury/            |
| Architecture layer         | Domain                                   |
| Target design readiness    | D4                                       |
| Proposed design document   | TREASURY-DESIGN.md                       |
| Directory enumeration      | Complete                                 |
| Existing Rust source files | 14                                       |

Existing crate

`domains/treasury/`

Unlike the previously proposed Investment and Liabilities crates, Treasury already has a substantial Rust implementation.

The objective is therefore to strengthen, restructure and expand the existing implementation, preserving its functionality while eliminating architectural duplication and correcting inherited limitations.

[View the inspected Treasury repository snapshot](https://github.com/Benwellonedge28/Vimbai/tree/2dcb66069ad1ee8e09803612b4d431f584951465/rust/crates/domains/treasury)

### 1.1 Verified existing directory structure

```text
rust/crates/domains/treasury/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── helpers.rs
    ├── cash_management.rs
    ├── cash_optimization.rs
    ├── debt_management.rs
    ├── foreign_exchange.rs
    ├── petty_cash.rs
    ├── sovereign_treasury.rs
    ├── treasury_analytics.rs
    ├── treasury_compliance.rs
    ├── treasury_management.rs
    ├── treasury_policy.rs
    ├── treasury_reporting.rs
    └── treasury_risk.rs
```

### 1.2 Existing source inventory

| Existing file          | Size         |
| ---------------------- | ------------ |
| cash_management.rs     | 15,312 bytes |
| cash_optimization.rs   | 17,409 bytes |
| debt_management.rs     | 17,760 bytes |
| foreign_exchange.rs    | 8,647 bytes  |
| helpers.rs             | 1,140 bytes  |
| lib.rs                 | 1,349 bytes  |
| petty_cash.rs          | 32,892 bytes |
| sovereign_treasury.rs  | 13,072 bytes |
| treasury_analytics.rs  | 9,922 bytes  |
| treasury_compliance.rs | 10,767 bytes |
| treasury_management.rs | 20,381 bytes |
| treasury_policy.rs     | 14,089 bytes |
| treasury_reporting.rs  | 12,715 bytes |
| treasury_risk.rs       | 18,030 bytes |

The existing Treasury implementation covers numerous important capabilities. The target architecture must expand these files into maintainable, independently testable modules rather than introduce an unrelated Treasury V2.

### 1.3 Verified package configuration

The existing package is named `vimbai_service_treasury`. This name should be preserved unless a repository-wide package naming migration is approved.

The existing `Cargo.toml` contains:

```toml
[package]
name = "vimbai_service_treasury"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Treasury services: treasury analytics and cash optimisation. Snapshots and the recommendations drawn from them, both Book-scoped."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
vimbai_treasury_fx = { path = "../../calculations/treasury_fx" }
serde_json = { workspace = true }
```

The existing `lib.rs` establishes an important architectural principle: one crate per business domain, rather than one crate per service.

This principle shall be preserved.

### 1.4 Existing implementation findings

I inspected the introductory source portions of every existing Treasury Rust file, the complete package manifest, and the introductory portions of `ACTUARIAL-DESIGN.md` and `AGENTS.md`.

The source documents several inherited behaviours that require strengthening.

| Existing module     | Verified behaviour                                                      | Required improvement                                                                   |
| ------------------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| Cash management     | Exact balances and transfers; three fixed account categories            | Extensible categories, authoritative balance references and settlement-aware transfers |
| Cash optimisation   | Rule-based cash allocation; previous suggestions replaced               | Versioned recommendations and configurable optimisation constraints                    |
| Debt management     | Decimal monthly annuity calculations                                    | Arbitrary contractual schedules and Liabilities integration                            |
| Foreign exchange    | Fixed USD-based exchange-rate table                                     | Authoritative Currency and Market Data integration                                     |
| Petty cash          | Balance derived from fund transactions                                  | Preserve derivation while reconciling with Ledger Core                                 |
| Sovereign treasury  | Country-level accounts, debt and fiscal position                        | Historical, multi-currency and multi-entity fiscal infrastructure                      |
| Treasury analytics  | Delegates mathematics to vimbai_treasury_fx                             | Preserve mathematical reuse and historical analytical snapshots                        |
| Treasury compliance | Six default checks; empty compliance results treated as fully compliant | Extensible requirements and explicit unevaluated status                                |
| Treasury management | Cash movements, cash positions, straight-line forecasts                 | Authoritative cash positions and comprehensive forecasting                             |
| Treasury policy     | Six fixed policy categories                                             | Versioned and extensible policy definitions                                            |
| Treasury reporting  | Three report categories using caller-supplied entries                   | Authoritative, reproducible, continuously available reporting                          |
| Treasury risk       | Fixed exposure categories, shock categories and confidence levels       | Configurable risk models and shared risk calculations                                  |
| Helpers             | Shared storage readers and writers reused                               | Typed interfaces and validated numerical inputs                                        |

These are findings from the inspected source portions. A complete implementation-level audit is still required to establish all existing behaviour, transaction guarantees and consumer dependencies.

### 2\. Fundamental Treasury architecture

Conceptual domain collaboration through application orchestration. These are not direct Rust crate dependencies.

Treasury must answer the following fundamental questions:

* How much money is available?

* Where is that money held?

* How much money is restricted, reserved or committed?

* What financial obligations must be funded?

* When will additional financial resources be required?

* What funding facilities are available?

* What currency exposures exist?

* How can surplus cash be utilised?

* Can the organisation continue meeting its obligations?

* What treasury risks and policy breaches exist?

* What is the historical, current and projected treasury position?

### 3\. Domain ownership boundaries

| Component             | Authoritative responsibility                                           |
| --------------------- | ---------------------------------------------------------------------- |
| Treasury              | Cash availability, liquidity, funding strategy and treasury operations |
| Ledger Core           | Authoritative financial transactions and ledger balances               |
| Accounting            | Financial recognition, classification and statements                   |
| Assets                | Asset lifecycle and asset measurements                                 |
| Liabilities           | Obligations, debt lifecycle and liability measurement                  |
| Investment            | Investment portfolios and investment management                        |
| Equity                | Equity capital and reserves                                            |
| Ownership             | Legal and beneficial ownership                                         |
| Actuarial             | Actuarial mathematical models                                          |
| Financial Mathematics | Reusable financial calculations                                        |
| Statistics            | Statistical and probabilistic methods                                  |
| Market Data           | Exchange rates, interest rates and market observations                 |
| Currency              | Currency definitions and conversion conventions                        |
| Valuation             | Economic valuation methods                                             |
| Financial Instruments | Financial instrument definitions                                       |
| Contracts             | Contractual terms, rights and obligations                              |
| Risk                  | General risk methodologies                                             |
| Budgeting             | Budgets and expenditure authorisations                                 |
| Receivables           | Amounts due from counterparties                                        |
| Payables              | Amounts payable to counterparties                                      |
| Tax                   | Tax obligations and calculations                                       |
| Payments              | Payment initiation and settlement coordination, where available        |
| Security              | Authorisation and security enforcement                                 |
| Economic Events       | Canonical economic event definitions                                   |
| Intelligence          | Cross-domain reasoning and insights                                    |
| Database              | Persistence and database transaction guarantees                        |
| Synchronisation       | Replication and distributed coordination                               |

Treasury shall not independently maintain another general ledger, payment network, bank, investment engine, debt measurement engine, currency registry or actuarial engine.

### 4\. Universal Treasury coverage

| Treasury category      | Supported responsibilities                       |
| ---------------------- | ------------------------------------------------ |
| Personal treasury      | Available cash and financial commitments         |
| Household treasury     | Shared liquidity and emergency reserves          |
| Community treasury     | Community funds and member contributions         |
| Corporate treasury     | Cash, financing, liquidity and currency exposure |
| Multinational treasury | Multi-entity and multi-currency liquidity        |
| Institutional treasury | Large-scale funding and treasury operations      |
| Government treasury    | Public funds and sovereign liquidity             |
| Pension treasury       | Funding pension benefit payments                 |
| Insurance treasury     | Funding claims and operating obligations         |
| Foundation treasury    | Restricted funds and sustainable liquidity       |
| Banking treasury       | Funding and liquidity management inputs          |
| International treasury | Cross-jurisdiction financial coordination        |
| Project treasury       | Project-specific funding and cash requirements   |
| Emergency treasury     | Contingency funding and crisis liquidity         |

All categories shall compose the same Treasury foundations.

Adding a new Book type or organisation category must not require rewriting the entire Treasury crate.

### 5\. Comprehensive expanded directory structure

The following is the proposed target architecture, expanding the existing Treasury implementation.

```text
rust/crates/domains/treasury/
├── Cargo.toml
├── README.md
├── TREASURY-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── identifiers.rs
│   │   ├── treasury_scope.rs
│   │   ├── treasury_context.rs
│   │   ├── treasury_state.rs
│   │   ├── treasury_reference.rs
│   │   ├── treasury_operation.rs
│   │   ├── monetary_context.rs
│   │   ├── invariants.rs
│   │   └── errors.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── treasury_taxonomy.rs
│   │   ├── account_category.rs
│   │   ├── cash_category.rs
│   │   ├── funding_category.rs
│   │   ├── liquidity_category.rs
│   │   ├── restriction_category.rs
│   │   ├── exposure_category.rs
│   │   └── custom_classification.rs
│   │
│   ├── cash_management/
│   │   ├── mod.rs
│   │   │
│   │   ├── accounts/
│   │   │   ├── mod.rs
│   │   │   ├── cash_account.rs
│   │   │   ├── account_register.rs
│   │   │   ├── account_reference.rs
│   │   │   ├── operating_account.rs
│   │   │   ├── reserve_account.rs
│   │   │   ├── investment_account_reference.rs
│   │   │   ├── restricted_account.rs
│   │   │   ├── collection_account.rs
│   │   │   ├── disbursement_account.rs
│   │   │   ├── account_status.rs
│   │   │   └── account_closure.rs
│   │   │
│   │   ├── balances/
│   │   │   ├── mod.rs
│   │   │   ├── balance_reference.rs
│   │   │   ├── book_balance.rs
│   │   │   ├── bank_balance.rs
│   │   │   ├── available_balance.rs
│   │   │   ├── cleared_balance.rs
│   │   │   ├── restricted_balance.rs
│   │   │   ├── reserved_balance.rs
│   │   │   ├── unsettled_balance.rs
│   │   │   ├── balance_snapshot.rs
│   │   │   └── balance_reconciliation.rs
│   │   │
│   │   ├── movements/
│   │   │   ├── mod.rs
│   │   │   ├── cash_movement.rs
│   │   │   ├── cash_inflow.rs
│   │   │   ├── cash_outflow.rs
│   │   │   ├── cash_deposit.rs
│   │   │   ├── cash_withdrawal.rs
│   │   │   ├── movement_classification.rs
│   │   │   └── movement_confirmation.rs
│   │   │
│   │   └── transfers/
│   │       ├── mod.rs
│   │       ├── transfer_request.rs
│   │       ├── internal_transfer.rs
│   │       ├── intercompany_transfer.rs
│   │       ├── cross_currency_transfer.rs
│   │       ├── transfer_reservation.rs
│   │       ├── transfer_approval.rs
│   │       ├── transfer_confirmation.rs
│   │       ├── transfer_failure.rs
│   │       ├── transfer_cancellation.rs
│   │       └── transfer_reconciliation.rs
│   │
│   ├── petty_cash/
│   │   ├── mod.rs
│   │   │
│   │   ├── funds/
│   │   │   ├── mod.rs
│   │   │   ├── petty_cash_fund.rs
│   │   │   ├── fund_register.rs
│   │   │   ├── fund_creation.rs
│   │   │   ├── imprest_fund.rs
│   │   │   ├── revolving_fund.rs
│   │   │   ├── fund_limit.rs
│   │   │   ├── fund_custodian.rs
│   │   │   └── fund_closure.rs
│   │   │
│   │   ├── transactions/
│   │   │   ├── mod.rs
│   │   │   ├── petty_cash_receipt.rs
│   │   │   ├── petty_cash_payment.rs
│   │   │   ├── replenishment.rs
│   │   │   ├── cash_return.rs
│   │   │   ├── transaction_correction.rs
│   │   │   └── transaction_history.rs
│   │   │
│   │   ├── vouchers/
│   │   │   ├── mod.rs
│   │   │   ├── voucher.rs
│   │   │   ├── voucher_request.rs
│   │   │   ├── voucher_approval.rs
│   │   │   ├── voucher_evidence.rs
│   │   │   ├── voucher_payment_reference.rs
│   │   │   └── voucher_cancellation.rs
│   │   │
│   │   └── controls/
│   │       ├── mod.rs
│   │       ├── physical_cash_count.rs
│   │       ├── fund_reconciliation.rs
│   │       ├── cash_shortage.rs
│   │       ├── cash_overage.rs
│   │       ├── replenishment_policy.rs
│   │       └── custodian_handover.rs
│   │
│   ├── cash_position/
│   │   ├── mod.rs
│   │   ├── treasury_position.rs
│   │   ├── opening_position.rs
│   │   ├── current_position.rs
│   │   ├── closing_position.rs
│   │   ├── available_cash.rs
│   │   ├── committed_cash.rs
│   │   ├── restricted_cash.rs
│   │   ├── cash_in_transit.rs
│   │   ├── currency_position.rs
│   │   ├── consolidated_position.rs
│   │   └── position_reconciliation.rs
│   │
│   ├── liquidity/
│   │   ├── mod.rs
│   │   │
│   │   ├── assessment/
│   │   │   ├── mod.rs
│   │   │   ├── liquidity_profile.rs
│   │   │   ├── immediate_liquidity.rs
│   │   │   ├── available_liquidity.rs
│   │   │   ├── contingent_liquidity.rs
│   │   │   ├── liquidity_gap.rs
│   │   │   ├── maturity_mismatch.rs
│   │   │   └── liquidity_adequacy.rs
│   │   │
│   │   ├── buffers/
│   │   │   ├── mod.rs
│   │   │   ├── liquidity_buffer.rs
│   │   │   ├── minimum_cash.rs
│   │   │   ├── operating_reserve.rs
│   │   │   ├── emergency_reserve.rs
│   │   │   ├── contingency_reserve.rs
│   │   │   └── buffer_utilization.rs
│   │   │
│   │   ├── metrics/
│   │   │   ├── mod.rs
│   │   │   ├── cash_ratio_result.rs
│   │   │   ├── quick_ratio_result.rs
│   │   │   ├── current_ratio_result.rs
│   │   │   ├── liquidity_coverage_result.rs
│   │   │   ├── net_stable_funding_result.rs
│   │   │   ├── survival_horizon.rs
│   │   │   └── cash_runway.rs
│   │   │
│   │   └── planning/
│   │       ├── mod.rs
│   │       ├── liquidity_plan.rs
│   │       ├── liquidity_requirements.rs
│   │       ├── funding_gap.rs
│   │       ├── liquidity_priority.rs
│   │       └── contingency_funding_plan.rs
│   │
│   ├── forecasting/
│   │   ├── mod.rs
│   │   ├── forecast_request.rs
│   │   ├── forecast_horizon.rs
│   │   ├── forecast_assumptions.rs
│   │   ├── forecast_version.rs
│   │   │
│   │   ├── inflows/
│   │   │   ├── mod.rs
│   │   │   ├── receivables_inputs.rs
│   │   │   ├── revenue_inputs.rs
│   │   │   ├── investment_income_inputs.rs
│   │   │   ├── financing_inputs.rs
│   │   │   ├── grants_inputs.rs
│   │   │   └── other_inflows.rs
│   │   │
│   │   ├── outflows/
│   │   │   ├── mod.rs
│   │   │   ├── payables_inputs.rs
│   │   │   ├── payroll_inputs.rs
│   │   │   ├── tax_inputs.rs
│   │   │   ├── debt_service_inputs.rs
│   │   │   ├── capital_expenditure_inputs.rs
│   │   │   ├── pension_payment_inputs.rs
│   │   │   ├── insurance_claim_inputs.rs
│   │   │   └── other_outflows.rs
│   │   │
│   │   ├── methods/
│   │   │   ├── mod.rs
│   │   │   ├── direct_forecast.rs
│   │   │   ├── indirect_forecast.rs
│   │   │   ├── rolling_forecast.rs
│   │   │   ├── historical_average_inputs.rs
│   │   │   ├── seasonal_model_inputs.rs
│   │   │   ├── probabilistic_model_inputs.rs
│   │   │   └── scenario_forecast.rs
│   │   │
│   │   └── results/
│   │       ├── mod.rs
│   │       ├── forecast_result.rs
│   │       ├── projected_cash_position.rs
│   │       ├── forecast_uncertainty.rs
│   │       ├── forecast_variance.rs
│   │       ├── forecast_accuracy.rs
│   │       └── forecast_reconciliation.rs
│   │
│   ├── cash_optimization/
│   │   ├── mod.rs
│   │   ├── optimization_request.rs
│   │   ├── optimization_objective.rs
│   │   ├── optimization_constraints.rs
│   │   ├── surplus_cash.rs
│   │   ├── idle_cash.rs
│   │   ├── cash_shortfall.rs
│   │   ├── account_yield_reference.rs
│   │   ├── cash_allocation.rs
│   │   ├── reserve_top_up.rs
│   │   ├── cash_sweep_proposal.rs
│   │   ├── optimization_result.rs
│   │   ├── recommendation.rs
│   │   ├── recommendation_history.rs
│   │   └── recommendation_validation.rs
│   │
│   ├── cash_pooling/
│   │   ├── mod.rs
│   │   ├── cash_pool.rs
│   │   ├── pool_participant.rs
│   │   ├── pool_hierarchy.rs
│   │   ├── physical_pooling.rs
│   │   ├── notional_pooling.rs
│   │   ├── zero_balance_sweep.rs
│   │   ├── target_balance_sweep.rs
│   │   ├── pool_contribution.rs
│   │   ├── pool_withdrawal.rs
│   │   ├── intercompany_balance_reference.rs
│   │   ├── interest_allocation_inputs.rs
│   │   └── pool_reconciliation.rs
│   │
│   ├── working_capital/
│   │   ├── mod.rs
│   │   ├── working_capital_position.rs
│   │   ├── receivables_reference.rs
│   │   ├── payables_reference.rs
│   │   ├── inventory_reference.rs
│   │   ├── operating_cycle_result.rs
│   │   ├── cash_conversion_cycle_result.rs
│   │   ├── collection_forecast.rs
│   │   ├── payment_forecast.rs
│   │   ├── working_capital_requirement.rs
│   │   └── optimization_proposal.rs
│   │
│   ├── funding/
│   │   ├── mod.rs
│   │   ├── funding_requirement.rs
│   │   ├── funding_strategy.rs
│   │   ├── funding_source.rs
│   │   ├── internal_funding.rs
│   │   ├── external_funding.rs
│   │   ├── short_term_funding.rs
│   │   ├── long_term_funding.rs
│   │   ├── emergency_funding.rs
│   │   ├── funding_diversification.rs
│   │   ├── funding_cost_inputs.rs
│   │   ├── funding_comparison.rs
│   │   ├── funding_proposal.rs
│   │   ├── funding_approval_reference.rs
│   │   └── funding_monitoring.rs
│   │
│   ├── debt_management/
│   │   ├── mod.rs
│   │   │
│   │   ├── portfolio/
│   │   │   ├── mod.rs
│   │   │   ├── debt_portfolio.rs
│   │   │   ├── liability_reference.rs
│   │   │   ├── lender_reference.rs
│   │   │   ├── instrument_reference.rs
│   │   │   ├── outstanding_debt_inputs.rs
│   │   │   └── debt_portfolio_summary.rs
│   │   │
│   │   ├── servicing/
│   │   │   ├── mod.rs
│   │   │   ├── debt_service_schedule_reference.rs
│   │   │   ├── principal_payment_requirement.rs
│   │   │   ├── interest_payment_requirement.rs
│   │   │   ├── upcoming_maturity.rs
│   │   │   ├── debt_service_coverage.rs
│   │   │   └── servicing_reconciliation.rs
│   │   │
│   │   ├── refinancing/
│   │   │   ├── mod.rs
│   │   │   ├── refinancing_requirement.rs
│   │   │   ├── refinancing_opportunity.rs
│   │   │   ├── refinancing_comparison.rs
│   │   │   ├── early_repayment_proposal.rs
│   │   │   ├── maturity_extension_proposal.rs
│   │   │   └── restructuring_reference.rs
│   │   │
│   │   └── analysis/
│   │       ├── mod.rs
│   │       ├── debt_maturity_profile.rs
│   │       ├── weighted_funding_cost.rs
│   │       ├── fixed_floating_mix.rs
│   │       ├── currency_debt_mix.rs
│   │       ├── debt_concentration.rs
│   │       └── covenant_monitoring.rs
│   │
│   ├── credit_facilities/
│   │   ├── mod.rs
│   │   ├── facility_reference.rs
│   │   ├── overdraft_facility.rs
│   │   ├── revolving_facility.rs
│   │   ├── committed_facility.rs
│   │   ├── uncommitted_facility.rs
│   │   ├── facility_availability.rs
│   │   ├── facility_utilization.rs
│   │   ├── borrowing_base_reference.rs
│   │   ├── drawdown_proposal.rs
│   │   ├── facility_expiry.rs
│   │   └── facility_monitoring.rs
│   │
│   ├── foreign_exchange/
│   │   ├── mod.rs
│   │   │
│   │   ├── rates/
│   │   │   ├── mod.rs
│   │   │   ├── spot_rate_reference.rs
│   │   │   ├── forward_rate_reference.rs
│   │   │   ├── cross_rate_reference.rs
│   │   │   ├── rate_selection_policy.rs
│   │   │   └── stale_rate_handling.rs
│   │   │
│   │   ├── conversion/
│   │   │   ├── mod.rs
│   │   │   ├── conversion_request.rs
│   │   │   ├── conversion_quote.rs
│   │   │   ├── conversion_proposal.rs
│   │   │   ├── conversion_confirmation.rs
│   │   │   └── conversion_reconciliation.rs
│   │   │
│   │   └── exposure/
│   │       ├── mod.rs
│   │       ├── currency_exposure.rs
│   │       ├── transaction_exposure.rs
│   │       ├── translation_exposure_inputs.rs
│   │       ├── economic_exposure.rs
│   │       ├── gross_exposure.rs
│   │       ├── net_exposure.rs
│   │       ├── forecast_exposure.rs
│   │       └── exposure_reconciliation.rs
│   │
│   ├── hedging/
│   │   ├── mod.rs
│   │   ├── hedge_strategy.rs
│   │   ├── hedge_objective.rs
│   │   ├── hedge_relationship_reference.rs
│   │   ├── hedge_instrument_reference.rs
│   │   ├── natural_hedge.rs
│   │   ├── currency_hedge.rs
│   │   ├── interest_rate_hedge.rs
│   │   ├── commodity_hedge.rs
│   │   ├── hedge_ratio_inputs.rs
│   │   ├── hedge_effectiveness_result.rs
│   │   ├── residual_exposure.rs
│   │   ├── hedge_cost_inputs.rs
│   │   ├── hedge_proposal.rs
│   │   ├── hedge_monitoring.rs
│   │   └── hedge_termination_reference.rs
│   │
│   ├── surplus_management/
│   │   ├── mod.rs
│   │   ├── investable_cash.rs
│   │   ├── temporary_surplus.rs
│   │   ├── structural_surplus.rs
│   │   ├── investment_mandate_reference.rs
│   │   ├── investment_proposal.rs
│   │   ├── liquidity_constraints.rs
│   │   ├── capital_preservation_requirements.rs
│   │   ├── maturity_matching.rs
│   │   └── surplus_monitoring.rs
│   │
│   ├── banking_relationships/
│   │   ├── mod.rs
│   │   ├── financial_institution_reference.rs
│   │   ├── bank_account_reference.rs
│   │   ├── banking_relationship.rs
│   │   ├── account_service_reference.rs
│   │   ├── banking_fee_inputs.rs
│   │   ├── banking_service_comparison.rs
│   │   ├── bank_concentration.rs
│   │   └── relationship_monitoring.rs
│   │
│   ├── counterparty/
│   │   ├── mod.rs
│   │   ├── counterparty_reference.rs
│   │   ├── counterparty_exposure.rs
│   │   ├── counterparty_limit.rs
│   │   ├── credit_assessment_reference.rs
│   │   ├── counterparty_concentration.rs
│   │   ├── settlement_exposure.rs
│   │   └── counterparty_monitoring.rs
│   │
│   ├── collateral/
│   │   ├── mod.rs
│   │   ├── collateral_reference.rs
│   │   ├── collateral_availability.rs
│   │   ├── pledged_resource_reference.rs
│   │   ├── collateral_eligibility.rs
│   │   ├── collateral_valuation_reference.rs
│   │   ├── margin_requirement_reference.rs
│   │   ├── margin_funding_requirement.rs
│   │   └── collateral_monitoring.rs
│   │
│   ├── trade_finance/
│   │   ├── mod.rs
│   │   ├── trade_finance_reference.rs
│   │   ├── letter_of_credit_reference.rs
│   │   ├── bank_guarantee_reference.rs
│   │   ├── invoice_financing_reference.rs
│   │   ├── supply_chain_financing.rs
│   │   ├── trade_funding_requirement.rs
│   │   └── trade_finance_monitoring.rs
│   │
│   ├── treasury_management/
│   │   ├── mod.rs
│   │   ├── treasury_workspace.rs
│   │   ├── treasury_operating_model.rs
│   │   ├── treasury_objectives.rs
│   │   ├── treasury_plan.rs
│   │   ├── daily_treasury_position.rs
│   │   ├── cash_burn.rs
│   │   ├── cash_runway.rs
│   │   ├── treasury_decision.rs
│   │   ├── decision_approval_reference.rs
│   │   └── treasury_operation_history.rs
│   │
│   ├── treasury_policy/
│   │   ├── mod.rs
│   │   │
│   │   ├── definitions/
│   │   │   ├── mod.rs
│   │   │   ├── treasury_policy.rs
│   │   │   ├── policy_category.rs
│   │   │   ├── policy_scope.rs
│   │   │   ├── policy_version.rs
│   │   │   ├── policy_effective_time.rs
│   │   │   └── policy_resolution.rs
│   │   │
│   │   ├── limits/
│   │   │   ├── mod.rs
│   │   │   ├── treasury_limit.rs
│   │   │   ├── cash_limit.rs
│   │   │   ├── funding_limit.rs
│   │   │   ├── borrowing_limit.rs
│   │   │   ├── counterparty_limit.rs
│   │   │   ├── currency_limit.rs
│   │   │   ├── concentration_limit.rs
│   │   │   ├── hedge_limit.rs
│   │   │   └── custom_limit.rs
│   │   │
│   │   └── enforcement/
│   │       ├── mod.rs
│   │       ├── policy_evaluation.rs
│   │       ├── limit_utilization.rs
│   │       ├── policy_breach.rs
│   │       ├── exception_reference.rs
│   │       ├── remediation_requirement.rs
│   │       └── evaluation_history.rs
│   │
│   ├── treasury_risk/
│   │   ├── mod.rs
│   │   │
│   │   ├── exposures/
│   │   │   ├── mod.rs
│   │   │   ├── treasury_exposure.rs
│   │   │   ├── liquidity_exposure.rs
│   │   │   ├── currency_exposure_reference.rs
│   │   │   ├── interest_rate_exposure.rs
│   │   │   ├── refinancing_exposure.rs
│   │   │   ├── counterparty_exposure_reference.rs
│   │   │   ├── settlement_exposure_reference.rs
│   │   │   └── concentration_exposure.rs
│   │   │
│   │   ├── measurement/
│   │   │   ├── mod.rs
│   │   │   ├── risk_model_reference.rs
│   │   │   ├── value_at_risk_inputs.rs
│   │   │   ├── value_at_risk_result.rs
│   │   │   ├── expected_shortfall_result.rs
│   │   │   ├── cash_flow_at_risk_result.rs
│   │   │   ├── earnings_at_risk_result.rs
│   │   │   ├── repricing_gap_result.rs
│   │   │   └── duration_gap_result.rs
│   │   │
│   │   ├── stress_testing/
│   │   │   ├── mod.rs
│   │   │   ├── stress_scenario.rs
│   │   │   ├── liquidity_shock.rs
│   │   │   ├── currency_shock.rs
│   │   │   ├── interest_rate_shock.rs
│   │   │   ├── funding_withdrawal.rs
│   │   │   ├── counterparty_failure.rs
│   │   │   ├── revenue_shock.rs
│   │   │   ├── combined_scenario.rs
│   │   │   └── stress_result.rs
│   │   │
│   │   └── monitoring/
│   │       ├── mod.rs
│   │       ├── risk_snapshot.rs
│   │       ├── risk_budget.rs
│   │       ├── risk_limit_reference.rs
│   │       ├── risk_breach.rs
│   │       └── risk_dashboard_inputs.rs
│   │
│   ├── treasury_analytics/
│   │   ├── mod.rs
│   │   ├── analytics_request.rs
│   │   ├── analytics_snapshot.rs
│   │   ├── cash_efficiency.rs
│   │   ├── liquidity_metrics.rs
│   │   ├── funding_metrics.rs
│   │   ├── debt_metrics.rs
│   │   ├── currency_metrics.rs
│   │   ├── working_capital_metrics.rs
│   │   ├── treasury_performance.rs
│   │   ├── trend_analysis_inputs.rs
│   │   ├── historical_comparison.rs
│   │   └── analytics_reconciliation.rs
│   │
│   ├── treasury_compliance/
│   │   ├── mod.rs
│   │   ├── compliance_requirement.rs
│   │   ├── requirement_profile.rs
│   │   ├── jurisdiction_profile.rs
│   │   ├── regulatory_reference.rs
│   │   ├── compliance_check.rs
│   │   ├── compliance_evidence.rs
│   │   ├── compliance_verdict.rs
│   │   ├── compliance_finding.rs
│   │   ├── remediation_reference.rs
│   │   ├── compliance_history.rs
│   │   └── compliance_report_inputs.rs
│   │
│   ├── treasury_reporting/
│   │   ├── mod.rs
│   │   ├── report_request.rs
│   │   ├── report_scope.rs
│   │   ├── report_basis.rs
│   │   ├── report_snapshot.rs
│   │   ├── cash_position_report.rs
│   │   ├── liquidity_report.rs
│   │   ├── cash_forecast_report.rs
│   │   ├── foreign_exchange_report.rs
│   │   ├── debt_portfolio_report.rs
│   │   ├── funding_report.rs
│   │   ├── counterparty_report.rs
│   │   ├── risk_report.rs
│   │   ├── policy_compliance_report.rs
│   │   ├── sovereign_treasury_report.rs
│   │   ├── consolidated_report.rs
│   │   └── report_reconstruction.rs
│   │
│   ├── sovereign_treasury/
│   │   ├── mod.rs
│   │   │
│   │   ├── public_funds/
│   │   │   ├── mod.rs
│   │   │   ├── public_fund_reference.rs
│   │   │   ├── consolidated_fund.rs
│   │   │   ├── treasury_single_account.rs
│   │   │   ├── special_purpose_fund.rs
│   │   │   ├── contingency_fund.rs
│   │   │   ├── restricted_public_fund.rs
│   │   │   └── public_fund_availability.rs
│   │   │
│   │   ├── fiscal_operations/
│   │   │   ├── mod.rs
│   │   │   ├── fiscal_position.rs
│   │   │   ├── public_revenue_inputs.rs
│   │   │   ├── public_expenditure_inputs.rs
│   │   │   ├── fiscal_balance.rs
│   │   │   ├── primary_balance.rs
│   │   │   ├── financing_requirement.rs
│   │   │   ├── appropriation_reference.rs
│   │   │   └── fiscal_position_history.rs
│   │   │
│   │   ├── public_debt/
│   │   │   ├── mod.rs
│   │   │   ├── public_debt_portfolio.rs
│   │   │   ├── domestic_debt_reference.rs
│   │   │   ├── external_debt_reference.rs
│   │   │   ├── sovereign_bond_reference.rs
│   │   │   ├── treasury_bill_reference.rs
│   │   │   ├── multilateral_loan_reference.rs
│   │   │   ├── sovereign_guarantee_reference.rs
│   │   │   ├── public_debt_service.rs
│   │   │   ├── debt_sustainability_inputs.rs
│   │   │   └── sovereign_refinancing_plan.rs
│   │   │
│   │   ├── reserves/
│   │   │   ├── mod.rs
│   │   │   ├── sovereign_reserve_reference.rs
│   │   │   ├── foreign_currency_reserves.rs
│   │   │   ├── reserve_adequacy_inputs.rs
│   │   │   ├── reserve_liquidity.rs
│   │   │   └── reserve_monitoring.rs
│   │   │
│   │   └── intergovernmental/
│   │       ├── mod.rs
│   │       ├── government_entity_reference.rs
│   │       ├── intergovernmental_transfer.rs
│   │       ├── grants_reference.rs
│   │       ├── revenue_sharing_reference.rs
│   │       └── public_sector_consolidation.rs
│   │
│   ├── institutional/
│   │   ├── mod.rs
│   │   │
│   │   ├── pension/
│   │   │   ├── mod.rs
│   │   │   ├── pension_treasury_profile.rs
│   │   │   ├── actuarial_cash_flow_reference.rs
│   │   │   ├── contribution_forecast.rs
│   │   │   ├── benefit_payment_forecast.rs
│   │   │   ├── pension_liquidity_plan.rs
│   │   │   └── pension_funding_gap.rs
│   │   │
│   │   ├── insurance/
│   │   │   ├── mod.rs
│   │   │   ├── insurance_treasury_profile.rs
│   │   │   ├── premium_cash_flow_reference.rs
│   │   │   ├── claims_cash_flow_reference.rs
│   │   │   ├── reserve_liquidity_requirements.rs
│   │   │   └── insurance_funding_plan.rs
│   │   │
│   │   ├── foundations/
│   │   │   ├── mod.rs
│   │   │   ├── foundation_treasury_profile.rs
│   │   │   ├── restricted_fund_reference.rs
│   │   │   ├── endowment_income_reference.rs
│   │   │   ├── spending_policy_reference.rs
│   │   │   └── sustainable_funding_plan.rs
│   │   │
│   │   └── financial_institutions/
│   │       ├── mod.rs
│   │       ├── institutional_treasury_profile.rs
│   │       ├── deposit_liability_inputs.rs
│   │       ├── wholesale_funding_inputs.rs
│   │       ├── intraday_liquidity.rs
│   │       ├── regulatory_liquidity_inputs.rs
│   │       └── institutional_funding_plan.rs
│   │
│   ├── profiles/
│   │   ├── mod.rs
│   │   ├── treasury_profile.rs
│   │   ├── personal.rs
│   │   ├── household.rs
│   │   ├── community.rs
│   │   ├── sole_trader.rs
│   │   ├── company.rs
│   │   ├── multinational.rs
│   │   ├── government.rs
│   │   ├── international_organization.rs
│   │   └── custom_profile.rs
│   │
│   ├── group_treasury/
│   │   ├── mod.rs
│   │   ├── treasury_group.rs
│   │   ├── group_entity_reference.rs
│   │   ├── centralized_treasury.rs
│   │   ├── decentralized_treasury.rs
│   │   ├── intercompany_funding.rs
│   │   ├── intercompany_netting.rs
│   │   ├── group_cash_visibility.rs
│   │   ├── group_liquidity.rs
│   │   ├── group_currency_exposure.rs
│   │   └── group_reconciliation.rs
│   │
│   ├── treasury_operations/
│   │   ├── mod.rs
│   │   ├── operation_request.rs
│   │   ├── operation_validation.rs
│   │   ├── operation_approval.rs
│   │   ├── payment_instruction_reference.rs
│   │   ├── settlement_instruction_reference.rs
│   │   ├── operation_confirmation.rs
│   │   ├── operation_cancellation.rs
│   │   ├── operation_failure.rs
│   │   └── operation_recovery.rs
│   │
│   ├── crisis_management/
│   │   ├── mod.rs
│   │   ├── liquidity_crisis.rs
│   │   ├── funding_crisis.rs
│   │   ├── counterparty_failure.rs
│   │   ├── currency_disruption.rs
│   │   ├── emergency_liquidity_plan.rs
│   │   ├── contingency_funding.rs
│   │   ├── payment_priority_proposal.rs
│   │   ├── recovery_plan.rs
│   │   └── crisis_monitoring.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── state_machine.rs
│   │   ├── proposal.rs
│   │   ├── validation.rs
│   │   ├── approval.rs
│   │   ├── reservation.rs
│   │   ├── confirmation.rs
│   │   ├── settlement.rs
│   │   ├── reconciliation.rs
│   │   └── closure.rs
│   │
│   ├── monitoring/
│   │   ├── mod.rs
│   │   ├── treasury_monitor.rs
│   │   ├── minimum_cash_breach.rs
│   │   ├── liquidity_shortfall.rs
│   │   ├── debt_maturity_alert.rs
│   │   ├── funding_expiry_alert.rs
│   │   ├── currency_exposure_alert.rs
│   │   ├── policy_breach_alert.rs
│   │   ├── forecast_variance_alert.rs
│   │   ├── stale_balance_alert.rs
│   │   └── monitoring_event.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── treasury_event.rs
│   │   ├── cash_movement_event.rs
│   │   ├── transfer_event.rs
│   │   ├── reservation_event.rs
│   │   ├── funding_event.rs
│   │   ├── settlement_event.rs
│   │   ├── currency_event.rs
│   │   ├── liquidity_event.rs
│   │   └── policy_breach_event.rs
│   │
│   ├── financial_effects/
│   │   ├── mod.rs
│   │   ├── effect_proposal.rs
│   │   ├── cash_transfer_effect.rs
│   │   ├── petty_cash_effect.rs
│   │   ├── funding_effect.rs
│   │   ├── debt_service_effect.rs
│   │   ├── foreign_exchange_effect.rs
│   │   ├── treasury_fee_effect.rs
│   │   ├── settlement_effect.rs
│   │   └── posting_reference.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_time.rs
│   │   ├── recorded_time.rs
│   │   ├── value_date.rs
│   │   ├── settlement_time.rs
│   │   ├── as_of_cash_position.rs
│   │   ├── as_of_liquidity.rs
│   │   ├── historical_reconstruction.rs
│   │   └── backdated_operation.rs
│   │
│   ├── continuous_processing/
│   │   ├── mod.rs
│   │   ├── incremental_cash_position.rs
│   │   ├── incremental_liquidity.rs
│   │   ├── incremental_forecast.rs
│   │   ├── incremental_exposure.rs
│   │   ├── incremental_funding_position.rs
│   │   ├── incremental_policy_evaluation.rs
│   │   ├── processing_watermark.rs
│   │   └── projection_recovery.rs
│   │
│   ├── queries/
│   │   ├── mod.rs
│   │   ├── cash_account_query.rs
│   │   ├── cash_position_query.rs
│   │   ├── liquidity_query.rs
│   │   ├── forecast_query.rs
│   │   ├── funding_query.rs
│   │   ├── debt_query.rs
│   │   ├── exposure_query.rs
│   │   ├── policy_query.rs
│   │   ├── historical_query.rs
│   │   ├── filters.rs
│   │   └── pagination.rs
│   │
│   ├── reconciliation/
│   │   ├── mod.rs
│   │   ├── cash_position_reconciliation.rs
│   │   ├── bank_balance_reconciliation.rs
│   │   ├── physical_cash_reconciliation.rs
│   │   ├── transfer_reconciliation.rs
│   │   ├── settlement_reconciliation.rs
│   │   ├── funding_reconciliation.rs
│   │   ├── liability_reference_reconciliation.rs
│   │   ├── investment_reference_reconciliation.rs
│   │   ├── ledger_reference_reconciliation.rs
│   │   └── discrepancy_resolution.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── treasury_evidence.rs
│   │   ├── balance_evidence.rs
│   │   ├── transfer_evidence.rs
│   │   ├── funding_evidence.rs
│   │   ├── settlement_evidence.rs
│   │   ├── approval_evidence.rs
│   │   ├── market_data_reference.rs
│   │   └── provenance.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── treasury_repository.rs
│   │   ├── ledger_balance_provider.rs
│   │   ├── posting_confirmation.rs
│   │   ├── asset_provider.rs
│   │   ├── liability_provider.rs
│   │   ├── investment_provider.rs
│   │   ├── receivables_provider.rs
│   │   ├── payables_provider.rs
│   │   ├── budget_provider.rs
│   │   ├── tax_result_provider.rs
│   │   ├── actuarial_provider.rs
│   │   ├── market_data_provider.rs
│   │   ├── currency_provider.rs
│   │   ├── financial_math_provider.rs
│   │   ├── statistics_provider.rs
│   │   ├── risk_provider.rs
│   │   ├── optimization_provider.rs
│   │   ├── contract_provider.rs
│   │   ├── financial_instrument_provider.rs
│   │   ├── settlement_confirmation.rs
│   │   ├── authorization_context.rs
│   │   └── transaction_context.rs
│   │
│   ├── consistency/
│   │   ├── mod.rs
│   │   ├── operation_identity.rs
│   │   ├── version_preconditions.rs
│   │   ├── cash_reservation.rs
│   │   ├── reservation_expiry.rs
│   │   ├── idempotency_context.rs
│   │   ├── conflict_detection.rs
│   │   └── invariant_validation.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── cached_cash_position.rs
│   │   ├── cached_market_observations.rs
│   │   ├── offline_cash_record.rs
│   │   ├── provisional_transfer.rs
│   │   ├── pending_confirmation.rs
│   │   ├── offline_forecast.rs
│   │   ├── offline_policy_evaluation.rs
│   │   └── conflict_resolution_rules.rs
│   │
│   ├── migration/
│   │   ├── mod.rs
│   │   ├── legacy_cash_management.rs
│   │   ├── legacy_cash_optimization.rs
│   │   ├── legacy_debt_management.rs
│   │   ├── legacy_foreign_exchange.rs
│   │   ├── legacy_petty_cash.rs
│   │   ├── legacy_sovereign_treasury.rs
│   │   ├── legacy_treasury_analytics.rs
│   │   ├── legacy_treasury_compliance.rs
│   │   ├── legacy_treasury_management.rs
│   │   ├── legacy_treasury_policy.rs
│   │   ├── legacy_treasury_reporting.rs
│   │   ├── legacy_treasury_risk.rs
│   │   ├── external_treasury_import.rs
│   │   ├── opening_balance_import.rs
│   │   ├── precision_conversion.rs
│   │   └── migration_validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_requests.rs
│   │   ├── legacy_responses.rs
│   │   ├── legacy_service_exports.rs
│   │   ├── legacy_storage_mapping.rs
│   │   └── deprecation_policy.rs
│   │
│   ├── verification/
│   │   ├── mod.rs
│   │   ├── cash_position_verification.rs
│   │   ├── transfer_verification.rs
│   │   ├── liquidity_verification.rs
│   │   ├── forecast_verification.rs
│   │   ├── funding_verification.rs
│   │   ├── policy_verification.rs
│   │   ├── historical_verification.rs
│   │   └── reproducibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── treasury_diagnostics.rs
│       ├── liquidity_diagnostics.rs
│       ├── data_quality_report.rs
│       ├── consistency_report.rs
│       └── processing_diagnostics.rs
│
├── tests/
│   ├── foundation/
│   ├── cash_management/
│   ├── petty_cash/
│   ├── cash_position/
│   ├── liquidity/
│   ├── forecasting/
│   ├── cash_optimization/
│   ├── cash_pooling/
│   ├── working_capital/
│   ├── funding/
│   ├── debt_management/
│   ├── credit_facilities/
│   ├── foreign_exchange/
│   ├── hedging/
│   ├── surplus_management/
│   ├── counterparty/
│   ├── collateral/
│   ├── trade_finance/
│   ├── treasury_policy/
│   ├── treasury_risk/
│   ├── treasury_analytics/
│   ├── treasury_compliance/
│   ├── treasury_reporting/
│   ├── sovereign_treasury/
│   ├── institutional/
│   ├── group_treasury/
│   ├── crisis_management/
│   ├── actuarial_integration/
│   ├── investment_integration/
│   ├── liability_integration/
│   ├── accounting_conformance/
│   ├── ledger_integration/
│   ├── continuous_processing/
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
│   ├── cash_position_aggregation.rs
│   ├── large_account_register.rs
│   ├── cash_forecast.rs
│   ├── liquidity_processing.rs
│   ├── currency_exposure.rs
│   ├── group_treasury.rs
│   ├── historical_queries.rs
│   └── reconciliation.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── DOMAIN_BOUNDARIES.md
    ├── TREASURY_MODEL.md
    ├── MONETARY_PRECISION.md
    ├── CASH_MANAGEMENT.md
    ├── PETTY_CASH.md
    ├── CASH_POSITION.md
    ├── LIQUIDITY.md
    ├── CASH_FORECASTING.md
    ├── CASH_OPTIMIZATION.md
    ├── CASH_POOLING.md
    ├── WORKING_CAPITAL.md
    ├── FUNDING.md
    ├── DEBT_MANAGEMENT.md
    ├── CREDIT_FACILITIES.md
    ├── FOREIGN_EXCHANGE.md
    ├── HEDGING.md
    ├── SURPLUS_MANAGEMENT.md
    ├── BANKING_RELATIONSHIPS.md
    ├── COUNTERPARTY.md
    ├── COLLATERAL.md
    ├── TRADE_FINANCE.md
    ├── TREASURY_POLICY.md
    ├── TREASURY_RISK.md
    ├── TREASURY_ANALYTICS.md
    ├── TREASURY_COMPLIANCE.md
    ├── TREASURY_REPORTING.md
    ├── SOVEREIGN_TREASURY.md
    ├── INSTITUTIONAL_TREASURY.md
    ├── GROUP_TREASURY.md
    ├── CRISIS_MANAGEMENT.md
    ├── ACTUARIAL_INTEGRATION.md
    ├── INVESTMENT_INTEGRATION.md
    ├── LIABILITIES_INTEGRATION.md
    ├── MARKET_DATA_INTEGRATION.md
    ├── ACCOUNTING_INTEGRATION.md
    ├── LEDGER_INTEGRATION.md
    ├── CONTINUOUS_PROCESSING.md
    ├── TEMPORAL_SEMANTICS.md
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

The proposed structure preserves all twelve existing service responsibilities while expanding their internal architecture.

Files with similar names in different modules represent different responsibilities, such as an exposure definition versus a reporting projection. Shared business rules must nevertheless have a single implementation. Reconciliation and monitoring modules shall reuse canonical domain operations rather than implement parallel rules.

### 6\. Canonical Treasury model

Every Treasury operation shall have a stable identity and explicit organisational context.

| Attribute                   | Responsibility                    |
| --------------------------- | --------------------------------- |
| Treasury operation ID       | Canonical operation identity      |
| Organisation ID             | Organisational scope              |
| Book ID                     | Applicable financial Book         |
| Treasury account ID         | Applicable Treasury account       |
| Financial account reference | Authoritative account identity    |
| Operation category          | Treasury operation classification |
| Currency                    | Applicable denomination           |
| Amount                      | Exact monetary amount             |
| Effective time              | Economic effective time           |
| Recorded time               | Time recorded by Vimbai           |
| Value date                  | Applicable financial value date   |
| Settlement status           | External settlement state         |
| Reservation reference       | Applicable liquidity reservation  |
| Contract reference          | Applicable contractual terms      |
| Policy version              | Governing Treasury rules          |
| Approval reference          | Authorised decision               |
| Ledger reference            | Confirmed financial recording     |
| Evidence reference          | Supporting documentation          |
| Record version              | Concurrency control               |

Treasury account records must not create competing financial balances.

Their authoritative Treasury-specific attributes may include liquidity restrictions, minimum cash requirements, account purpose, availability conditions and cash-management policies.

Financial balances shall originate from the authoritative financial records.

### 7\. Exact monetary and numerical arithmetic

Treasury shall reuse `vimbai_common::Money` and the authoritative common numerical foundations.

| Quantity             | Representation                                 |
| -------------------- | ---------------------------------------------- |
| Cash balances        | Exact Money                                    |
| Transfers            | Exact Money                                    |
| Funding amounts      | Exact Money                                    |
| Debt service amounts | Exact Money                                    |
| Petty cash           | Exact Money                                    |
| Banking fees         | Exact Money                                    |
| Exchange rates       | Precision-aware decimal                        |
| Interest rates       | Shared rate representation                     |
| Liquidity ratios     | Precision-aware numerical representation       |
| Risk estimates       | Validated approximate numerical representation |
| Forecast uncertainty | Explicit probabilistic representation          |

The six-decimal monetary wire boundary shall be respected.

Internal arithmetic must preserve the precision required by the operation. Currency-specific settlement and reporting rounding shall occur at explicitly defined boundaries.

The existing Treasury modules that round monetary results to two decimal places must be reviewed against this requirement.

Binary floating-point shall not be authoritative for cash balances or financial transaction amounts.

### 8\. Cash management

Cash management shall support multiple cash resources, financial accounts, denominations, account purposes and organisational scopes.

### 8.1 Cash balance distinctions

Illustrative treasury cash position

### $100,000.00

Total recognised cash

60%

25%

15%

Available cash

$60,000

Reserved cash

$25,000

Restricted cash

$15,000

Illustrative mutually exclusive balance categories.

Treasury shall distinguish recognised cash, cleared cash, available cash, restricted cash, reserved cash, pending cash and cash in transit.

Restrictions and reservations may overlap in actual systems. The availability calculation must account for those overlaps rather than deducting the same amount twice.

### 9\. Treasury transfers

The existing `cash_management.rs` documents immediate completion of transfers between Treasury accounts.

The expanded implementation must distinguish internal financial reclassification from actual external movement of funds.

The precise order of settlement and financial recognition shall depend on the transaction and applicable accounting policy.

Treasury must support pending, approved, reserved, submitted, partially settled, settled, failed, cancelled and reconciled operations.

It must never report an external transfer as completed solely because a local record was created.

### 9.1 No direct money-transfer responsibility

Vimbai shall remain capable of recording and managing Treasury operations without becoming a money-transfer business.

Treasury can prepare instructions, record approvals, import settlement confirmations and reconcile financial transactions.

Actual movement of external funds remains the responsibility of authorised external institutions or separately approved integrations.

### 10\. Petty cash

The existing petty cash implementation has a valuable design principle: its fund balance is derived from transactions rather than stored as an independently editable balance.

This principle shall be preserved.

### Petty cash fund illustration

Opening fund ($)

Payments ($)

Replenishments ($)

Expected cash balance

### $425.00

Petty cash must support imprest funds, revolving funds, custodians, vouchers, replenishments, physical cash counts, shortages, overages, supporting receipts and fund closure.

A voucher approval must not necessarily mean cash has been disbursed. Voucher authorisation, payment confirmation and financial recognition shall be separately represented.

### 11\. Liquidity management

Treasury must distinguish cash ownership from actual liquidity availability.

An organisation may own substantial financial assets while lacking enough immediately available cash to meet its obligations.

Illustrative liquidity forecast showing a potential funding shortfall in weeks three and four.

Treasury shall support immediate liquidity, operating liquidity, contingent liquidity, emergency reserves, restricted liquidity and future funding availability.

Credit facilities must not be treated as cash. Their availability must reflect contractual conditions, drawdown restrictions and confirmation status.

### 12\. Cash forecasting

The existing `treasury_management.rs` documents straight-line forecasts derived from historical cash movements.

The expanded Treasury shall support comprehensive cash forecasting.

| Forecast method    | Responsibility                                      |
| ------------------ | --------------------------------------------------- |
| Direct             | Expected receipts and payments                      |
| Indirect           | Financial projections and working capital movements |
| Rolling            | Continuously updated forecast horizon               |
| Historical         | Historical cash-flow patterns                       |
| Seasonal           | Seasonal operating behaviour                        |
| Contractual        | Contractually scheduled cash flows                  |
| Probabilistic      | Cash flows with uncertainty                         |
| Scenario-based     | Alternative economic conditions                     |
| Actuarial-informed | Projected pension and insurance obligations         |

General statistical forecasting algorithms shall remain in Statistics or the applicable shared mathematical foundation.

Treasury owns the financial context, cash-flow assembly, forecast assumptions and operational interpretation.

Hypothetical cash forecasts. Negative projected cash represents an unfunded requirement, not necessarily an authorised overdraft.

Forecast horizons must not be hardcoded to a particular number of days, weeks, months or years.

### 13\. Cash burn and financial runway

Treasury shall calculate operating cash consumption using appropriately classified cash flows.

### Cash runway illustration

Available cash ($)

Monthly inflows ($)

Monthly outflows ($)

Monthly net burn

### $5,000.00

Estimated runway

### 10.0 months

Assumes constant cash flows and no additional financing or exceptional obligations.

Production runway calculations must incorporate scheduled obligations, cash restrictions, uncertain receipts and changing operating conditions.

### 14\. Cash optimisation

The existing cash optimisation module uses rules for reallocating surplus cash and replenishing underfunded accounts.

The expanded implementation must support configurable optimisation objectives.

| Objective                  | Purpose                                 |
| -------------------------- | --------------------------------------- |
| Liquidity preservation     | Maintain adequate available cash        |
| Yield improvement          | Improve return on eligible surplus cash |
| Funding cost reduction     | Reduce avoidable borrowing costs        |
| Transaction cost reduction | Minimise unnecessary transfers          |
| Risk reduction             | Reduce concentrated exposures           |
| Reserve adequacy           | Maintain required financial buffers     |
| Currency efficiency        | Reduce unnecessary conversions          |
| Working capital efficiency | Improve cash availability               |

Treasury shall define optimisation objectives and constraints.

Reusable mathematical solvers shall remain outside Treasury.

Recommendations must be preserved historically rather than replaced without trace.

### 15\. Cash pooling

Treasury shall support centralised and decentralised cash pooling across authorised entities.

Supported structures shall include physical pooling, notional pooling, zero-balance sweeping, target-balance sweeping and intercompany netting.

Consolidated cash visibility does not automatically grant one organisation access to another organisation's funds.

Ownership, Contracts, Accounting and Security must preserve the applicable legal and financial boundaries.

### 16\. Working capital management

Treasury shall consume authoritative receivables, payables and inventory information to evaluate cash availability.

The cash conversion cycle may be represented as:

CCC=DIO+DSO-DPO

Where:

| Metric | Meaning                    |
| ------ | -------------------------- |
| DIO    | Days inventory outstanding |
| DSO    | Days sales outstanding     |
| DPO    | Days payable outstanding   |
| CCC    | Cash conversion cycle      |

Treasury shall use these results to assess working capital requirements, collection timing, supplier payment requirements and funding gaps.

Receivables, Payables and Assets retain their authoritative records.

Treasury must not create another purchases ledger, sales ledger or inventory register.

### 17\. Funding management

Treasury shall manage the operational strategy for obtaining and maintaining adequate financial resources.

Funding sources may include retained cash, owner contributions, equity financing, loans, revolving facilities, overdrafts, bonds, grants, intercompany financing and other authorised financing arrangements.

Treasury shall compare funding alternatives using applicable costs, maturity, currency, collateral requirements, contractual restrictions, refinancing exposure and financial resilience.

It shall generate funding proposals rather than independently create contractual liabilities.

### 18\. Debt management

The existing `debt_management.rs` implements loan schedules and debt summaries using decimal arithmetic.

This functionality must be reconciled with the proposed Liabilities architecture.

| Responsibility                    | Authoritative component |
| --------------------------------- | ----------------------- |
| Loan contractual terms            | Contracts               |
| Financial instrument definition   | Financial Instruments   |
| Debt obligation register          | Liabilities             |
| Outstanding liability measurement | Liabilities             |
| Reusable amortisation mathematics | Financial Mathematics   |
| Debt funding strategy             | Treasury                |
| Debt servicing liquidity          | Treasury                |
| Refinancing analysis              | Treasury                |
| Accounting recognition            | Accounting              |
| Financial transactions            | Ledger Core             |

Treasury shall consume authoritative debt schedules rather than maintain a competing outstanding principal balance.

Illustrative debt maturity profile. Concentrated maturities can create refinancing and liquidity risks.

The existing monthly annuity implementation must not become the universal assumption for every debt instrument.

Contractual schedules may be irregular, variable-rate, interest-only, bullet repayment, inflation-linked, contingent or otherwise customised.

### 19\. Credit facilities

Treasury shall manage the operational availability of financing facilities.

| Facility attribute               | Example  |
| -------------------------------- | -------- |
| Authorised facility              | $100,000 |
| Outstanding drawdown             | $35,000  |
| Pending reservation              | $10,000  |
| Remaining potential availability | $55,000  |

The remaining availability is conditional on applicable contractual terms and restrictions.

Liabilities owns confirmed borrowing obligations. Treasury manages funding availability, planned drawdowns, facility utilisation and upcoming facility expirations.

### 20\. Foreign exchange management

The existing `foreign_exchange.rs` documents a fixed exchange-rate table using USD as its base.

This must be replaced as the authoritative rate source.

Currency and Market Data shall provide the applicable currency definitions and exchange-rate observations.

Treasury shall support direct currency conversion, cross-currency conversion, transaction exposure, economic exposure, foreign currency liquidity and multi-currency funding.

### Foreign exchange calculation illustration

Source currency amount

Target currency units per source unit

Converted amount

### 8,500

Manually supplied hypothetical exchange rate, not a live market quote.

Every conversion must retain the rate source, observation time, currency pair, quote convention, applicable fees and rounding policy.

No universal base currency shall be hardcoded.

### 21\. Treasury hedging

Treasury shall manage hedging objectives and operational exposures without implementing another derivative pricing engine.

Supported hedging contexts include currency risk, interest-rate risk, commodity risk and other applicable Treasury exposures.

Illustrative currency exposure

### $1,000,000

70% hedged

30%

Hedged exposure

$700,000

Residual exposure

$300,000

Treasury shall identify exposures, define hedge objectives, prepare hedge proposals and monitor residual exposures.

Financial Instruments defines the instruments. Valuation measures their economic value. Risk provides reusable risk calculations. Accounting determines whether hedge accounting is applicable.

### 22\. Surplus cash and Investment integration

Treasury determines how much surplus cash can be made available for investment.

Investment determines how authorised capital is allocated to investment portfolios.

Treasury must not implement its own investment portfolios, acquisition lots, investment performance calculations or investment ownership register.

Investment shall provide expected income, maturity, redemption and liquidity information back to Treasury.

### 23\. Banking relationships and counterparty management

Treasury shall manage relationships with financial institutions and counterparties from a financial operations perspective.

This includes banking service requirements, fee analysis, counterparty limits, account concentration, settlement exposure and service availability.

Financial institution identities shall be referenced rather than independently duplicated.

Treasury shall not store unnecessary banking credentials or implement authentication mechanisms belonging to external banks.

### 24\. Collateral and margin management

Treasury shall evaluate the liquidity implications of collateral commitments.

Supported information includes pledged assets, eligible collateral, collateral availability, margin requirements, margin calls and funding requirements.

Assets and Ownership retain the authoritative resource and ownership information.

Contracts and Liabilities retain applicable obligations.

Valuation provides collateral measurements.

Treasury determines whether sufficient eligible financial resources are available to satisfy the resulting requirements.

### 25\. Trade finance

Treasury shall support the funding implications of international and domestic trade.

Applicable arrangements include letters of credit, bank guarantees, invoice financing, supply-chain financing and trade-related credit facilities.

Treasury shall monitor funding requirements, settlement dates, currency exposure and available facilities.

It must not duplicate procurement, inventory, contract administration or accounts payable.

### 26\. Treasury policies

The existing Treasury policy implementation recognises six fixed policy categories.

The expanded implementation shall support extensible, versioned and scoped policies.

| Policy category    | Example responsibility           |
| ------------------ | -------------------------------- |
| Cash               | Minimum available cash           |
| Liquidity          | Required financial buffers       |
| Funding            | Permitted financing sources      |
| Debt               | Borrowing restrictions           |
| Foreign exchange   | Currency exposure constraints    |
| Hedging            | Permitted hedging activities     |
| Counterparty       | Financial institution exposure   |
| Investment surplus | Eligible surplus cash deployment |
| Petty cash         | Fund and disbursement limits     |
| Sovereign          | Public financial restrictions    |
| Emergency          | Contingency funding requirements |
| Custom             | Organisation-specific policies   |

Policy evaluation shall distinguish compliant, non-compliant, warning, not applicable, not evaluated and indeterminate results.

A missing policy or missing evidence must not automatically produce a compliant result.

Treasury business-policy evaluation does not replace Security authorisation.

### 27\. Treasury risk management

Treasury shall provide Treasury-specific exposure information to the appropriate risk calculation foundations.

| Risk               | Treasury responsibility                    |
| ------------------ | ------------------------------------------ |
| Liquidity risk     | Cash shortfall and funding exposure        |
| Funding risk       | Funding availability and diversification   |
| Refinancing risk   | Upcoming debt maturity requirements        |
| Interest-rate risk | Funding and repricing exposure             |
| Currency risk      | Net foreign currency exposure              |
| Counterparty risk  | Exposure to financial counterparties       |
| Settlement risk    | Pending financial settlements              |
| Concentration risk | Excessive reliance on particular resources |
| Operational risk   | Treasury operation evidence                |
| Sovereign risk     | Applicable public funding exposures        |

The existing fixed confidence levels and z-scores in `treasury_risk.rs` must be reviewed.

Risk calculations shall use explicitly selected models, validated parameters and documented assumptions.

Treasury shall not implement another general-purpose statistical or risk engine.

### 28\. Stress testing and crisis management

Treasury must evaluate the ability of an organisation to survive adverse financial conditions.

Illustrative stress scenarios. The combined crisis indicates a potential $35,000 funding shortfall.

Stress scenarios may include revenue collapse, delayed receivables, currency depreciation, interest-rate increases, bank failure, withdrawal of credit facilities, exceptional insurance claims and unexpected public expenditure.

Hypothetical scenarios must never mutate authoritative Treasury or ledger records.

Crisis management shall generate contingency funding plans, emergency liquidity requirements and authorised operational proposals.

### 29\. Treasury analytics

The existing `treasury_analytics.rs` already delegates KPI mathematics to `vimbai_treasury_fx::analytics`.

This separation must be preserved and strengthened.

Treasury analytics shall support:

| Metric                | Purpose                                       |
| --------------------- | --------------------------------------------- |
| Available liquidity   | Immediately usable financial resources        |
| Cash burn             | Net operating cash consumption                |
| Cash runway           | Estimated liquidity survival horizon          |
| Cash concentration    | Distribution across accounts and institutions |
| Funding cost          | Cost of available financing                   |
| Debt service coverage | Ability to service debt                       |
| Cash conversion cycle | Working capital efficiency                    |
| Currency exposure     | Foreign currency financial exposure           |
| Forecast accuracy     | Reliability of previous forecasts             |
| Facility utilisation  | Use of financing facilities                   |
| Reserve adequacy      | Compliance with required buffers              |
| Treasury efficiency   | Operational effectiveness                     |

Analytical results must preserve their input data, calculation basis, effective time and methodology version.

A new analytical snapshot must not destroy historical analytical evidence.

### 30\. Treasury compliance

The existing compliance implementation documents six default checks and treats an empty set of checks as a compliance rate of one.

The expanded design must distinguish a successful evaluation from the absence of evaluation.

### Illustrative Treasury compliance assessment

Minimum cash requirement

Compliant

Counterparty concentration

Warning

Foreign exchange exposure

Non-compliant

Funding diversification

Not evaluated

Regulatory liquidity requirement

Not applicable

Compliance requirements must be versioned by jurisdiction, organisation category, regulatory applicability and effective date.

Read-only queries should not silently initialise compliance requirements.

Compliance configuration and evaluation must be explicit, authorised operations.

### 31\. Sovereign Treasury

The existing `sovereign_treasury.rs` shall expand into comprehensive public-sector Treasury infrastructure.

It must support national governments, provincial governments, local authorities, municipalities, public institutions and international organisations.

### 31.1 Public financial resources

Public Treasury shall support consolidated funds, treasury single accounts, contingency funds, special-purpose funds, grants, restricted public resources and intergovernmental financial arrangements.

Budgeting and applicable public financial management systems retain appropriation authority.

### 31.2 Fiscal position

Treasury shall support fiscal cash positions, financing requirements, fiscal balances, primary balances, debt service and applicable public debt sustainability inputs.

The existing fiscal position overwrite behaviour must be replaced with historically reproducible records.

Missing fiscal ratios must remain unavailable rather than silently defaulting to zero.

### 31.3 Sovereign debt

Treasury shall monitor domestic debt, external debt, sovereign bonds, treasury bills, multilateral loans, guarantees and refinancing requirements.

The underlying obligations remain authoritative in Liabilities.

### 31.4 Sovereign reserves

Treasury shall support reserve liquidity assessment and reserve availability monitoring.

Sovereign investment portfolios remain in Investment.

Treasury must not independently assume the authority of a central bank or monetary policy institution.

### 32\. Integration with Actuarial

The inspected `common/actuarial/ACTUARIAL-DESIGN.md` establishes Actuarial as the proposed common foundation for mortality, longevity, survival, insurance mathematics, pension mathematics and uncertain future financial obligations.

Treasury shall consume actuarial results without duplicating actuarial mathematical models.

| Actuarial responsibility     | Treasury responsibility                        |
| ---------------------------- | ---------------------------------------------- |
| Mortality modelling          | Consume projected payment requirements         |
| Longevity projections        | Evaluate long-term funding requirements        |
| Pension benefit projections  | Prepare pension liquidity plans                |
| Insurance claims projections | Prepare claims funding plans                   |
| Survival probabilities       | Consume life-contingent cash-flow inputs       |
| Demographic projections      | Evaluate long-term public funding needs        |
| Actuarial uncertainty        | Evaluate liquidity under alternative scenarios |

Illustrative pension Treasury forecast using hypothetical actuarial benefit-payment inputs.

Actuarial determines the mathematical projections.

Liabilities determines the applicable obligation information.

Investment manages the supporting investment portfolio.

Treasury determines how and when the required cash can be made available.

Accounting and Ledger Core determine and record applicable financial effects.

### 33\. Institutional Treasury

### 33.1 Pension Treasury

Pension Treasury shall support contribution receipts, benefit payment requirements, liquidity buffers, investment redemption requirements and long-term funding gaps.

It must not implement pension administration or actuarial liability valuation.

### 33.2 Insurance Treasury

Insurance Treasury shall support premium cash flows, claims payment forecasts, emergency liquidity, reserve liquidity requirements and funding under adverse claims scenarios.

It must not implement underwriting, premium calculation or insurance reserve measurement.

### 33.3 Foundation Treasury

Foundation Treasury shall support restricted capital, endowment income, operating funding, spending restrictions, grant disbursement requirements and long-term financial sustainability.

For an institution such as the proposed Mzilikazi Foundation, Treasury could monitor operating liquidity while preserving applicable permanent capital restrictions.

It must not permit Treasury operations to override constitutional asset locks or ownership restrictions.

### 33.4 Financial institution Treasury

Financial institution Treasury shall support wholesale funding, deposit-related cash requirements, intraday liquidity, regulatory liquidity inputs, collateral availability and contingency funding.

Regulatory calculations must use applicable jurisdiction-specific requirements rather than universal hardcoded thresholds.

### 34\. Group and multinational Treasury

Vimbai shall support organisations operating across multiple entities, currencies, jurisdictions and independent deployments.

Group Treasury shall support consolidated cash visibility, intercompany funding, centralised Treasury, decentralised Treasury, cash pooling and group currency exposure.

The system must distinguish:

| View                   | Meaning                                                         |
| ---------------------- | --------------------------------------------------------------- |
| Entity Treasury        | Financial resources of one legal entity                         |
| Group Treasury         | Authorised group-wide operational visibility                    |
| Consolidated reporting | Accounting-defined consolidated financial information           |
| Pooled liquidity       | Resources available under applicable pooling arrangements       |
| Federated Treasury     | Authorised information exchanged across independent deployments |

Consolidated visibility shall not imply unrestricted access to every underlying financial resource.

### 35\. Treasury and Ledger Core integration

Treasury shall never independently create an authoritative financial transaction.

Consider an internal transfer of $5,000 between two bank accounts belonging to the same entity.

The illustrative accounting effect is:

| Account                  | Debit  | Credit |
| ------------------------ | ------ | ------ |
| Destination bank account | $5,000 |        |
| Source bank account      |        | $5,000 |
| Total                    | $5,000 | $5,000 |

Treasury manages the operation, validates liquidity requirements and preserves settlement evidence.

Accounting determines the applicable journal.

Ledger Core validates and records the financial transaction.

Treasury must not implement duplicate journal validation, debit-credit balancing, ledger posting, accounting periods, ledger cryptographic verification or authoritative ledger balances.

### 36\. Continuous Treasury processing

Users must be able to obtain Treasury information at any minute, hour, day, month or year without waiting for financial period closure.

When a confirmed transaction changes cash availability, Treasury projections shall update incrementally.

When an obligation changes, Treasury shall update the applicable funding forecasts.

When an exchange-rate observation changes, Treasury may update currency exposure estimates without creating an unnecessary financial posting.

Every query must disclose its processing watermark, effective time and applicable confirmation status.

### 37\. Historical reconstruction

Treasury shall support both effective-time and recorded-time queries.

| Query                           | Required result                                |
| ------------------------------- | ---------------------------------------------- |
| Cash position yesterday         | Applicable historical cash position            |
| Available liquidity last year   | Applicable balances and restrictions           |
| Historical forecast             | Original forecast and assumptions              |
| Historical funding availability | Facilities and terms applicable at that time   |
| Historical policy compliance    | Policy version and evidence                    |
| Historical exchange exposure    | Positions and applicable exchange observations |
| Historical Treasury decision    | Original information and approvals             |
| Corrected historical position   | Applicable corrections and effective dates     |

Users must be able to distinguish what was known at a historical moment from information subsequently corrected or received.

Historical evidence shall not be silently overwritten.

### 38\. Treasury intelligence without AI

Treasury shall provide deterministic and explainable financial intelligence.

| Capability                    | Purpose                                          |
| ----------------------------- | ------------------------------------------------ |
| Cash shortfall detection      | Identify potential inability to fund obligations |
| Excess cash detection         | Identify potentially idle resources              |
| Minimum cash monitoring       | Identify buffer breaches                         |
| Debt maturity monitoring      | Identify upcoming funding requirements           |
| Facility expiry monitoring    | Identify financing availability changes          |
| Currency exposure monitoring  | Identify excessive foreign currency exposure     |
| Forecast variance analysis    | Explain forecast deviations                      |
| Counterparty concentration    | Identify concentrated financial resources        |
| Duplicate operation detection | Prevent repeated Treasury operations             |
| Reconciliation monitoring     | Identify inconsistencies                         |
| Cash runway monitoring        | Evaluate financial sustainability                |
| Policy breach monitoring      | Identify prohibited or exceptional operations    |
| Crisis detection              | Identify emerging liquidity stress               |

These capabilities must work without generative AI.

Vimbai Intelligence may combine Treasury insights with information from other domains, but Treasury remains authoritative for its own operational financial rules.

### 39\. Global standards and regulatory support

Treasury shall provide information relevant to applicable accounting, regulatory and public financial frameworks.

| Framework                               | Treasury contribution                       |
| --------------------------------------- | ------------------------------------------- |
| IAS 7                                   | Cash and cash-equivalent information        |
| IAS 21                                  | Foreign currency information                |
| IFRS 7                                  | Liquidity and financial risk disclosures    |
| IFRS 9                                  | Funding and hedging information             |
| IFRS 13                                 | Applicable valuation references             |
| IPSAS 2                                 | Public-sector cash-flow information         |
| IPSAS 4                                 | Foreign exchange information                |
| IPSAS 41                                | Financial instrument information            |
| Basel liquidity standards               | Applicable institutional liquidity inputs   |
| Government Finance Statistics           | Applicable fiscal and public debt inputs    |
| National regulations                    | Jurisdiction-specific Treasury requirements |
| Public financial management legislation | Public fund and appropriation restrictions  |

Accounting remains responsible for statutory financial statements.

Treasury reporting must not independently claim regulatory compliance merely because a particular metric has been calculated.

### 40\. End-to-end security

Treasury is a particularly sensitive domain because it manages financial availability and prepares operations affecting financial resources.

Security shall enforce organisation isolation, Book isolation, least privilege, RBAC, ABAC, separation of duties and evidence-based authorisation.

| Operation                  | Required control                      |
| -------------------------- | ------------------------------------- |
| View cash position         | Applicable scope permission           |
| Prepare transfer           | Treasury operation permission         |
| Approve transfer           | Applicable approval authority         |
| Confirm settlement         | Authoritative settlement evidence     |
| Change minimum cash        | Policy administration permission      |
| Modify funding strategy    | Applicable decision authority         |
| Change counterparty limits | Authorised policy change              |
| Override restrictions      | Explicit permitted exception          |
| Close petty cash fund      | Reconciliation and closure authority  |
| Access sovereign funds     | Applicable public financial authority |

Treasury shall consume trusted authorisation context from Security and application orchestration.

It must not trust caller-supplied claims of approval or financial authority.

### 41\. Concurrency and consistency

Consider two users attempting to allocate money from the same $1,000 available cash balance.

One requests $800 and the other requests $500.

Both operations cannot independently succeed against the same unreserved $1,000.

Treasury shall define reservation and availability invariants.

Database and application orchestration shall enforce the required transactional guarantees.

| Concurrent operation              | Required protection                 |
| --------------------------------- | ----------------------------------- |
| Competing cash transfers          | Prevent double allocation           |
| Transfer and account closure      | Preserve valid account state        |
| Reservation and cancellation      | Release resources exactly once      |
| Competing funding drawdowns       | Respect facility availability       |
| Policy change and transfer        | Validate applicable policy version  |
| Duplicate settlement confirmation | Prevent duplicate financial effects |
| Cash forecast and new obligation  | Preserve consistent input versions  |
| Concurrent petty cash payments    | Prevent unauthorised overspending   |
| Offline conflicting operations    | Preserve and reconcile conflicts    |

Treasury shall not implement another database transaction manager or distributed consensus protocol.

### 42\. Offline-first Treasury

Treasury shall remain usable without internet connectivity.

| Capability                             | Offline support                   |
| -------------------------------------- | --------------------------------- |
| View previously confirmed cash records | Yes                               |
| Record physical cash movements         | Yes, subject to local authority   |
| Manage local petty cash                | Yes                               |
| Prepare Treasury proposals             | Yes                               |
| Prepare cash forecasts                 | Yes                               |
| Analyse cached currency exposure       | Yes                               |
| Evaluate available local policies      | Yes                               |
| Obtain live exchange rates             | Requires external data            |
| Confirm external bank settlement       | Requires authoritative evidence   |
| Execute external transfers             | Not an offline Treasury guarantee |
| Obtain new external financing          | Requires external confirmation    |

Cached information must retain its freshness and confirmation status.

Offline operations affecting shared financial resources must use authorised local allocation rights, reservations or provisional states.

Competing offline claims must not be resolved through silent last-write-wins behaviour.

### 43\. Treasury user interface

Treasury capabilities shall be exposed within the applicable Book context.

### Treasury

Company Book · Illustrative interfaceAvailable cash

### $84,500.00

Expected inflows

### $32,000

Expected outflows

### $27,500

Cash forecast

Cash

Liquidity

Funding

Petty cash

Transfers

Risk

Upcoming obligations

Payroll

Upcoming payment

$12,500

Debt service

Upcoming maturity

$5,000

Personal Books may expose simple cash availability and financial commitments.

Company Books may expose funding, liquidity, cash forecasting and Treasury policies.

Government Books may expose public funds, fiscal positions and sovereign funding.

Commercial entitlements remain controlled by Monetization. Treasury must not bypass paid-feature restrictions on financial analysis.

### 44\. Scalability and resource management

Personal

Local cash management on an offline mobile device.

Household

Shared cash availability and emergency reserves.

Enterprise

Multiple accounts, currencies, funding facilities and cash forecasts.

Institutional

Large-scale liquidity, collateral and financing operations.

Global and sovereign

Federated Treasury across independent organisations and jurisdictions.

Treasury shall support incremental aggregation, cursor-based pagination, partition-aware processing, streaming observations, configurable batching, bounded memory, cancellation and backpressure.

No hardcoded business limits shall restrict the number of accounts, currencies, funding facilities, organisations, policies, Treasury operations or historical records.

Configurable operational resource limits remain necessary to protect system availability.

Large-scale performance must be established through measured benchmarks.

### 45\. Resilience and recovery

| Failure                      | Required behaviour                                   |
| ---------------------------- | ---------------------------------------------------- |
| Application crash            | Recover interrupted Treasury operations              |
| Database failure             | Preserve committed financial integrity               |
| External bank unavailable    | Preserve pending settlement status                   |
| Market Data unavailable      | Mark cached observations as stale                    |
| Funding provider unavailable | Mark unconfirmed funding as unavailable or uncertain |
| Duplicate operation          | Return the existing operation outcome                |
| Forecast failure             | Preserve previous forecast and report failure        |
| Ledger posting failure       | Preserve pending financial status                    |
| Settlement discrepancy       | Create reconciliation exception                      |
| Projection corruption        | Rebuild from authoritative records                   |
| Offline conflict             | Preserve conflicting operations                      |
| Organisation failure         | Isolate the affected organisation                    |
| Missing actuarial inputs     | Reject unsupported projections                       |

Missing information must not silently become zero.

Failed operations must not silently become successful operations.

Unconfirmed financial resources must not silently become available cash.

### 46\. External migration

Treasury shall support importing financial information from bank statements, cashbooks, spreadsheets, existing Treasury systems, debt schedules, financing agreements, physical documents and handwritten records.

Vimbai Multimodal and OCR+ may extract candidate information.

Treasury validates the extracted Treasury context, financial account references, currencies, dates, restrictions and operation identities.

Accounting and Ledger Core remain responsible for authorised opening financial balances and applicable financial postings.

Imported opening balances must not generate fabricated historical transactions.

### 47\. Migration of existing Treasury implementations

| Existing file          | Proposed disposition                                                                              |
| ---------------------- | ------------------------------------------------------------------------------------------------- |
| lib.rs                 | Preserve public crate identity and compatible exports                                             |
| helpers.rs             | Retain shared helper reuse; migrate Treasury-specific validation into typed modules               |
| cash_management.rs     | Expand into accounts, balances, movements and transfers                                           |
| cash_optimization.rs   | Expand into configurable optimisation and recommendation history                                  |
| debt_management.rs     | Retain funding and debt portfolio management; consolidate obligation measurement with Liabilities |
| foreign_exchange.rs    | Replace fixed rate authority with Currency and Market Data references                             |
| petty_cash.rs          | Expand into funds, transactions, vouchers and controls                                            |
| sovereign_treasury.rs  | Expand into public funds, fiscal operations, public debt and reserves                             |
| treasury_analytics.rs  | Preserve reusable calculations and version analytical snapshots                                   |
| treasury_compliance.rs | Replace fixed checks with extensible requirement profiles                                         |
| treasury_management.rs | Expand into cash positions, forecasting and Treasury operations                                   |
| treasury_policy.rs     | Expand into definitions, limits and enforcement                                                   |
| treasury_reporting.rs  | Expand into continuous, reproducible Treasury reporting                                           |
| treasury_risk.rs       | Expand into exposure management and shared risk model integration                                 |

Existing API routes, record identities and storage contracts must be preserved during migration where compatible with financial correctness.

Legacy behaviours that are financially incorrect must be explicitly corrected, versioned and documented rather than preserved indefinitely.

The migration shall not leave competing Treasury implementations active.

### 48\. Dependency architecture

The existing package name shall remain:

```toml
[package]
name = "vimbai_service_treasury"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Universal treasury, liquidity and funding management infrastructure."
```

The crate shall enforce:

```rust
#![forbid(unsafe_code)]
```

The existing dependencies shall be audited before modification.

| Dependency               | Proposed treatment                                                              |
| ------------------------ | ------------------------------------------------------------------------------- |
| vimbai_common            | Preserve authoritative shared financial types                                   |
| vimbai_store             | Preserve compatibility while isolating persistence behind appropriate contracts |
| vimbai_treasury_fx       | Reuse existing financial mathematics and analytics                              |
| serde_json               | Preserve legacy interfaces while introducing validated typed contracts          |
| Other common foundations | Introduce only when implemented and architecturally approved                    |
| Other domain crates      | Coordinate through application orchestration                                    |

Treasury shall not introduce direct dependencies on Accounting, Investment, Assets, Liabilities or other business domains merely to access their internal implementation.

### 49\. Fundamental Treasury invariants

| Invariant              | Requirement                                                   |
| ---------------------- | ------------------------------------------------------------- |
| Monetary integrity     | Exact authoritative financial amounts                         |
| Cash integrity         | No competing authoritative cash balances                      |
| Availability integrity | Restricted resources cannot be treated as freely available    |
| Reservation integrity  | Financial resources cannot be allocated twice                 |
| Transfer integrity     | Confirmed transfers reconcile to applicable financial records |
| Settlement integrity   | Pending and settled operations remain distinguishable         |
| Funding integrity      | Financing availability reflects contractual conditions        |
| Debt integrity         | Debt information reconciles with Liabilities                  |
| Currency integrity     | Every conversion retains applicable rate evidence             |
| Forecast integrity     | Assumptions and uncertainty remain explicit                   |
| Policy integrity       | Applicable policies are versioned and enforced                |
| Historical integrity   | Historical Treasury information remains reproducible          |
| Scope integrity        | Organisation and Book boundaries remain protected             |
| Actuarial integrity    | Actuarial projections retain authoritative references         |
| Scenario integrity     | Hypothetical results cannot mutate confirmed records          |
| Concurrency integrity  | Conflicting operations cannot silently succeed                |
| Recovery integrity     | Interrupted operations remain recoverable                     |
| Financial integrity    | Treasury cannot fabricate authoritative ledger postings       |

### 50\. Testing and verification

### Treasury acceptance checklist

0/36

Exact monetary arithmetic

Authoritative cash balance reconciliation

Cash availability and restrictions

Concurrent cash reservation

Internal and external transfer lifecycle

Petty cash fund conservation

Physical cash reconciliation

Liquidity assessment

Cash forecasting

Forecast accuracy and uncertainty

Cash optimisation

Cash pooling

Working capital integration

Funding management

Debt servicing integration

Credit facility availability

Multi-currency Treasury

Exchange-rate provenance

Hedging integration

Investment integration

Counterparty monitoring

Treasury policy enforcement

Compliance evaluation

Treasury risk integration

Stress testing

Sovereign Treasury

Actuarial integration

Group Treasury isolation

Accounting integration

Ledger Core integration

Continuous processing

Historical reconstruction

Offline conflict handling

Crash recovery

Legacy migration

Large-scale performance

Proposed acceptance criteria. No tests were executed during this design inspection.

Verification shall include unit testing, integration testing, property-based testing, differential testing, regression testing, numerical verification, concurrency testing, fault injection, security testing, conformance testing and performance benchmarking.

### 51\. Per-file documentation standards

Every substantive file shall have a detailed design contract following the applicable repository engineering constitution.

| Required section      | Responsibility                              |
| --------------------- | ------------------------------------------- |
| Purpose               | Why the file exists                         |
| Status                | Current implementation and design readiness |
| Responsibilities      | Authoritative file responsibilities         |
| Non-responsibilities  | Explicit boundaries                         |
| Dependencies          | Permitted dependencies                      |
| Interfaces            | Public and internal contracts               |
| Inputs and outputs    | Typed data requirements                     |
| Invariants            | Conditions that must always hold            |
| Precision             | Numerical representation and rounding       |
| Security              | Applicable authorisation requirements       |
| Concurrency           | Concurrent operation semantics              |
| Temporal semantics    | Effective and recorded time                 |
| Failure handling      | Explicit error behaviour                    |
| Recovery              | Recovery and reconciliation                 |
| Resource requirements | Scalability and resource management         |
| Compatibility         | Existing interfaces and migration           |
| Verification          | Required test evidence                      |
| Freeze criteria       | Conditions for design approval              |

Every proposed source file must contain substantive implementation when implemented. Empty placeholder modules must not be represented as completed functionality.

### 52\. Implementation roadmap

| Phase | Required work                                                       |
| ----- | ------------------------------------------------------------------- |
| 1     | Complete inspection of all existing Treasury source files           |
| 2     | Read and reconcile the complete repository engineering constitution |
| 3     | Audit Treasury consumers, API routes and storage contracts          |
| 4     | Reconcile all applicable common and domain designs                  |
| 5     | Establish canonical Treasury interfaces                             |
| 6     | Establish authoritative cash balance contracts                      |
| 7     | Restructure cash management                                         |
| 8     | Strengthen petty cash                                               |
| 9     | Implement reservation and transfer consistency                      |
| 10    | Implement cash position projections                                 |
| 11    | Expand liquidity management                                         |
| 12    | Expand cash forecasting                                             |
| 13    | Expand cash optimisation                                            |
| 14    | Implement cash pooling                                              |
| 15    | Integrate working capital information                               |
| 16    | Expand funding management                                           |
| 17    | Reconcile debt management with Liabilities                          |
| 18    | Implement credit facility management                                |
| 19    | Replace fixed exchange-rate authority                               |
| 20    | Expand foreign exchange and hedging                                 |
| 21    | Integrate Investment                                                |
| 22    | Implement collateral and counterparty management                    |
| 23    | Expand Treasury policies                                            |
| 24    | Expand Treasury risk                                                |
| 25    | Expand analytics and compliance                                     |
| 26    | Implement continuous Treasury reporting                             |
| 27    | Expand sovereign Treasury                                           |
| 28    | Implement institutional Treasury profiles                           |
| 29    | Integrate Actuarial                                                 |
| 30    | Implement group Treasury                                            |
| 31    | Implement crisis and contingency funding                            |
| 32    | Integrate Accounting and Ledger Core                                |
| 33    | Implement historical reconstruction                                 |
| 34    | Verify offline operation                                            |
| 35    | Verify security and concurrency                                     |
| 36    | Complete migration and compatibility                                |
| 37    | Execute conformance and performance tests                           |
| 38    | Establish D4 design readiness                                       |
| 39    | Establish production readiness through implementation evidence      |

### 53\. Current readiness assessment

Existing Treasury crate

Verified

Complete Treasury directory inventory

Verified

Existing package manifest

Inspected

All 14 source file introductions

Inspected

Existing service responsibilities

Identified

Actuarial design introduction

Inspected

Repository constitution introduction

Inspected

Complete source implementation audit

Outstanding

Complete cross-crate reconciliation

Outstanding

Expanded directory architecture

Proposed

Individual file design contracts

Pending

D4 readiness

Not established

Production readiness

Not verified

### 54\. Final architectural mandate

Vimbai shall preserve the following separation of responsibilities.

| Fundamental question                                                        | Responsible component |
| --------------------------------------------------------------------------- | --------------------- |
| What financial resources exist?                                             | Assets                |
| Who owns those resources?                                                   | Ownership             |
| What financial obligations exist?                                           | Liabilities           |
| What contractual terms apply?                                               | Contracts             |
| What financial instruments exist?                                           | Financial Instruments |
| What are the current market conditions?                                     | Market Data           |
| What are the applicable economic values?                                    | Valuation             |
| How is capital invested?                                                    | Investment            |
| What are the actuarial projections?                                         | Actuarial             |
| What are the applicable risks?                                              | Risk                  |
| What financial resources are available, and how will obligations be funded? | Treasury              |
| How should financial effects be recognised?                                 | Accounting            |
| Where are authoritative financial transactions recorded?                    | Ledger Core           |

One authoritative financial ledger. One Treasury operational model. Exact monetary arithmetic. Continuous cash visibility. Continuous liquidity management. Configurable funding strategies. Complete historical traceability. Secure and recoverable Treasury operations.

The existing `vimbai_service_treasury` crate should be expanded rather than replaced.

Its ultimate purpose is to enable every individual, household, community, organisation, government and institution using Vimbai to understand its financial availability, anticipate funding requirements, manage liquidity and protect financial sustainability.

The architecture above is a proposed expansion grounded in the actual Treasury directory inventory and inspected source introductions. I have not completed the full source audit, read the entire Actuarial design or repository constitution, verified every adjacent crate contract, executed tests or modified repository files.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 099 reconciliation.** Fixed rate tables, model outputs, forecasts and placeholder compliance figures may not authorize settlement, trades or postings. See [xtask companion coverage](../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

**Batch 078 implementation handoff reconciliation.** Keep Treasury positions, independently posted actuals and scenario cash distinct. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Historical and static quotes are not qualified receipt valuation evidence; immutable quotes need explicit scope, direction, validity and authority. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns treasury observation, liquidity and payment authority boundary.

# Does not own

This file does not own payment execution, custody or adjacent owner decisions.

# Invariants

Observed pinned source `rust/crates/domains/treasury/src/lib.rs:37` (`pub mod treasury_reporting;`): Treasury root includes distinct cash, debt, risk and report modules in its current source layout.

Revision 56 source observation at 2187ba166dcc (blob c575e3f433c061643e4393bc3b14650c53cfd06f): Treasury separates management, FX, reporting, debt, risk and policy modules.

Proposed qualified behavior: Require independently qualified external and ledger receipts for posted/settled outcomes, while Treasury owns proposed plans and reconciled cash views.

Revision 37 source observation at 2187ba166dcc (blob c575e3f433c061643e4393bc3b14650c53cfd06f): Sovereign Treasury is a module in Treasury with accounts, debt and fiscal position services.

Proposed protected behavior: Retain account balances and debt evidence at authorized cuts; appropriations cannot be used as a substitute for Treasury's cleared cash evidence. No transfer authority implied.

Revision 28 source observation at 2187ba166dcc (blob c575e3f433c061643e4393bc3b14650c53cfd06f): The pinned Treasury module stores transfer and cash-position projections and publishes compatibility FX tables.
Proposed protected behavior: Treat observed cash, recognized cash, available cash and estimated liquidity as different cuts. Treasury prepares evidence and advice; no custody, bank transfer or execution is authorized. For owned-account transfers require independent observations of both legs and a separate verified Accounting receipt.

Reconciliation rule: Master design must preserve existing reported snapshot boundaries while proposed owner-local namespaces remain explicitly design-only; no local total implies an actual observed transfer or verified settlement.

# Integration

```text
authorized cash evidence, policy and exact values
   ↓
scoped treasury or accounting owner
   ↓
authorized financial consumer
```

# Scalability

No semantic limit is imposed on eligible accounts or amount precision. Apply explicit resource budgets.

# Determinism

Freeze input cuts and stable identity ordering, and retain exact values.

# Resource safety

Use Safe Rust with bounded native concurrency. Release staging work without deleting committed receipts.

# Errors

Distinguish refused, incomplete, invalid, conflict and unknown.

# Serialization

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Protected representation: Store currencies and per-source snapshots; converted presentation declares exact common valuation cut.

Version provider and source cuts, account and currency IDs, exact conversion basis, owner evidence and approved treatment independently.

# Testing

File-specific proposed acceptance (NotRun): Synthetic cash report R is source-backed, planned owner-specific evidence family E is not implemented; status view keeps R and E separate.

Proposed acceptance IDs LQX03, LQX06, LQX09, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PF07, PF08, PF09, PF10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TR01, TR03, TR04, TR05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Revision 28: transfer evidence and liquidity qualification

1. Freeze tenant, Book, two owned account identities, their currency and debit
   and credit directions. Bind independent provider observations and source
   revisions to one immutable transfer case. Ownership or matching numbers
   alone cannot qualify either leg. Treat a transfer between different
   entities as a separate economic flow under its own policy.
2. Observe and qualify debit, credit and itemized fees as separate facts.
   One-sided evidence remains unresolved. Require an approved directional FX
   rate and effective cut for a foreign leg. In the synthetic example,
   USD122 debited equals translated EUR100 at USD120 plus the separately
   evidenced USD2 fee; absent fee evidence leaves a difference open.
3. For bookkeeping, compare both expected account cuts, capacity constraints
   where applicable, closed-period fence and stable original operation key.
   Commit qualified effects and receipt together, or mark the operation
   unresolved if atomicity is unavailable. Neither this operation nor the
   reconciliation result requests a provider transfer.
4. On timeout recover by origin key and fixed digest. A committed result
   returns its original receipts. Mismatched content conflicts; unavailable
   evidence is Unknown. Quarantine a legacy partial record until both owner
   effects are resolved. Correct with a linked authorized new event, not a
   destructive rewrite or compensation based on an assumption.
5. Build liquidity at an approved complete cut. Count amounts by account and
   currency, identify restricted reserves and unsettled movements, and publish
   a converted group view only from approved rate evidence. Posted, observed,
   available and forecast values must remain visibly distinct. Require
   separate permission for publication and check disclosure at release.


## Revision 56 qualified Treasury position and debt handoff

Retain the legacy compatibility routes, including synthetic/default values, with their original immutable history. On a qualified route, fixed rates, local movement statuses and forecast values cannot be interpreted as verified money or settlement. Vimbai never holds or transfers funds.

### Inputs, promotion and readback

- CashObservation binds Book and tenant, owned external account/link version, currency, value date, observed time, balance class and exact amount to immutable issuer evidence. A PositionCut records each source cut/terminal receipt, coverage, approved restrictions and resulting amounts by currency. Do not sum different currencies without approved rate per pair, relevant as-of time and explicit rounding. Two amounts for the same claim (one provider feed, one ledger) are not double counted as two holdings.
- Calculate eligible available as verified source balance minus separately authorized, nonoverlapping holds and restrictions at the same cut. Retain overdraft or shortfall observation and no-authority state separately; do not clamp to zero without an explicit display policy. Forecast incoming cash stays outside this computation. An unknown cut or unsupported restriction basis can appear as an incomplete projection; never remove uncertainty to qualify a release.
- TransferCandidate binds two account scopes and original evidence IDs, debit and credit amounts/currencies, quoted FX with timestamps and separate fee evidence. Positive external leg evidence and verified Accounting instruction are separate. Do not construct a bank/payment instruction. Only a durable, independently authenticated Ledger receipt can advance a posting projection. Do not honor callback status as external settlement unless provider evidence is admitted by the Bank observation owner.
- A credit facility decision carries versioned terms and limit, consumed and held capacity, requested magnitude and an expected revision. Verify sign, currency, valid interval and scope, then use a single transactional fence against that revision for a local reservation. Example: limit USD 50, used USD 30. Two USD 15 proposals cannot both reserve. This is local authority, not funding. Duplicate identical command resolves to the same receipt, and a changing digest conflicts. A possible commit without reply is unknown until the original operation is resolved, not permission to make another effect.
- A debt or lease schedule cites immutable term revision, ordered calendar cut, currency, reset provenance, period-specific rate, day count and rounding policy. A new terms revision produces a successor from an effective date, with a trace to prior issued periods. Create independent schedule, obligation application and posting states. Example USD 110 observed loan payment: cash evidence alone is insufficient; require both a verified application of USD 100 to principal and USD 10 to interest, and the relevant Ledger receipt, before showing principal moved USD 300 to USD 200. Do not expense previously accrued interest again.

### Implementation boundary

Use exact Common values with versioned scale, typed status and reason. Use native Safe Rust, checked arithmetic, bounded source iteration and stable cursor scope. Hold no transaction locks across source/provider reads. Projection publication rechecks recipient and current access generation. Verify immutable source bytes, scope and coverage, conflict recovery and no-effect boundaries independently. The LQX fixtures are **NotRun**, not evidence that a Treasury or settlement provider has executed this design.


### Revision 77: Non-custodial transfer, balance and cash-position protocol

**Status:** implementation design; acceptance BT77-09–13, BT77-15–16 NotRun. Existing flat cash_management.rs and petty_cash.rs remain compatible entry points. Do not register a same-named directory root as a second module. Add explicit nested paths or switch roots atomically with unchanged public re-exports and scoped contract tests.

- Cash availability binds exact native currency, timestamp, provider/Book revision and availability basis. Avoid summing book and bank versions of the same account, and only translate for presentation with declared source/target/rate/cut/rounding proof. Treat same balance in different currencies as distinct native totals, not a scalar. Track approved restriction, reservation, probable inflow, external observation and posted ledger as separate states. Retain a canonical reservation identity so a hold already included in an input balance is not deducted again.
- An internal transfer records a permitted internal effect only. Use a positive exact amount, distinct scoped accounts, authority epoch, immutable material digest and stable operation ID. Reserve by compare-and-write on the relevant capacity budget; on conflict do not release another operation's hold. Commit both balance legs, reservation consumption and durable receipt atomically. If unsupported, leave capability unavailable rather than claiming partial state is complete. Pending replica work and approvals never become writer authority. Lost reply queries the original scope/ID; duplicate with equivalent input returns same receipt; changed material input returns conflict.
- Non-custodial means no instruction to a bank, holding, movement of customer money, or implied settlement. For externally observed movements, track one-sided proof as unmatched or in transit. Do not derive the missing counter-currency amount from a default rate. Qualified completed settlement links both authoritative scoped legs, required fee evidence and approvals. Ledger effects are separately evidenced by Accounting/Ledger owners.
- Physical petty cash: witness count and hierarchy by fund and currency. At USD 48 counted and USD 50 expected, keep USD 2 shortage open; approval of a voucher or intent to replenish is not disbursement, replenishment receipt, or permitted journal change. Historical counts and receipts stay immutable.

## Rev157: Treasury file-level implementation readiness

The pinned map contains 762 Rust paths. This overlay adds the remaining 642 colocated contracts and preserves original source and design content. [Acceptance and compatibility](TREASURY-ACCEPTANCE-157.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
