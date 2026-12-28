**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Risk Management Infrastructure

### RISK-DESIGN.md

Proposed crate: `rust/crates/domains/risk/` Architecture layer: Business domain Proposed package: `vimbai_risk` Target design readiness: D4 Implementation language: Safe Rust

### 1\. Executive purpose

The Risk domain shall become Vimbai's universal infrastructure for identifying, assessing, measuring, monitoring, controlling, mitigating and reporting risks across financial and non-financial activities.

It shall support individuals, households, communities, sole traders, companies, multinational corporations, financial institutions, insurance companies, pension funds, foundations, governments and international organisations.

Risk management shall operate continuously rather than being restricted to monthly, quarterly or annual assessment periods.

The crate shall support:

* Financial and non-financial risks.

* Quantitative and qualitative risk assessments.

* Enterprise risk management.

* Credit, market, liquidity and operational risks.

* Actuarial-informed risk assessments.

* Systemic and interconnected risks.

* Emerging risks and early-warning indicators.

* Risk appetite, tolerance, limits and capacity.

* Stress testing and scenario analysis.

* Risk mitigation and treatment.

* Continuous monitoring and historical reconstruction.

* Explainable risk intelligence without requiring AI.

* Offline-first, sovereign, self-hosted and federated operation.

Risk shall manage the complete risk lifecycle without becoming another Ledger Core, Accounting, Treasury, Actuarial, Statistics, Security, Compliance or Investment implementation.

### 2\. Actual repository verification

I accessed the Vimbai repository through the Mukandara Repository Manager.

| Property                                   | Verified result                          |
| ------------------------------------------ | ---------------------------------------- |
| Repository                                 | Benwellonedge28/Vimbai                   |
| Inspected commit                           | b350bb366a14547c743e6f13b1bedc31b8998d5f |
| Requested directory                        | rust/crates/domains/risk/                |
| Directory lookup                           | Directory not found                      |
| Complete rust/crates/ enumeration          | Successful                               |
| Existing risk-related calculations         | Present                                  |
| Existing risk-related domain functionality | Present                                  |
| Actuarial design document                  | Present                                  |
| Statistics design document                 | Present                                  |

Unlike Treasury, there is currently no dedicated `domains/risk/` crate at the inspected commit.

However, Vimbai already contains risk functionality distributed across several existing crates. The correct approach is to consolidate domain-level risk management while preserving and reusing existing calculation engines.

[View the inspected repository snapshot](https://github.com/Benwellonedge28/Vimbai/tree/b350bb366a14547c743e6f13b1bedc31b8998d5f/rust/crates)

### 2.1 Verified existing risk calculation structure

```text
rust/crates/calculations/market_risk/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── credit.rs
    ├── distress.rs
    ├── fraud.rs
    ├── operational.rs
    ├── options.rs
    ├── regulatory.rs
    ├── var.rs
    └── tests.rs
```

### 2.2 Other verified risk-related files

```text
rust/crates/
├── calculations/
│   ├── capital_valuation/
│   │   └── src/
│   │       └── risk_return.rs
│   ├── tax/
│   │   └── src/
│   │       └── risk.rs
│   ├── tax_reporting/
│   │   └── src/
│   │       └── risk.rs
│   └── treasury_fx/
│       └── src/
│           ├── credit_derivatives.rs
│           ├── derivatives.rs
│           ├── liquidity.rs
│           ├── hedging_analytics.rs
│           ├── fx_hedging.rs
│           ├── options.rs
│           └── analytics.rs
├── common/
│   ├── actuarial/
│   │   └── ACTUARIAL-DESIGN.md
│   └── statistics/
│       └── STATISTICS-DESIGN.md
└── domains/
    ├── compliance/
    │   └── src/
    │       ├── risks.rs
    │       ├── regulation.rs
    │       ├── privacy.rs
    │       └── sox.rs
    ├── security/
    │   └── src/
    │       └── zero_trust.rs
    └── treasury/
        └── src/
            └── treasury_risk.rs
```

These existing implementations must be considered authoritative migration inputs. They must not simply be recreated inside the new Risk domain.

### 2.3 Verified existing calculation package

The existing calculation package is named `vimbai_market_risk`.

Its manifest contains:

```toml
[package]
name = "vimbai_market_risk"
version = "0.1.0"
edition = "2021"
description = "Vimbai market and credit risk: option pricing, VaR, credit rating and ECL, fraud risk, distress prediction, regulatory ratios. Safe Rust only."
license = "Proprietary"

[dependencies]
vimbai_common = { path = "../../common" }
indexmap = { version = "2.7.1", features = ["serde"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

Its `lib.rs` explicitly establishes that the calculation crate is stateless, without database or clock dependencies.

This separation should be preserved.

### 2.4 Verified implementation weaknesses

I inspected the manifest and introductory source portions of the existing risk-related implementations.

| Existing file                        | Verified behaviour                                                      | Required improvement                                             |
| ------------------------------------ | ----------------------------------------------------------------------- | ---------------------------------------------------------------- |
| market_risk/src/credit.rs            | PD, LGD, EAD, expected loss and credit ratings; monetary inputs use f64 | Exact monetary inputs and validated credit models                |
| market_risk/src/distress.rs          | Altman-style Z-score                                                    | Model applicability, versioning and alternative distress models  |
| market_risk/src/fraud.rs             | Weighted fraud triangle assessment                                      | Configurable assessment models and evidence-based interpretation |
| market_risk/src/operational.rs       | VaR estimated as largest loss multiplied by 2.5                         | Properly validated operational loss models                       |
| market_risk/src/operational.rs       | Regulatory capital derived using a fixed multiplier                     | Applicable regulatory methodology                                |
| market_risk/src/operational.rs       | Red KRI threshold is not consulted                                      | Complete threshold evaluation                                    |
| market_risk/src/options.rs           | Unknown option types are treated as puts                                | Strict instrument validation                                     |
| market_risk/src/regulatory.rs        | Regulatory capital and liquidity ratios                                 | Versioned jurisdiction-specific requirements                     |
| market_risk/src/var.rs               | Weighted volatility with diversification discount                       | Validated covariance and portfolio loss models                   |
| compliance/src/risks.rs              | Persistent Book-scoped risk register                                    | Consolidate into the authoritative Risk domain                   |
| compliance/src/risks.rs              | Fixed likelihood-impact scoring thresholds                              | Configurable assessment scales                                   |
| treasury/src/treasury_risk.rs        | Five exposure types and four shock types                                | Extensible risk classifications                                  |
| treasury/src/treasury_risk.rs        | Three fixed confidence levels and z-scores                              | Configurable statistical confidence levels                       |
| capital_valuation/src/risk_return.rs | Portfolio risk uses a fixed 0.8 multiplier                              | Actual covariance-based portfolio risk                           |
| capital_valuation/src/risk_return.rs | Efficient frontier contains four hardcoded points                       | Genuine constrained portfolio optimisation                       |
| capital_valuation/src/risk_return.rs | Information ratio uses a constant denominator of 0.1                    | Actual tracking-error calculation                                |

These findings demonstrate why the Risk domain must be accompanied by improvements to the existing mathematical foundations.

Creating a new domain alone will not correct inaccurate calculations.

### 3\. Architectural separation

Conceptual architectural collaboration, not direct domain-to-domain Rust dependencies.

Vimbai shall distinguish four fundamental layers.

| Layer                     | Responsibility                                                    |
| ------------------------- | ----------------------------------------------------------------- |
| Common foundations        | Reusable mathematical and financial primitives                    |
| Calculation crates        | Stateless specialised calculations                                |
| Risk domain               | Persistent risk lifecycle, assessments, governance and monitoring |
| Application orchestration | Authorised cross-domain workflows                                 |

The Risk domain shall not absorb the existing `vimbai_market_risk` calculation crate.

Instead, it shall consume validated calculations and manage their operational meaning.

### 4\. Authoritative domain boundaries

The following represents the target ownership architecture, including components previously proposed but not necessarily implemented.

| Component                | Authoritative responsibility                                                                  |
| ------------------------ | --------------------------------------------------------------------------------------------- |
| Risk                     | Risk register, assessment lifecycle, appetite, exposure aggregation, treatment and monitoring |
| Statistics               | Probability, distributions, inference, correlation, simulation and forecasting mathematics    |
| Actuarial                | Mortality, longevity, morbidity, insurance and pension mathematics                            |
| Financial Mathematics    | Financial mathematical methods                                                                |
| Market Risk calculations | Specialised financial risk calculations                                                       |
| Valuation                | Economic and financial valuation                                                              |
| Market Data              | Market observations and historical prices                                                     |
| Financial Instruments    | Instrument definitions                                                                        |
| Contracts                | Contractual rights and obligations                                                            |
| Economic Events          | Canonical economic events                                                                     |
| Treasury                 | Cash, liquidity, funding and treasury operations                                              |
| Investment               | Portfolio management and investment operations                                                |
| Assets                   | Asset lifecycle and measurements                                                              |
| Liabilities              | Obligations and liability measurements                                                        |
| Ownership                | Legal and beneficial ownership                                                                |
| Equity                   | Equity capital and reserves                                                                   |
| Accounting               | Financial recognition, classification and statements                                          |
| Ledger Core              | Authoritative financial transactions and balances                                             |
| Security                 | Security policy, access control and enforcement                                               |
| Compliance               | Regulatory obligations and compliance determination                                           |
| Audit                    | Independent assurance and audit findings                                                      |
| Intelligence             | Cross-domain reasoning and insights                                                           |
| Database                 | Persistence and transaction guarantees                                                        |
| Synchronisation          | Replication and distributed coordination                                                      |
| Organisation             | Organisational identities and relationships                                                   |

Risk shall consume authoritative information from these components through approved interfaces and application orchestration.

It shall not create competing authoritative records.

### 5\. Comprehensive expanded directory structure

The following is the proposed target structure. It expands the risk capabilities currently distributed across Compliance, Treasury and the calculation crates.

```text
rust/crates/domains/risk/
├── Cargo.toml
├── README.md
├── RISK-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── identifiers.rs
│   │   ├── risk_scope.rs
│   │   ├── risk_context.rs
│   │   ├── risk_subject.rs
│   │   ├── risk_object.rs
│   │   ├── risk_reference.rs
│   │   ├── risk_state.rs
│   │   ├── risk_value.rs
│   │   ├── invariants.rs
│   │   └── errors.rs
│   │
│   ├── taxonomy/
│   │   ├── mod.rs
│   │   ├── risk_taxonomy.rs
│   │   ├── risk_category.rs
│   │   ├── risk_subcategory.rs
│   │   ├── risk_classification.rs
│   │   ├── risk_hierarchy.rs
│   │   ├── risk_dimension.rs
│   │   ├── taxonomy_version.rs
│   │   └── custom_category.rs
│   │
│   ├── register/
│   │   ├── mod.rs
│   │   ├── risk_register.rs
│   │   ├── risk_record.rs
│   │   ├── risk_creation.rs
│   │   ├── risk_revision.rs
│   │   ├── risk_assignment.rs
│   │   ├── risk_owner.rs
│   │   ├── risk_relationship.rs
│   │   ├── risk_history.rs
│   │   ├── risk_closure.rs
│   │   └── register_reconciliation.rs
│   │
│   ├── identification/
│   │   ├── mod.rs
│   │   ├── risk_identification.rs
│   │   ├── risk_source.rs
│   │   ├── risk_cause.rs
│   │   ├── risk_event.rs
│   │   ├── risk_consequence.rs
│   │   ├── emerging_risk.rs
│   │   ├── latent_risk.rs
│   │   ├── risk_dependency.rs
│   │   ├── risk_signal.rs
│   │   └── identification_evidence.rs
│   │
│   ├── assessment/
│   │   ├── mod.rs
│   │   ├── assessment_request.rs
│   │   ├── assessment_context.rs
│   │   ├── assessment_method.rs
│   │   ├── assessment_version.rs
│   │   │
│   │   ├── qualitative/
│   │   │   ├── mod.rs
│   │   │   ├── likelihood_scale.rs
│   │   │   ├── impact_scale.rs
│   │   │   ├── severity_scale.rs
│   │   │   ├── risk_matrix.rs
│   │   │   ├── expert_assessment.rs
│   │   │   └── qualitative_result.rs
│   │   │
│   │   ├── quantitative/
│   │   │   ├── mod.rs
│   │   │   ├── probability_inputs.rs
│   │   │   ├── loss_inputs.rs
│   │   │   ├── frequency_inputs.rs
│   │   │   ├── severity_inputs.rs
│   │   │   ├── expected_loss_result.rs
│   │   │   ├── unexpected_loss_result.rs
│   │   │   ├── uncertainty_result.rs
│   │   │   └── quantitative_result.rs
│   │   │
│   │   ├── dimensions/
│   │   │   ├── mod.rs
│   │   │   ├── financial_impact.rs
│   │   │   ├── operational_impact.rs
│   │   │   ├── legal_impact.rs
│   │   │   ├── reputational_impact.rs
│   │   │   ├── environmental_impact.rs
│   │   │   ├── human_impact.rs
│   │   │   ├── velocity.rs
│   │   │   ├── persistence.rs
│   │   │   └── detectability.rs
│   │   │
│   │   └── results/
│   │       ├── mod.rs
│   │       ├── inherent_risk.rs
│   │       ├── residual_risk.rs
│   │       ├── target_risk.rs
│   │       ├── current_risk.rs
│   │       ├── assessment_result.rs
│   │       ├── assessment_confidence.rs
│   │       └── assessment_comparison.rs
│   │
│   ├── appetite/
│   │   ├── mod.rs
│   │   ├── risk_appetite.rs
│   │   ├── risk_capacity.rs
│   │   ├── risk_tolerance.rs
│   │   ├── risk_budget.rs
│   │   ├── appetite_statement.rs
│   │   ├── appetite_allocation.rs
│   │   ├── appetite_utilization.rs
│   │   ├── appetite_version.rs
│   │   └── appetite_review.rs
│   │
│   ├── limits/
│   │   ├── mod.rs
│   │   ├── risk_limit.rs
│   │   ├── limit_scope.rs
│   │   ├── limit_hierarchy.rs
│   │   ├── limit_measure.rs
│   │   ├── limit_utilization.rs
│   │   ├── limit_precondition.rs
│   │   ├── limit_reservation.rs
│   │   ├── limit_breach.rs
│   │   ├── limit_exception.rs
│   │   └── limit_history.rs
│   │
│   ├── exposure/
│   │   ├── mod.rs
│   │   ├── exposure_record.rs
│   │   ├── exposure_source.rs
│   │   ├── exposure_reference.rs
│   │   ├── exposure_measure.rs
│   │   ├── gross_exposure.rs
│   │   ├── net_exposure.rs
│   │   ├── contingent_exposure.rs
│   │   ├── potential_exposure.rs
│   │   ├── off_balance_sheet_exposure.rs
│   │   ├── exposure_snapshot.rs
│   │   ├── exposure_aggregation.rs
│   │   └── exposure_reconciliation.rs
│   │
│   ├── financial/
│   │   ├── mod.rs
│   │   │
│   │   ├── credit/
│   │   │   ├── mod.rs
│   │   │   ├── borrower_reference.rs
│   │   │   ├── credit_exposure.rs
│   │   │   ├── credit_assessment.rs
│   │   │   ├── credit_rating.rs
│   │   │   ├── rating_scale.rs
│   │   │   ├── rating_migration.rs
│   │   │   ├── default_definition.rs
│   │   │   ├── default_probability_result.rs
│   │   │   ├── loss_given_default_result.rs
│   │   │   ├── exposure_at_default_result.rs
│   │   │   ├── expected_credit_loss_result.rs
│   │   │   ├── credit_deterioration.rs
│   │   │   ├── significant_credit_risk_increase.rs
│   │   │   ├── collateral_reference.rs
│   │   │   ├── guarantee_reference.rs
│   │   │   ├── credit_concentration.rs
│   │   │   ├── credit_limit.rs
│   │   │   ├── credit_watchlist.rs
│   │   │   └── credit_monitoring.rs
│   │   │
│   │   ├── market/
│   │   │   ├── mod.rs
│   │   │   ├── market_exposure.rs
│   │   │   ├── market_factor.rs
│   │   │   ├── equity_risk.rs
│   │   │   ├── commodity_risk.rs
│   │   │   ├── currency_risk.rs
│   │   │   ├── interest_rate_risk.rs
│   │   │   ├── credit_spread_risk.rs
│   │   │   ├── volatility_risk.rs
│   │   │   ├── basis_risk.rs
│   │   │   ├── inflation_risk.rs
│   │   │   ├── sensitivity_result.rs
│   │   │   ├── value_at_risk_result.rs
│   │   │   ├── expected_shortfall_result.rs
│   │   │   ├── drawdown_result.rs
│   │   │   └── market_risk_monitoring.rs
│   │   │
│   │   ├── liquidity/
│   │   │   ├── mod.rs
│   │   │   ├── treasury_position_reference.rs
│   │   │   ├── funding_liquidity_risk.rs
│   │   │   ├── market_liquidity_risk.rs
│   │   │   ├── liquidity_gap_reference.rs
│   │   │   ├── liquidity_buffer_reference.rs
│   │   │   ├── liquidity_coverage_result.rs
│   │   │   ├── stable_funding_result.rs
│   │   │   ├── survival_horizon_reference.rs
│   │   │   └── liquidity_risk_monitoring.rs
│   │   │
│   │   ├── counterparty/
│   │   │   ├── mod.rs
│   │   │   ├── counterparty_reference.rs
│   │   │   ├── counterparty_exposure.rs
│   │   │   ├── current_exposure.rs
│   │   │   ├── potential_future_exposure.rs
│   │   │   ├── wrong_way_risk.rs
│   │   │   ├── netting_agreement_reference.rs
│   │   │   ├── collateral_effect_reference.rs
│   │   │   ├── counterparty_limit.rs
│   │   │   └── counterparty_monitoring.rs
│   │   │
│   │   ├── funding/
│   │   │   ├── mod.rs
│   │   │   ├── funding_reference.rs
│   │   │   ├── refinancing_risk.rs
│   │   │   ├── maturity_concentration.rs
│   │   │   ├── funding_concentration.rs
│   │   │   ├── funding_cost_risk.rs
│   │   │   └── funding_risk_monitoring.rs
│   │   │
│   │   ├── investment/
│   │   │   ├── mod.rs
│   │   │   ├── portfolio_reference.rs
│   │   │   ├── portfolio_exposure.rs
│   │   │   ├── concentration_risk.rs
│   │   │   ├── diversification_result.rs
│   │   │   ├── systematic_risk.rs
│   │   │   ├── idiosyncratic_risk.rs
│   │   │   ├── downside_risk_result.rs
│   │   │   ├── tracking_error_result.rs
│   │   │   ├── risk_adjusted_return_reference.rs
│   │   │   └── investment_risk_monitoring.rs
│   │   │
│   │   ├── settlement/
│   │   │   ├── mod.rs
│   │   │   ├── settlement_reference.rs
│   │   │   ├── settlement_exposure.rs
│   │   │   ├── delivery_risk.rs
│   │   │   ├── payment_failure_risk.rs
│   │   │   └── settlement_risk_monitoring.rs
│   │   │
│   │   └── solvency/
│   │       ├── mod.rs
│   │       ├── solvency_assessment.rs
│   │       ├── capital_adequacy_result.rs
│   │       ├── leverage_result.rs
│   │       ├── financial_distress_result.rs
│   │       ├── going_concern_indicators.rs
│   │       └── solvency_monitoring.rs
│   │
│   ├── actuarial/
│   │   ├── mod.rs
│   │   ├── actuarial_model_reference.rs
│   │   ├── actuarial_assumption_reference.rs
│   │   ├── mortality_risk.rs
│   │   ├── longevity_risk.rs
│   │   ├── morbidity_risk.rs
│   │   ├── disability_risk.rs
│   │   ├── lapse_risk.rs
│   │   ├── demographic_risk.rs
│   │   ├── assumption_risk.rs
│   │   ├── actuarial_uncertainty.rs
│   │   │
│   │   ├── insurance/
│   │   │   ├── mod.rs
│   │   │   ├── underwriting_risk.rs
│   │   │   ├── premium_risk.rs
│   │   │   ├── claims_risk.rs
│   │   │   ├── reserve_risk.rs
│   │   │   ├── catastrophe_risk.rs
│   │   │   ├── reinsurance_risk.rs
│   │   │   └── insurance_risk_monitoring.rs
│   │   │
│   │   └── pensions/
│   │       ├── mod.rs
│   │       ├── pension_funding_risk.rs
│   │       ├── benefit_payment_risk.rs
│   │       ├── contribution_risk.rs
│   │       ├── sponsor_risk.rs
│   │       ├── demographic_exposure.rs
│   │       └── pension_risk_monitoring.rs
│   │
│   ├── operational/
│   │   ├── mod.rs
│   │   ├── operational_risk.rs
│   │   ├── process_risk.rs
│   │   ├── people_risk.rs
│   │   ├── systems_risk.rs
│   │   ├── execution_risk.rs
│   │   ├── transaction_processing_risk.rs
│   │   ├── business_disruption_risk.rs
│   │   ├── human_error_risk.rs
│   │   ├── control_failure_risk.rs
│   │   ├── operational_loss_reference.rs
│   │   └── operational_risk_monitoring.rs
│   │
│   ├── fraud/
│   │   ├── mod.rs
│   │   ├── fraud_risk_assessment.rs
│   │   ├── fraud_indicator.rs
│   │   ├── fraud_triangle_inputs.rs
│   │   ├── internal_fraud_risk.rs
│   │   ├── external_fraud_risk.rs
│   │   ├── financial_reporting_fraud_risk.rs
│   │   ├── asset_misappropriation_risk.rs
│   │   ├── corruption_risk.rs
│   │   ├── collusion_risk.rs
│   │   ├── anomaly_reference.rs
│   │   ├── investigation_reference.rs
│   │   └── fraud_risk_monitoring.rs
│   │
│   ├── technology/
│   │   ├── mod.rs
│   │   ├── technology_risk.rs
│   │   ├── infrastructure_risk.rs
│   │   ├── software_risk.rs
│   │   ├── dependency_risk.rs
│   │   ├── availability_risk.rs
│   │   ├── data_integrity_risk.rs
│   │   ├── data_loss_risk.rs
│   │   ├── obsolescence_risk.rs
│   │   ├── migration_risk.rs
│   │   └── technology_risk_monitoring.rs
│   │
│   ├── cyber/
│   │   ├── mod.rs
│   │   ├── security_evidence_reference.rs
│   │   ├── cyber_risk_assessment.rs
│   │   ├── threat_exposure.rs
│   │   ├── vulnerability_reference.rs
│   │   ├── confidentiality_risk.rs
│   │   ├── integrity_risk.rs
│   │   ├── availability_risk.rs
│   │   ├── identity_risk.rs
│   │   ├── incident_reference.rs
│   │   └── cyber_risk_monitoring.rs
│   │
│   ├── privacy/
│   │   ├── mod.rs
│   │   ├── privacy_risk_assessment.rs
│   │   ├── data_processing_reference.rs
│   │   ├── personal_data_exposure.rs
│   │   ├── unauthorized_disclosure_risk.rs
│   │   ├── retention_risk.rs
│   │   └── privacy_risk_monitoring.rs
│   │
│   ├── legal/
│   │   ├── mod.rs
│   │   ├── legal_risk.rs
│   │   ├── contractual_risk.rs
│   │   ├── litigation_risk.rs
│   │   ├── enforceability_risk.rs
│   │   ├── jurisdiction_risk.rs
│   │   └── legal_risk_monitoring.rs
│   │
│   ├── regulatory/
│   │   ├── mod.rs
│   │   ├── regulatory_risk.rs
│   │   ├── compliance_requirement_reference.rs
│   │   ├── regulatory_change_risk.rs
│   │   ├── noncompliance_exposure.rs
│   │   ├── capital_requirement_reference.rs
│   │   ├── regulatory_ratio_result.rs
│   │   └── regulatory_risk_monitoring.rs
│   │
│   ├── tax/
│   │   ├── mod.rs
│   │   ├── tax_risk_assessment.rs
│   │   ├── tax_obligation_reference.rs
│   │   ├── tax_uncertainty.rs
│   │   ├── filing_risk.rs
│   │   ├── payment_risk.rs
│   │   ├── transfer_pricing_risk.rs
│   │   └── tax_risk_monitoring.rs
│   │
│   ├── strategic/
│   │   ├── mod.rs
│   │   ├── strategic_risk.rs
│   │   ├── business_model_risk.rs
│   │   ├── competitive_risk.rs
│   │   ├── expansion_risk.rs
│   │   ├── innovation_risk.rs
│   │   ├── succession_risk.rs
│   │   ├── governance_risk.rs
│   │   ├── reputation_risk.rs
│   │   └── strategic_risk_monitoring.rs
│   │
│   ├── third_party/
│   │   ├── mod.rs
│   │   ├── third_party_reference.rs
│   │   ├── supplier_risk.rs
│   │   ├── outsourcing_risk.rs
│   │   ├── service_provider_risk.rs
│   │   ├── supply_chain_risk.rs
│   │   ├── dependency_concentration.rs
│   │   ├── fourth_party_risk.rs
│   │   └── third_party_monitoring.rs
│   │
│   ├── project/
│   │   ├── mod.rs
│   │   ├── project_reference.rs
│   │   ├── project_risk.rs
│   │   ├── cost_overrun_risk.rs
│   │   ├── schedule_risk.rs
│   │   ├── resource_risk.rs
│   │   ├── delivery_risk.rs
│   │   └── project_risk_monitoring.rs
│   │
│   ├── environmental/
│   │   ├── mod.rs
│   │   ├── environmental_risk.rs
│   │   ├── physical_climate_risk.rs
│   │   ├── transition_risk.rs
│   │   ├── natural_disaster_risk.rs
│   │   ├── resource_scarcity_risk.rs
│   │   ├── pollution_risk.rs
│   │   └── environmental_risk_monitoring.rs
│   │
│   ├── social/
│   │   ├── mod.rs
│   │   ├── social_risk.rs
│   │   ├── workforce_risk.rs
│   │   ├── health_and_safety_risk.rs
│   │   ├── community_impact_risk.rs
│   │   ├── human_rights_risk.rs
│   │   └── social_risk_monitoring.rs
│   │
│   ├── sovereign/
│   │   ├── mod.rs
│   │   ├── sovereign_risk.rs
│   │   ├── sovereign_credit_risk.rs
│   │   ├── public_debt_risk.rs
│   │   ├── fiscal_risk.rs
│   │   ├── currency_crisis_risk.rs
│   │   ├── political_risk.rs
│   │   ├── country_risk.rs
│   │   ├── public_service_disruption_risk.rs
│   │   ├── contingent_public_liability_risk.rs
│   │   ├── demographic_fiscal_risk.rs
│   │   └── sovereign_risk_monitoring.rs
│   │
│   ├── systemic/
│   │   ├── mod.rs
│   │   ├── systemic_risk.rs
│   │   ├── risk_network.rs
│   │   ├── interconnected_exposure.rs
│   │   ├── contagion_scenario.rs
│   │   ├── cascading_failure.rs
│   │   ├── common_dependency.rs
│   │   ├── systemic_concentration.rs
│   │   └── systemic_risk_monitoring.rs
│   │
│   ├── model_risk/
│   │   ├── mod.rs
│   │   ├── model_reference.rs
│   │   ├── model_inventory.rs
│   │   ├── model_applicability.rs
│   │   ├── model_assumptions.rs
│   │   ├── model_limitations.rs
│   │   ├── model_validation.rs
│   │   ├── independent_validation.rs
│   │   ├── model_uncertainty.rs
│   │   ├── model_drift.rs
│   │   ├── model_override.rs
│   │   ├── model_approval.rs
│   │   └── model_retirement.rs
│   │
│   ├── concentration/
│   │   ├── mod.rs
│   │   ├── concentration_assessment.rs
│   │   ├── counterparty_concentration.rs
│   │   ├── geographic_concentration.rs
│   │   ├── industry_concentration.rs
│   │   ├── currency_concentration.rs
│   │   ├── asset_concentration.rs
│   │   ├── funding_concentration.rs
│   │   ├── dependency_concentration.rs
│   │   └── concentration_result.rs
│   │
│   ├── aggregation/
│   │   ├── mod.rs
│   │   ├── aggregation_request.rs
│   │   ├── aggregation_scope.rs
│   │   ├── aggregation_basis.rs
│   │   ├── exposure_deduplication.rs
│   │   ├── risk_dependency_reference.rs
│   │   ├── correlation_reference.rs
│   │   ├── diversification_reference.rs
│   │   ├── portfolio_risk_result.rs
│   │   ├── enterprise_risk_result.rs
│   │   ├── group_risk_result.rs
│   │   └── aggregation_reconciliation.rs
│   │
│   ├── scenarios/
│   │   ├── mod.rs
│   │   ├── scenario_definition.rs
│   │   ├── scenario_version.rs
│   │   ├── scenario_assumptions.rs
│   │   ├── baseline_scenario.rs
│   │   ├── optimistic_scenario.rs
│   │   ├── adverse_scenario.rs
│   │   ├── severe_scenario.rs
│   │   ├── historical_scenario.rs
│   │   ├── hypothetical_scenario.rs
│   │   ├── combined_scenario.rs
│   │   └── scenario_result.rs
│   │
│   ├── stress_testing/
│   │   ├── mod.rs
│   │   ├── stress_test_request.rs
│   │   ├── stress_test_scope.rs
│   │   ├── stress_factor.rs
│   │   ├── sensitivity_test.rs
│   │   ├── liquidity_stress.rs
│   │   ├── market_stress.rs
│   │   ├── credit_stress.rs
│   │   ├── operational_stress.rs
│   │   ├── actuarial_stress.rs
│   │   ├── climate_stress.rs
│   │   ├── systemic_stress.rs
│   │   ├── reverse_stress.rs
│   │   ├── stress_test_result.rs
│   │   └── stress_test_comparison.rs
│   │
│   ├── simulation/
│   │   ├── mod.rs
│   │   ├── simulation_request.rs
│   │   ├── simulation_model_reference.rs
│   │   ├── simulation_parameters.rs
│   │   ├── simulation_seed_reference.rs
│   │   ├── simulation_execution_reference.rs
│   │   ├── simulation_result.rs
│   │   ├── convergence_evidence.rs
│   │   └── simulation_reproducibility.rs
│   │
│   ├── controls/
│   │   ├── mod.rs
│   │   ├── control_reference.rs
│   │   ├── risk_control_mapping.rs
│   │   ├── preventive_control.rs
│   │   ├── detective_control.rs
│   │   ├── corrective_control.rs
│   │   ├── compensating_control.rs
│   │   ├── control_design_assessment.rs
│   │   ├── control_effectiveness.rs
│   │   ├── control_testing_reference.rs
│   │   ├── control_gap.rs
│   │   └── control_failure.rs
│   │
│   ├── treatment/
│   │   ├── mod.rs
│   │   ├── treatment_plan.rs
│   │   ├── treatment_option.rs
│   │   ├── risk_avoidance.rs
│   │   ├── risk_reduction.rs
│   │   ├── risk_transfer.rs
│   │   ├── risk_sharing.rs
│   │   ├── risk_acceptance.rs
│   │   ├── treatment_cost.rs
│   │   ├── treatment_benefit.rs
│   │   ├── treatment_priority.rs
│   │   ├── treatment_owner.rs
│   │   ├── treatment_deadline.rs
│   │   ├── treatment_progress.rs
│   │   └── treatment_effectiveness.rs
│   │
│   ├── incidents/
│   │   ├── mod.rs
│   │   ├── incident_reference.rs
│   │   ├── risk_materialization.rs
│   │   ├── near_miss.rs
│   │   ├── loss_event_reference.rs
│   │   ├── realized_loss_reference.rs
│   │   ├── recovery_reference.rs
│   │   ├── root_cause_reference.rs
│   │   └── post_incident_assessment.rs
│   │
│   ├── indicators/
│   │   ├── mod.rs
│   │   ├── key_risk_indicator.rs
│   │   ├── key_control_indicator.rs
│   │   ├── indicator_definition.rs
│   │   ├── indicator_observation.rs
│   │   ├── indicator_threshold.rs
│   │   ├── indicator_direction.rs
│   │   ├── indicator_trend.rs
│   │   ├── indicator_breach.rs
│   │   └── indicator_history.rs
│   │
│   ├── early_warning/
│   │   ├── mod.rs
│   │   ├── warning_rule.rs
│   │   ├── warning_signal.rs
│   │   ├── deterioration_detection.rs
│   │   ├── emerging_risk_detection.rs
│   │   ├── concentration_warning.rs
│   │   ├── exposure_warning.rs
│   │   ├── control_failure_warning.rs
│   │   ├── stale_assessment_warning.rs
│   │   └── warning_explanation.rs
│   │
│   ├── monitoring/
│   │   ├── mod.rs
│   │   ├── monitoring_plan.rs
│   │   ├── monitoring_scope.rs
│   │   ├── monitoring_schedule.rs
│   │   ├── risk_snapshot.rs
│   │   ├── risk_change.rs
│   │   ├── reassessment_trigger.rs
│   │   ├── escalation_requirement.rs
│   │   └── monitoring_history.rs
│   │
│   ├── governance/
│   │   ├── mod.rs
│   │   ├── governance_profile.rs
│   │   ├── risk_mandate.rs
│   │   ├── risk_owner_reference.rs
│   │   ├── committee_reference.rs
│   │   ├── responsibility_assignment.rs
│   │   ├── risk_acceptance_authority.rs
│   │   ├── approval_reference.rs
│   │   ├── exception_authority.rs
│   │   ├── independent_review.rs
│   │   └── governance_history.rs
│   │
│   ├── policies/
│   │   ├── mod.rs
│   │   ├── risk_policy.rs
│   │   ├── policy_scope.rs
│   │   ├── policy_version.rs
│   │   ├── policy_resolution.rs
│   │   ├── assessment_policy.rs
│   │   ├── monitoring_policy.rs
│   │   ├── treatment_policy.rs
│   │   ├── escalation_policy.rs
│   │   └── policy_evaluation.rs
│   │
│   ├── resilience/
│   │   ├── mod.rs
│   │   ├── resilience_assessment.rs
│   │   ├── critical_function_reference.rs
│   │   ├── business_impact_assessment.rs
│   │   ├── continuity_plan_reference.rs
│   │   ├── recovery_objective_reference.rs
│   │   ├── dependency_assessment.rs
│   │   ├── resilience_test_reference.rs
│   │   └── resilience_gap.rs
│   │
│   ├── capital/
│   │   ├── mod.rs
│   │   ├── economic_capital_result.rs
│   │   ├── regulatory_capital_result.rs
│   │   ├── risk_weighted_asset_result.rs
│   │   ├── capital_buffer_reference.rs
│   │   ├── capital_allocation_result.rs
│   │   ├── risk_adjusted_capital_return.rs
│   │   └── capital_adequacy_assessment.rs
│   │
│   ├── profiles/
│   │   ├── mod.rs
│   │   ├── risk_profile.rs
│   │   ├── personal.rs
│   │   ├── household.rs
│   │   ├── community.rs
│   │   ├── sole_trader.rs
│   │   ├── company.rs
│   │   ├── financial_institution.rs
│   │   ├── insurance.rs
│   │   ├── pension.rs
│   │   ├── foundation.rs
│   │   ├── government.rs
│   │   ├── international_organization.rs
│   │   └── custom_profile.rs
│   │
│   ├── group_risk/
│   │   ├── mod.rs
│   │   ├── risk_group.rs
│   │   ├── entity_reference.rs
│   │   ├── group_risk_appetite.rs
│   │   ├── group_exposure.rs
│   │   ├── intercompany_risk.rs
│   │   ├── group_concentration.rs
│   │   ├── federated_risk_snapshot.rs
│   │   └── group_risk_reconciliation.rs
│   │
│   ├── reporting/
│   │   ├── mod.rs
│   │   ├── report_request.rs
│   │   ├── report_scope.rs
│   │   ├── report_basis.rs
│   │   ├── risk_register_report.rs
│   │   ├── risk_profile_report.rs
│   │   ├── risk_heatmap.rs
│   │   ├── risk_appetite_report.rs
│   │   ├── risk_exposure_report.rs
│   │   ├── risk_limit_report.rs
│   │   ├── risk_treatment_report.rs
│   │   ├── stress_testing_report.rs
│   │   ├── capital_risk_report.rs
│   │   ├── emerging_risk_report.rs
│   │   ├── executive_risk_report.rs
│   │   ├── board_risk_report.rs
│   │   └── report_reconstruction.rs
│   │
│   ├── disclosures/
│   │   ├── mod.rs
│   │   ├── financial_risk_inputs.rs
│   │   ├── credit_risk_inputs.rs
│   │   ├── liquidity_risk_inputs.rs
│   │   ├── market_risk_inputs.rs
│   │   ├── concentration_inputs.rs
│   │   ├── sensitivity_inputs.rs
│   │   ├── actuarial_risk_inputs.rs
│   │   ├── sustainability_risk_inputs.rs
│   │   └── disclosure_provenance.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── state_machine.rs
│   │   ├── identification.rs
│   │   ├── assessment.rs
│   │   ├── evaluation.rs
│   │   ├── treatment.rs
│   │   ├── acceptance.rs
│   │   ├── monitoring.rs
│   │   ├── reassessment.rs
│   │   ├── escalation.rs
│   │   ├── closure.rs
│   │   └── reopening.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── risk_event.rs
│   │   ├── risk_identified.rs
│   │   ├── risk_assessed.rs
│   │   ├── risk_changed.rs
│   │   ├── risk_materialized.rs
│   │   ├── exposure_changed.rs
│   │   ├── limit_breached.rs
│   │   ├── control_failed.rs
│   │   ├── treatment_changed.rs
│   │   └── risk_closed.rs
│   │
│   ├── financial_effects/
│   │   ├── mod.rs
│   │   ├── financial_effect_candidate.rs
│   │   ├── expected_loss_reference.rs
│   │   ├── impairment_indicator.rs
│   │   ├── provision_indicator.rs
│   │   ├── realized_loss_reference.rs
│   │   └── accounting_review_request.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_time.rs
│   │   ├── recorded_time.rs
│   │   ├── observation_time.rs
│   │   ├── assessment_time.rs
│   │   ├── risk_as_of.rs
│   │   ├── historical_reconstruction.rs
│   │   └── retrospective_correction.rs
│   │
│   ├── continuous_processing/
│   │   ├── mod.rs
│   │   ├── incremental_exposure.rs
│   │   ├── incremental_assessment.rs
│   │   ├── incremental_aggregation.rs
│   │   ├── incremental_indicator.rs
│   │   ├── incremental_limit_evaluation.rs
│   │   ├── incremental_risk_profile.rs
│   │   ├── processing_watermark.rs
│   │   └── projection_recovery.rs
│   │
│   ├── queries/
│   │   ├── mod.rs
│   │   ├── risk_query.rs
│   │   ├── exposure_query.rs
│   │   ├── assessment_query.rs
│   │   ├── treatment_query.rs
│   │   ├── indicator_query.rs
│   │   ├── scenario_query.rs
│   │   ├── historical_query.rs
│   │   ├── filters.rs
│   │   └── pagination.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── risk_evidence.rs
│   │   ├── source_reference.rs
│   │   ├── assessment_evidence.rs
│   │   ├── model_evidence.rs
│   │   ├── control_evidence.rs
│   │   ├── treatment_evidence.rs
│   │   ├── approval_evidence.rs
│   │   ├── data_quality.rs
│   │   └── provenance.rs
│   │
│   ├── reconciliation/
│   │   ├── mod.rs
│   │   ├── risk_register_reconciliation.rs
│   │   ├── exposure_reconciliation.rs
│   │   ├── assessment_reconciliation.rs
│   │   ├── source_reference_reconciliation.rs
│   │   ├── ledger_reference_reconciliation.rs
│   │   ├── control_reference_reconciliation.rs
│   │   └── discrepancy_resolution.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── risk_repository.rs
│   │   ├── risk_calculation_provider.rs
│   │   ├── statistics_provider.rs
│   │   ├── actuarial_provider.rs
│   │   ├── financial_math_provider.rs
│   │   ├── valuation_provider.rs
│   │   ├── market_data_provider.rs
│   │   ├── financial_instrument_provider.rs
│   │   ├── contract_provider.rs
│   │   ├── treasury_provider.rs
│   │   ├── investment_provider.rs
│   │   ├── asset_provider.rs
│   │   ├── liability_provider.rs
│   │   ├── ownership_provider.rs
│   │   ├── accounting_provider.rs
│   │   ├── ledger_observation_provider.rs
│   │   ├── tax_provider.rs
│   │   ├── security_evidence_provider.rs
│   │   ├── compliance_evidence_provider.rs
│   │   ├── audit_evidence_provider.rs
│   │   ├── incident_provider.rs
│   │   ├── authorization_context.rs
│   │   └── transaction_context.rs
│   │
│   ├── consistency/
│   │   ├── mod.rs
│   │   ├── operation_identity.rs
│   │   ├── version_preconditions.rs
│   │   ├── assessment_preconditions.rs
│   │   ├── exposure_consistency.rs
│   │   ├── limit_consistency.rs
│   │   ├── idempotency_context.rs
│   │   ├── conflict_detection.rs
│   │   └── invariant_validation.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── cached_risk_profile.rs
│   │   ├── cached_risk_evidence.rs
│   │   ├── offline_assessment.rs
│   │   ├── offline_monitoring.rs
│   │   ├── provisional_risk_record.rs
│   │   ├── stale_observation.rs
│   │   ├── pending_review.rs
│   │   └── conflict_resolution_rules.rs
│   │
│   ├── migration/
│   │   ├── mod.rs
│   │   ├── legacy_compliance_risk_register.rs
│   │   ├── legacy_treasury_risk.rs
│   │   ├── legacy_credit_assessment.rs
│   │   ├── legacy_market_risk.rs
│   │   ├── legacy_operational_risk.rs
│   │   ├── legacy_fraud_assessment.rs
│   │   ├── legacy_regulatory_risk.rs
│   │   ├── legacy_tax_risk.rs
│   │   ├── legacy_risk_return.rs
│   │   ├── legacy_scoring_model.rs
│   │   ├── external_risk_import.rs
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
│   │   ├── assessment_verification.rs
│   │   ├── exposure_verification.rs
│   │   ├── aggregation_verification.rs
│   │   ├── model_result_verification.rs
│   │   ├── scenario_verification.rs
│   │   ├── limit_verification.rs
│   │   ├── historical_verification.rs
│   │   └── reproducibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── risk_diagnostics.rs
│       ├── model_diagnostics.rs
│       ├── data_quality_report.rs
│       ├── consistency_report.rs
│       └── processing_diagnostics.rs
│
├── tests/
│   ├── foundation/
│   ├── taxonomy/
│   ├── register/
│   ├── assessment/
│   ├── appetite/
│   ├── limits/
│   ├── exposure/
│   ├── credit/
│   ├── market/
│   ├── liquidity/
│   ├── counterparty/
│   ├── funding/
│   ├── investment/
│   ├── solvency/
│   ├── actuarial/
│   ├── operational/
│   ├── fraud/
│   ├── technology/
│   ├── cyber/
│   ├── privacy/
│   ├── legal/
│   ├── regulatory/
│   ├── tax/
│   ├── strategic/
│   ├── third_party/
│   ├── project/
│   ├── environmental/
│   ├── social/
│   ├── sovereign/
│   ├── systemic/
│   ├── model_risk/
│   ├── aggregation/
│   ├── concentration/
│   ├── scenarios/
│   ├── stress_testing/
│   ├── simulation/
│   ├── controls/
│   ├── treatment/
│   ├── indicators/
│   ├── early_warning/
│   ├── governance/
│   ├── capital/
│   ├── group_risk/
│   ├── reporting/
│   ├── statistics_integration/
│   ├── actuarial_integration/
│   ├── treasury_integration/
│   ├── investment_integration/
│   ├── security_integration/
│   ├── compliance_integration/
│   ├── accounting_conformance/
│   ├── ledger_integration/
│   ├── continuous_processing/
│   ├── temporal/
│   ├── concurrency/
│   ├── offline/
│   ├── recovery/
│   ├── migration/
│   ├── property_tests/
│   └── regression/
│
├── benches/
│   ├── risk_register.rs
│   ├── exposure_aggregation.rs
│   ├── portfolio_risk.rs
│   ├── risk_network.rs
│   ├── scenario_processing.rs
│   ├── incremental_assessment.rs
│   ├── group_risk.rs
│   ├── historical_queries.rs
│   └── risk_reporting.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── DOMAIN_BOUNDARIES.md
    ├── RISK_MODEL.md
    ├── RISK_TAXONOMY.md
    ├── RISK_REGISTER.md
    ├── RISK_ASSESSMENT.md
    ├── RISK_APPETITE.md
    ├── RISK_LIMITS.md
    ├── RISK_EXPOSURE.md
    ├── MONETARY_PRECISION.md
    ├── CREDIT_RISK.md
    ├── MARKET_RISK.md
    ├── LIQUIDITY_RISK.md
    ├── COUNTERPARTY_RISK.md
    ├── FUNDING_RISK.md
    ├── INVESTMENT_RISK.md
    ├── SETTLEMENT_RISK.md
    ├── SOLVENCY_RISK.md
    ├── ACTUARIAL_RISK.md
    ├── INSURANCE_RISK.md
    ├── PENSION_RISK.md
    ├── OPERATIONAL_RISK.md
    ├── FRAUD_RISK.md
    ├── TECHNOLOGY_RISK.md
    ├── CYBER_RISK.md
    ├── PRIVACY_RISK.md
    ├── LEGAL_RISK.md
    ├── REGULATORY_RISK.md
    ├── TAX_RISK.md
    ├── STRATEGIC_RISK.md
    ├── THIRD_PARTY_RISK.md
    ├── PROJECT_RISK.md
    ├── ENVIRONMENTAL_RISK.md
    ├── SOCIAL_RISK.md
    ├── SOVEREIGN_RISK.md
    ├── SYSTEMIC_RISK.md
    ├── MODEL_RISK.md
    ├── CONCENTRATION.md
    ├── RISK_AGGREGATION.md
    ├── SCENARIOS.md
    ├── STRESS_TESTING.md
    ├── SIMULATION.md
    ├── RISK_CONTROLS.md
    ├── RISK_TREATMENT.md
    ├── RISK_INDICATORS.md
    ├── EARLY_WARNING.md
    ├── RISK_GOVERNANCE.md
    ├── RESILIENCE.md
    ├── CAPITAL_ADEQUACY.md
    ├── GROUP_RISK.md
    ├── RISK_REPORTING.md
    ├── RISK_DISCLOSURES.md
    ├── STATISTICS_INTEGRATION.md
    ├── ACTUARIAL_INTEGRATION.md
    ├── TREASURY_INTEGRATION.md
    ├── INVESTMENT_INTEGRATION.md
    ├── SECURITY_INTEGRATION.md
    ├── COMPLIANCE_INTEGRATION.md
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

Every risk-category module shall specialise the shared risk lifecycle rather than create its own register, scoring engine, persistence engine or approval system.

Files containing similar concepts shall reuse canonical types and implementations. For example, concentration-specific modules provide exposure context, while `concentration/` owns common domain-level concentration assessment coordination.

### 6\. Universal risk model

Risk shall represent the effect of uncertainty on objectives.

A risk is not necessarily an existing loss, liability, expense, financial transaction or confirmed security incident.

### 6.1 Canonical risk record

| Attribute           | Responsibility                                   |
| ------------------- | ------------------------------------------------ |
| Risk ID             | Stable risk identity                             |
| Organisation ID     | Organisational scope                             |
| Book ID             | Applicable Book scope                            |
| Risk subject        | Entity, activity, resource or objective affected |
| Risk category       | Extensible classification                        |
| Risk source         | Origin of uncertainty                            |
| Risk cause          | Potential underlying cause                       |
| Risk event          | Potential occurrence                             |
| Consequence         | Potential outcome                                |
| Exposure references | Resources or activities exposed                  |
| Risk owner          | Responsible party reference                      |
| Inherent assessment | Risk before specified controls                   |
| Residual assessment | Risk after applicable controls                   |
| Target assessment   | Desired risk position                            |
| Applicable controls | Control references                               |
| Treatment plan      | Risk treatment requirements                      |
| Appetite reference  | Applicable risk appetite                         |
| Policy version      | Governing assessment policy                      |
| Evidence references | Supporting observations                          |
| Effective time      | Applicable economic or operational time          |
| Recorded time       | Time recorded by Vimbai                          |
| Record version      | Concurrency and revision control                 |

Risk records must preserve their relationship to the objectives they may affect.

### 7\. Risk lifecycle

Continuous risk lifecycle with reassessment as conditions change.

The existing Compliance risk register already supports identification, assessment, mitigation, monitoring and closure.

The expanded Risk domain shall preserve this functionality while adding explicit treatment, acceptance, escalation, materialisation and reopening semantics.

Risk closure shall not delete historical evidence.

### 8\. Extensible risk taxonomy

Risk categories shall not be restricted to a fixed enumeration of financial risks.

| Primary category | Examples                                 |
| ---------------- | ---------------------------------------- |
| Financial        | Credit, market, liquidity, solvency      |
| Operational      | Process failure, human error             |
| Actuarial        | Mortality, longevity, claims             |
| Technology       | Infrastructure and software failures     |
| Cybersecurity    | Confidentiality, integrity, availability |
| Privacy          | Personal information exposure            |
| Fraud            | Misappropriation and manipulation        |
| Legal            | Litigation and contractual uncertainty   |
| Regulatory       | Regulatory change and non-compliance     |
| Tax              | Tax uncertainty and filing exposure      |
| Strategic        | Business model and governance            |
| Third-party      | Supplier and outsourcing exposure        |
| Environmental    | Climate and natural disasters            |
| Social           | Workforce and community impact           |
| Sovereign        | Fiscal and public debt risks             |
| Systemic         | Contagion and cascading failures         |
| Model            | Incorrect assumptions or methodology     |
| Custom           | Organisation-specific risks              |

An individual risk may belong to multiple relevant classifications without being counted as multiple independent exposures.

### 9\. Qualitative risk assessment

The existing `compliance/src/risks.rs` calculates likelihood multiplied by impact using fixed thresholds.

This shall become a configurable assessment method, not a universal risk definition.

### Illustrative likelihood-impact risk matrix

Likelihood

### 3/5

Impact

### 4/5

Illustrative risk score

### 12/25

High

Uses the existing legacy scoring thresholds for illustration. Production scales must be configurable and versioned.

Risk matrices must support different assessment dimensions, scales, labels, weighting methods and evaluation policies.

Ordinal scores must not be misrepresented as actual probabilities or monetary loss estimates.

### 10\. Quantitative risk assessment

Quantitative assessments shall represent uncertainty using appropriate numerical models.

| Measurement         | Purpose                                             |
| ------------------- | --------------------------------------------------- |
| Probability         | Likelihood of a defined event                       |
| Expected loss       | Probability-weighted loss                           |
| Unexpected loss     | Variability beyond expected losses                  |
| Loss frequency      | Expected occurrence frequency                       |
| Loss severity       | Potential magnitude                                 |
| Value at Risk       | Loss quantile at a specified horizon and confidence |
| Expected Shortfall  | Average loss in the specified distribution tail     |
| Sensitivity         | Response to changes in risk factors                 |
| Confidence interval | Statistical estimation uncertainty                  |
| Prediction interval | Uncertainty in future observations                  |

Statistics and specialised calculation crates shall own the reusable mathematical implementations.

Risk owns assessment scope, applicability, assumptions, evidence and operational interpretation.

### 11\. Inherent, residual and target risk

Illustrative risk scores using a common assessment scale.

Inherent risk represents exposure before specified controls.

Residual risk represents exposure after considering the effectiveness of those controls.

Target risk represents the desired exposure following approved treatment.

Residual risk must not automatically be calculated by subtracting an arbitrary control percentage from an ordinal risk score.

### 12\. Risk appetite, tolerance and capacity

Risk shall distinguish the following concepts.

| Concept        | Meaning                                                           |
| -------------- | ----------------------------------------------------------------- |
| Risk capacity  | Maximum risk an entity can withstand under defined assumptions    |
| Risk appetite  | Amount and types of risk an entity is willing to pursue or retain |
| Risk tolerance | Permitted variation around specified objectives                   |
| Risk limit     | Operational boundary for a defined measurement                    |
| Risk budget    | Allocated risk capacity or exposure allowance                     |

Illustrative monetary risk exposure

### $720,000

Appetite

$600,000

Operational limit

$800,000

Capacity

$1,000,000

Above appetite, below operational limit

Risk limits shall be evaluated using applicable scope, measurement units, time horizon and policy version.

### 13\. Credit risk

The existing `market_risk/src/credit.rs` already provides credit ratings and expected-loss-related calculations.

The new Risk domain shall manage their lifecycle, evidence, applicability and monitoring.

### 13.1 Expected credit loss

A simplified single-period expected loss relationship is:

EL=PD\\times LGD\\times EAD

### Expected credit loss illustration

Exposure at default ($)

Probability of default

5%

Loss given default

40%

Illustrative expected loss

### $2,000.00

This simplified calculation is not a complete IFRS 9 impairment model.

Production credit risk assessments shall support borrower exposure, credit rating, default probabilities, recovery assumptions, collateral, guarantees, undrawn commitments, maturity, forward-looking scenarios and credit deterioration.

For accounting impairment, applicable discounted cash shortfalls, probability weighting and recognition requirements must be handled under Accounting and the approved calculation methodology.

Risk must not directly post impairment expenses.

### 14\. Market risk

Market risk shall assess exposure to changes in market prices and financial risk factors.

Supported factors include interest rates, exchange rates, equity prices, commodity prices, credit spreads, inflation, volatility and relevant market basis differences.

### 14.1 Value at Risk and Expected Shortfall

Conceptual loss distribution. Expected Shortfall measures the average loss in the specified tail, beyond the VaR quantile.

The existing weighted-volatility and fixed-diversification approximations must not be represented as universally valid portfolio VaR.

Validated methodologies may include historical simulation, parametric methods, Monte Carlo simulation and other appropriate models.

Confidence levels and holding periods must be explicit inputs rather than fixed choices.

### 15\. Investment risk

Investment retains authoritative portfolio holdings and investment decisions.

Risk evaluates the uncertainty associated with those holdings.

| Measurement          | Purpose                             |
| -------------------- | ----------------------------------- |
| Volatility           | Variability of returns              |
| Maximum drawdown     | Peak-to-trough loss                 |
| Beta                 | Sensitivity to a selected benchmark |
| Tracking error       | Variability of active returns       |
| Downside risk        | Adverse return variability          |
| Concentration        | Dependence on particular exposures  |
| Correlation          | Relationship between asset returns  |
| Risk-adjusted return | Return relative to defined risk     |

The existing `capital_valuation/src/risk_return.rs` requires particular attention.

Its hardcoded efficient frontier must be replaced by actual optimisation through the appropriate calculation foundation.

Conceptual efficient frontier, not a calculated investment recommendation.

Risk shall consume the optimisation result and evaluate it against applicable risk appetite and constraints.

### 16\. Liquidity and funding risk

Treasury shall remain authoritative for cash availability, funding facilities, debt servicing and liquidity planning.

Risk shall evaluate the uncertainty and potential adverse consequences associated with those positions.

Illustrative liquidity risk assessment consuming Treasury forecast results.

Risk shall identify buffer breaches, funding concentration, refinancing exposure, market liquidity deterioration and potential inability to meet obligations.

It shall not maintain another cash balance or cash forecast engine.

### 17\. Counterparty and settlement risk

Counterparty risk shall support exposure arising from the potential failure of another party to perform its obligations.

Risk shall consider current exposure, potential future exposure, collateral, guarantees, enforceable netting arrangements and counterparty creditworthiness.

Netting must not be applied solely because exposures have opposite signs.

The applicable legal and contractual conditions must be established through authoritative evidence.

Settlement risk shall consume settlement information without becoming a payment processor.

### 18\. Financial distress and solvency

The existing Altman-style distress calculation shall be retained as a versioned model where appropriate.

It must not be treated as a universal prediction of bankruptcy.

Risk shall support financial distress indicators, leverage exposure, capital adequacy, declining liquidity, deteriorating profitability, covenant breaches and going-concern indicators.

Model applicability must account for organisation type, jurisdiction, industry, available data and intended use.

Accounting and authorised professional judgement remain responsible for formal going-concern conclusions.

### 19\. Actuarial risk integration

I inspected the introduction of the actual `common/actuarial/ACTUARIAL-DESIGN.md` in the repository.

It establishes Actuarial as the proposed mathematical foundation for mortality, longevity, survival, insurance, pensions, demographic projections and uncertain future financial obligations.

Risk shall not duplicate this foundation.

| Actuarial owns              | Risk owns                                        |
| --------------------------- | ------------------------------------------------ |
| Mortality tables and models | Mortality exposure assessment                    |
| Survival mathematics        | Risk arising from uncertain survival             |
| Longevity projections       | Longevity risk monitoring                        |
| Claims distributions        | Claims exposure assessment                       |
| Pension projections         | Pension funding risk                             |
| Insurance mathematics       | Underwriting and insurance risk evaluation       |
| Demographic projections     | Demographic risk assessment                      |
| Actuarial simulations       | Operational interpretation of simulation results |
| Actuarial assumptions       | Assumption risk and model governance             |

### 19.1 Longevity risk

Hypothetical pension benefit projections under alternative longevity assumptions.

Actuarial calculates the projected benefit payments.

Liabilities measures the applicable financial obligations.

Treasury determines funding and liquidity requirements.

Investment manages supporting investment resources.

Risk evaluates exposure, appetite utilisation, uncertainty and treatment requirements.

### 19.2 Insurance risk

Insurance-related risk assessments shall cover underwriting uncertainty, claims frequency and severity, reserve uncertainty, catastrophe exposure, policy lapses, reinsurance counterparty exposure and concentration.

Risk shall not calculate insurance premiums independently of the actuarial foundation.

### 19.3 Pension risk

Pension risk shall cover longevity exposure, sponsor financial deterioration, contribution uncertainty, funding shortfalls, investment volatility and future benefit-payment exposure.

The Risk domain shall not become a pension administration engine.

### 20\. Statistics integration

The actual repository also contains `common/statistics/STATISTICS-DESIGN.md`.

Its inspected introduction establishes Statistics as the proposed common foundation for probability, inference, forecasting, sampling, regression, simulation and quantitative analysis.

| Statistical method        | Risk application               |
| ------------------------- | ------------------------------ |
| Probability distributions | Loss and exposure uncertainty  |
| Correlation               | Exposure dependencies          |
| Covariance                | Portfolio risk                 |
| Regression                | Risk-factor relationships      |
| Time-series analysis      | Risk trends                    |
| Monte Carlo               | Scenario distributions         |
| Bayesian methods          | Updating uncertain assessments |
| Extreme value methods     | Tail-risk estimation           |
| Sampling                  | Model evaluation               |
| Statistical inference     | Assessment confidence          |

Risk shall define the financial and operational meaning of inputs and outputs.

Statistics shall implement the reusable mathematical methods.

The two proposed common foundations are currently represented by design documents in the inspected inventory. Their production interfaces must not be assumed to exist already.

### 21\. Operational risk

Operational risk shall assess potential losses or disruption resulting from failed processes, people, systems or external events.

The existing operational risk calculation uses the largest observed loss multiplied by 2.5 as a VaR approximation.

This must be classified as a legacy heuristic, not a statistically validated VaR model.

Illustrative operational loss categories.

Operational loss assessments shall preserve source incidents, recognised losses, recoveries, near misses, exposure periods and control effectiveness.

Actual financial losses must reconcile to authoritative Accounting and Ledger Core records.

### 22\. Fraud risk

The existing fraud calculation implements a weighted fraud-triangle assessment.

This can remain one assessment method, subject to validation.

The fraud triangle is an assessment framework, not proof that fraud has occurred.

Fraud risk may consume duplicate transaction indicators, unusual transaction patterns, segregation-of-duties failures, suspicious adjustments, control failures and audit findings.

A fraud risk score must never automatically establish that an individual committed fraud.

Investigation, review and applicable due process remain necessary.

### 23\. Technology and cybersecurity risk

Risk shall assess the organisational consequences of technology and security exposures.

| Risk domain                                         | Security domain                       |
| --------------------------------------------------- | ------------------------------------- |
| Assesses potential financial and operational impact | Enforces security controls            |
| Maintains cyber risk assessments                    | Evaluates access requests             |
| Tracks risk treatment requirements                  | Enforces RBAC and ABAC                |
| Evaluates control effectiveness evidence            | Implements zero-trust enforcement     |
| Evaluates residual cyber exposure                   | Manages applicable security incidents |
| Reports cyber risk to governance                    | Protects resources and information    |

Risk must not implement another identity system, authentication engine, access-control engine, encryption system or vulnerability scanner.

Security evidence shall be consumed through trusted interfaces.

### 24\. Legal, regulatory, compliance and tax risk

Compliance determines applicable regulatory obligations and whether those obligations have been satisfied.

Risk determines the potential consequences and uncertainty associated with non-compliance.

Contracts provides authoritative contractual terms.

Tax provides authoritative tax obligations and tax calculation results.

Risk shall support litigation exposure, contractual uncertainty, regulatory change, uncertain tax positions, filing exposure and jurisdiction-specific risk.

It must not independently determine legal liability, calculate taxes or declare regulatory compliance.

### 25\. Strategic and governance risk

Strategic risk shall assess uncertainty affecting long-term organisational objectives.

Supported contexts shall include business model sustainability, competitive exposure, organisational expansion, succession, governance failure, capital availability and reputational damage.

For organisations designed to continue across generations, Risk shall support succession planning assessments, dependency on key individuals, governance continuity and constitutional restriction risks.

Ownership and applicable governance systems retain the authoritative legal rights and organisational rules.

Risk shall not override them.

### 26\. Environmental and social risk

Risk shall support environmental, climate, workforce and community-related exposure assessments.

Physical climate risks may include floods, droughts, extreme temperatures and infrastructure disruption.

Transition risks may arise from technological changes, regulation, energy costs and changing economic conditions.

Environmental and social risk shall consume appropriate scientific, operational and financial evidence.

Uncertain future impacts must remain distinguishable from confirmed financial losses.

### 27\. Sovereign and public-sector risk

The Risk domain shall support national governments, local authorities, public institutions and international organisations.

| Risk category          | Example                                       |
| ---------------------- | --------------------------------------------- |
| Fiscal                 | Revenue shortfalls                            |
| Public debt            | Refinancing difficulties                      |
| Sovereign credit       | Debt repayment uncertainty                    |
| Currency               | Currency instability                          |
| Demographic            | Long-term pension and healthcare requirements |
| Contingent liabilities | Public guarantees                             |
| Public services        | Essential service disruption                  |
| Environmental          | Disaster-related expenditure                  |
| Systemic               | Interconnected institutional failures         |

Sovereign Treasury shall remain responsible for public financial resources and funding strategies.

Risk shall evaluate the uncertainty surrounding those resources, obligations and strategies.

### 28\. Systemic and interconnected risk

Vimbai shall support risks that propagate through relationships between organisations, resources, contracts, infrastructure and financial exposures.

Illustrative dependency network showing how failure of a shared provider may affect multiple entities.

Systemic risk shall support common dependencies, interconnected exposures, contagion scenarios, correlated failures and concentration across independent entities.

Actual technical failure isolation remains the responsibility of Vimbai's infrastructure architecture.

Risk evaluates potential propagation rather than implementing distributed-system isolation itself.

### 29\. Concentration risk

### Illustrative counterparty concentration

45%

25%

15%

Counterparty A

45

%

Counterparty B

25

%

Counterparty C

15

%

Counterparty D

10

%

Other

5

%

The largest counterparty represents 45% of this hypothetical exposure.

Concentration assessments shall support counterparties, industries, currencies, regions, suppliers, assets, funding sources and shared infrastructure.

Thresholds must depend on applicable risk appetite and regulatory requirements.

### 30\. Risk aggregation

Risk shall aggregate exposure across portfolios, Books, entities and authorised organisational groups.

Aggregation must consider compatible units, measurement horizons, currencies, model assumptions, correlations and overlapping exposures.

For compatible portfolio-return inputs, a covariance-based variance relationship may be represented as:

\\sigma_p^2=w^\\mathsf{T}\\Sigma w

Where represents portfolio weights and represents the covariance matrix.

The mathematical implementation belongs in the appropriate quantitative foundation.

Risk owns the aggregation context and resulting assessment.

Risk shall never simply add unrelated ordinal risk scores and represent the result as enterprise-wide financial exposure.

### 31\. Scenario analysis

Scenario analysis shall evaluate alternative possible conditions without mutating authoritative financial records.

Hypothetical projected losses under alternative scenarios.

Every scenario shall preserve assumptions, applicable exposures, model versions, observation dates, execution parameters and results.

Users must be able to compare scenarios and reproduce previous assessments.

### 32\. Stress testing

Stress testing shall support both single-factor and multi-factor adverse conditions.

| Stress category | Example                          |
| --------------- | -------------------------------- |
| Credit          | Increased default rates          |
| Market          | Asset price deterioration        |
| Currency        | Exchange-rate disruption         |
| Interest rate   | Funding cost increases           |
| Liquidity       | Withdrawal of financing          |
| Operational     | Major service interruption       |
| Actuarial       | Increased longevity or claims    |
| Environmental   | Disaster-related losses          |
| Systemic        | Multiple interconnected failures |

Reverse stress testing shall investigate conditions under which a specified financial or operational objective becomes unsustainable.

Risk shall coordinate the assessment, while applicable domains and calculation foundations produce their specialised results.

### 33\. Simulation and uncertainty

Conceptual uncertainty ranges widening over a forecast horizon.

Simulation execution shall preserve model identity, parameters, random seed where applicable, numerical precision, convergence evidence and computational environment.

Statistics and Actuarial shall provide reusable simulation mathematics.

Risk shall not introduce another random-number generator or general-purpose simulation engine.

### 34\. Model risk management

Models themselves may introduce financial and operational risk.

Risk shall maintain a model inventory referencing applicable calculation implementations.

| Model governance attribute | Requirement                          |
| -------------------------- | ------------------------------------ |
| Model identity             | Stable reference                     |
| Model version              | Reproducible implementation version  |
| Intended use               | Approved application                 |
| Applicability              | Supported populations and conditions |
| Assumptions                | Explicit model assumptions           |
| Limitations                | Known weaknesses                     |
| Validation                 | Independent evidence                 |
| Performance                | Backtesting and monitoring           |
| Approval                   | Authorised use                       |
| Retirement                 | Controlled withdrawal                |

The existing hardcoded heuristics in Vimbai must be identified, documented and prevented from being silently presented as validated production models.

### 35\. Risk controls

Risk shall manage the relationship between identified risks and applicable controls.

| Control category | Purpose                                    |
| ---------------- | ------------------------------------------ |
| Preventive       | Reduce likelihood of an adverse event      |
| Detective        | Identify adverse events or warning signals |
| Corrective       | Reduce consequences after an event         |
| Compensating     | Address gaps in other controls             |

Risk shall assess control design and operating effectiveness using authoritative evidence.

It shall not duplicate the actual controls implemented in Security, Accounting, Treasury, Ledger Core or other components.

### 36\. Risk treatment

Risk treatment shall support avoidance, reduction, transfer, sharing and acceptance.

### Illustrative risk treatment plan

Reduce supplier concentration

Introduce an alternative supplier

In progress

Improve payment approval controls

Independent approval verification

Implemented

Review emergency funding

Validate contingency facility availability

Pending

Treatment shall preserve ownership, cost, expected benefits, deadlines, approvals, implementation evidence and effectiveness assessments.

Risk acceptance must be an explicit authorised decision, not the absence of treatment.

### 37\. Key risk indicators

Key risk indicators shall provide continuous measurements of risk exposure and deterioration.

| Indicator   | Example measurement                          |
| ----------- | -------------------------------------------- |
| Liquidity   | Available liquidity relative to requirements |
| Credit      | Overdue receivables                          |
| Operational | Processing failure rate                      |
| Technology  | Service availability                         |
| Fraud       | Unresolved anomaly count                     |
| Treasury    | Counterparty concentration                   |
| Investment  | Portfolio drawdown                           |
| Security    | Unresolved critical findings                 |
| Actuarial   | Claims deviation from expectations           |
| Governance  | Overdue treatment actions                    |

The existing operational risk implementation's incomplete threshold evaluation must be corrected.

### Illustrative exposure indicator

### 72%

Normal: below 60%

Critical: 80%+

Warning threshold reached

Thresholds are illustrative and must be configurable.

Indicator definitions shall support both increasing-risk and decreasing-risk measurements, ranges, multiple thresholds and missing observations.

### 38\. Risk intelligence without AI

Risk shall provide deterministic, explainable intelligence without requiring generative AI.

| Capability                   | Purpose                              |
| ---------------------------- | ------------------------------------ |
| Risk deterioration detection | Identify worsening exposure          |
| Concentration detection      | Identify excessive dependencies      |
| Limit breach detection       | Identify policy exceptions           |
| Credit deterioration         | Identify changing borrower exposure  |
| Emerging risk detection      | Identify new risk signals            |
| Control failure detection    | Identify weakened protection         |
| Stale assessment detection   | Identify outdated assessments        |
| Scenario comparison          | Evaluate adverse conditions          |
| Treatment effectiveness      | Evaluate whether actions reduce risk |
| Dependency analysis          | Identify interconnected exposures    |
| Data-quality assessment      | Identify unreliable risk inputs      |
| Escalation recommendations   | Identify required governance action  |

Every generated warning shall provide its evidence, triggering rule, applicable threshold and explanation.

Vimbai Intelligence may combine Risk insights with information from other domains.

Risk remains authoritative for its own risk-management rules.

### 39\. Continuous risk processing

Risk assessments and reports shall be available at any minute, hour, day, month or year without requiring financial period closure.

When a confirmed transaction changes financial exposure, Risk shall update affected projections.

When a market observation changes, applicable market risk assessments may require recalculation.

When a security control fails, residual risk may require reassessment.

Continuous processing does not mean every model must be recalculated every second. Processing shall be event-driven, dependency-aware and resource-conscious.

Complex assessments may run asynchronously with explicit freshness and processing status.

### 40\. Historical reconstruction

Risk shall support effective-time and recorded-time semantics.

| Query                      | Required result                                     |
| -------------------------- | --------------------------------------------------- |
| Risk profile yesterday     | Assessments applicable yesterday                    |
| Credit risk last year      | Historical credit assessments                       |
| Historical risk appetite   | Applicable approved policy                          |
| Previous risk treatment    | Original treatment and evidence                     |
| Historical market exposure | Applicable positions and market observations        |
| Historical stress test     | Original scenario and model version                 |
| Corrected risk assessment  | Correction history and effective time               |
| Previously known risk      | Information available at the selected recorded time |

Risk history must not be silently overwritten when a new assessment is completed.

### 41\. Risk and Accounting integration

Risk measurements may provide evidence relevant to Accounting.

They do not automatically constitute recognised accounting amounts.

| Risk result           | Accounting consideration                        |
| --------------------- | ----------------------------------------------- |
| Expected credit loss  | Applicable impairment recognition               |
| Litigation exposure   | Provision or contingent liability evaluation    |
| Asset deterioration   | Impairment assessment                           |
| Market volatility     | Applicable financial instrument measurement     |
| Actuarial uncertainty | Applicable pension or insurance measurement     |
| Financial distress    | Going-concern assessment                        |
| Climate exposure      | Applicable impairment and disclosure assessment |

Accounting determines recognition, measurement, classification and disclosure under the applicable framework.

Risk shall submit evidence or financial-effect candidates, not independently create journal entries.

### 42\. Risk and Ledger Core integration

Risk shall never duplicate Ledger Core's transaction engine, journal validation, monetary balances, immutability mechanisms, transaction identifiers, cryptographic verification or financial recovery protocols.

A hypothetical $1 million loss scenario must not create a $1 million ledger transaction.

A recognised financial loss must be recorded through the authoritative Accounting and Ledger Core workflow.

### 43\. Monetary and numerical precision

The Risk domain shall reuse `vimbai_common::Money` for authoritative monetary quantities.

| Quantity                          | Representation                                   |
| --------------------------------- | ------------------------------------------------ |
| Confirmed exposure amounts        | Exact Money                                      |
| Recorded financial losses         | Exact Money                                      |
| Collateral amounts                | Exact Money or authoritative valuation reference |
| Risk limits expressed in currency | Exact Money                                      |
| Probability                       | Validated numerical representation               |
| Correlation                       | Validated dimensionless value                    |
| Statistical estimates             | Precision-aware approximate representation       |
| Expected loss                     | Monetary estimate with model provenance          |
| VaR and Expected Shortfall        | Estimated monetary results with uncertainty      |
| Ordinal scores                    | Versioned assessment-scale values                |

The six-decimal monetary wire boundary shall be respected.

Risk shall distinguish exact monetary inputs from uncertain mathematical estimates. Approximate statistical results must not be represented as exact observed financial facts.

Non-finite numerical results, invalid probabilities, incompatible units and unsupported calculations must be rejected or explicitly marked indeterminate.

### 44\. Missing information and assessment validity

Missing data shall never silently become zero risk.

| Condition                 | Required status               |
| ------------------------- | ----------------------------- |
| Sufficient valid evidence | Evaluated                     |
| Incomplete evidence       | Partial assessment            |
| Outdated observations     | Stale                         |
| Unsupported model         | Not applicable or unsupported |
| Insufficient data         | Indeterminate                 |
| Failed calculation        | Failed                        |
| Awaiting confirmation     | Provisional                   |
| No assessment performed   | Not evaluated                 |

A risk dashboard containing no recorded risks must not imply that an organisation has no actual risks.

### 45\. Concurrency and consistency

Risk shall support concurrent assessment, exposure updates, treatment changes and policy revisions.

Consider an organisation with a $100,000 credit exposure limit and an existing exposure of $80,000.

Two concurrent transactions request additional exposure of $15,000 and $10,000.

Both cannot be authorised against the same available limit without coordination.

Available risk limit

### $20,000

Request A

Reserved first

$15,000

Request B

Exceeds remaining limit

$10,000

Remaining available limit

$5,000

Risk defines applicable limit and reservation invariants.

Application orchestration and the database enforce atomicity, version preconditions and transactional coordination.

Risk must not implement another database transaction manager or distributed consensus protocol.

### 46\. End-to-end security

Risk information can contain highly sensitive financial, operational, legal and security evidence.

| Operation               | Required control                      |
| ----------------------- | ------------------------------------- |
| View risk register      | Applicable scope permission           |
| Create risk             | Authorised risk-management capability |
| Assess exposure         | Assessment permission                 |
| Approve model           | Applicable independent authority      |
| Change risk appetite    | Governance approval                   |
| Accept significant risk | Applicable acceptance authority       |
| Override limit          | Explicit permitted exception          |
| Close risk              | Authorised closure and evidence       |
| Access fraud assessment | Restricted need-to-know access        |
| Access group risk       | Authorised cross-entity visibility    |

Risk shall consume trusted Security authorisation context.

Risk acceptance must not override security enforcement, legal restrictions or mandatory accounting invariants.

### 47\. Offline-first risk management

| Capability                              | Offline support                     |
| --------------------------------------- | ----------------------------------- |
| View cached risk register               | Yes                                 |
| Create local risk records               | Yes                                 |
| Perform qualitative assessments         | Yes                                 |
| Run available local quantitative models | Yes                                 |
| Record treatment progress               | Yes                                 |
| Evaluate cached policies                | Yes                                 |
| Obtain live market observations         | Requires external information       |
| Confirm global exposure limits          | Requires authoritative coordination |
| Obtain external credit information      | Requires applicable evidence        |
| Perform large distributed simulations   | Depends on available resources      |

Offline assessments must retain their evidence freshness and confirmation status.

Shared risk limits cannot be assumed available across disconnected devices unless authorised allocations or reservations establish that availability.

Conflicting assessments must be preserved and reconciled rather than silently overwritten.

### 48\. Federated and group risk management

Vimbai shall support independently operated organisations that exchange authorised risk information.

A federated risk snapshot may contain aggregated exposure, applicable risk classifications, measurement basis, freshness, evidence references and data-quality information.

Raw confidential information need not be shared when an authorised aggregate is sufficient.

Group-wide visibility shall not grant unrestricted access to underlying entities.

Partial group information must be explicitly disclosed.

### 49\. Universal Book integration

Personal

Income uncertainty, debt and emergency exposure.

Household

Shared obligations and financial resilience.

Community

Fund management and governance risks.

Sole trader

Customer, supplier and cash-flow risks.

Company

Enterprise-wide financial and operational risk.

Government

Fiscal, sovereign and systemic risk.

All Book profiles shall compose the same underlying Risk domain.

Adding another Book category shall require an applicable profile and integration, not rewriting the Risk crate.

Monetization shall control commercial feature entitlements. Risk shall not bypass applicable paid-feature restrictions.

### 50\. Risk user interface

Risk functionality shall appear within the applicable Book context.

### Risk

Company Book · Illustrative interface

Identified risks

### 48

Critical risks

### 3

Risk distribution

Critical

3

High

9

Moderate

16

Low

20

Register

Exposure

Controls

Appetite

Stress tests

Warnings

Priority risks

Liquidity shortfall

Projected funding requirement

Critical

Supplier concentration

Dependency exceeds appetite

High

The interface shall progressively expose capabilities according to Book context, user permissions, applicable risk profile and commercial entitlement.

### 51\. International standards and frameworks

Risk shall support applicable international and national frameworks through versioned profiles.

| Framework           | Relevant contribution                            |
| ------------------- | ------------------------------------------------ |
| ISO 31000           | Risk management principles and processes         |
| IEC 31010           | Risk assessment techniques                       |
| COSO ERM            | Enterprise risk management                       |
| IFRS 7              | Financial risk disclosure inputs                 |
| IFRS 9              | Credit risk and impairment inputs                |
| IFRS 17             | Insurance risk-related inputs                    |
| IFRS S1             | Sustainability-related financial risk inputs     |
| IFRS S2             | Climate-related financial risk inputs            |
| IPSAS 41            | Public-sector financial instrument risk inputs   |
| Basel frameworks    | Applicable banking risk and capital measurements |
| Solvency II         | Applicable insurance risk and capital inputs     |
| ISO 27005           | Information security risk management             |
| ISO 22301           | Business continuity risk-related information     |
| National frameworks | Jurisdiction-specific requirements               |

Support for a framework shall not automatically establish certification or regulatory compliance.

Applicable versions, effective dates and jurisdictional requirements must be verified before production implementation.

### 52\. Resilience and failure handling

| Failure                       | Required behaviour                                |
| ----------------------------- | ------------------------------------------------- |
| Calculation failure           | Preserve previous result and expose failure       |
| Missing market data           | Mark applicable assessment stale or indeterminate |
| Missing actuarial inputs      | Reject unsupported actuarial assessment           |
| Database failure              | Preserve committed risk history                   |
| Duplicate event               | Avoid duplicate exposure updates                  |
| Model failure                 | Prevent unsupported risk conclusions              |
| Projection corruption         | Rebuild from authoritative records                |
| Organisation failure          | Isolate affected organisation                     |
| External provider unavailable | Preserve uncertainty and pending status           |
| Conflicting offline updates   | Preserve conflicts for reconciliation             |
| Partial group data            | Report incomplete aggregation                     |
| Invalid numerical result      | Reject or explicitly mark invalid                 |

Risk must never silently replace failed assessments with reassuring results.

### 53\. Scalability and resource management

MobileLocal qualitative assessments and lightweight financial risk analysis.

HouseholdShared financial exposure and contingency planning.

EnterpriseLarge risk registers, portfolios and continuous monitoring.

InstitutionalHigh-volume exposure aggregation and quantitative modelling.

Federated and sovereignCross-organisation risk analysis and interconnected exposures.

Risk shall support incremental aggregation, streaming observations, cursor-based pagination, bounded memory, partition-aware processing, cancellation, configurable batching and backpressure.

No hardcoded business limits shall restrict the number of risks, exposures, categories, scenarios, organisations, Books, policies or historical assessments.

Operational resource budgets shall remain configurable to protect system availability.

Large-scale capability must be demonstrated through benchmarks rather than architectural claims alone.

### 54\. Migration of existing implementations

This is particularly important because Risk functionality already exists elsewhere in Vimbai.

| Existing implementation              | Proposed disposition                                                                             |
| ------------------------------------ | ------------------------------------------------------------------------------------------------ |
| compliance/src/risks.rs              | Migrate the authoritative general risk register into Risk                                        |
| treasury/src/treasury_risk.rs        | Retain Treasury-specific exposure preparation; consolidate common risk assessment and monitoring |
| market_risk/src/credit.rs            | Preserve specialised credit calculations and strengthen numerical correctness                    |
| market_risk/src/distress.rs          | Preserve versioned distress calculations                                                         |
| market_risk/src/fraud.rs             | Preserve reusable fraud assessment methods                                                       |
| market_risk/src/operational.rs       | Replace unsupported heuristics with validated models                                             |
| market_risk/src/options.rs           | Reconcile pricing ownership with existing valuation and derivative calculations                  |
| market_risk/src/regulatory.rs        | Preserve reusable regulatory calculations with applicable methodology profiles                   |
| market_risk/src/var.rs               | Strengthen quantitative market risk calculations                                                 |
| capital_valuation/src/risk_return.rs | Correct risk-adjusted return and portfolio-risk calculations                                     |
| tax/src/risk.rs                      | Audit before determining migration of risk-specific responsibilities                             |
| tax_reporting/src/risk.rs            | Audit before determining reporting and assessment boundaries                                     |
| treasury_fx/                         | Preserve specialised financial and Treasury calculations                                         |

Migration shall preserve existing record identities, historical assessments, evidence, API compatibility and applicable storage relationships.

Legacy calculation results must retain their original methodology versions.

Corrections must not silently rewrite historical results.

There shall be one authoritative general risk register after migration.

### 55\. Dependency architecture

The proposed manifest foundation is:

```toml
[package]
name = "vimbai_risk"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Universal enterprise and financial risk management infrastructure."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_market_risk = { path = "../../calculations/market_risk" }
```

This is a proposed manifest, not an existing or compilation-verified package configuration.

The crate shall enforce:

```rust
#![forbid(unsafe_code)]
```

Additional dependencies shall be introduced only after verifying their existence, compatibility, architecture layer and authoritative responsibilities.

Direct domain-to-domain dependencies shall not be introduced merely to access another domain's internal records.

### 56\. Fundamental Risk invariants

| Invariant             | Requirement                                                |
| --------------------- | ---------------------------------------------------------- |
| Identity integrity    | Every risk has a stable identity                           |
| Register integrity    | One authoritative general risk register                    |
| Exposure integrity    | Exposure references remain traceable                       |
| Monetary integrity    | Exact authoritative monetary inputs                        |
| Model integrity       | Every model result has applicable methodology evidence     |
| Assessment integrity  | Assessments preserve scope and assumptions                 |
| Uncertainty integrity | Estimates are not presented as confirmed facts             |
| Aggregation integrity | Prevent inappropriate aggregation and double counting      |
| Limit integrity       | Concurrent operations respect applicable limits            |
| Policy integrity      | Applicable policy versions remain reproducible             |
| Control integrity     | Control effectiveness requires evidence                    |
| Treatment integrity   | Treatment decisions remain traceable                       |
| Historical integrity  | Previous assessments remain reconstructable                |
| Scope integrity       | Organisation and Book boundaries remain protected          |
| Scenario integrity    | Hypothetical results cannot mutate confirmed records       |
| Actuarial integrity   | Actuarial mathematics is not duplicated                    |
| Statistical integrity | General statistical mathematics is not duplicated          |
| Ledger integrity      | Risk cannot fabricate authoritative financial transactions |
| Recovery integrity    | Interrupted processing remains recoverable                 |

### 57\. Testing and verification

### Proposed Risk acceptance checklist

0/44

Canonical risk register

Extensible risk taxonomy

Qualitative assessment

Quantitative assessment

Risk appetite and tolerance

Concurrent risk limits

Exposure reconciliation

Credit risk

Market risk

Liquidity risk

Counterparty risk

Funding risk

Investment risk

Solvency assessment

Actuarial integration

Insurance and pension risk

Operational risk

Fraud assessment

Cybersecurity integration

Compliance integration

Tax risk

Strategic risk

Sovereign risk

Systemic risk

Model validation

Concentration assessment

Exposure aggregation

Scenario analysis

Stress testing

Simulation reproducibility

Control effectiveness

Risk treatment

Risk indicators

Early-warning detection

Group risk isolation

Accounting integration

Ledger integration

Continuous processing

Historical reconstruction

Offline conflict handling

Security enforcement

Crash recovery

Legacy migration

Performance benchmarking

Design acceptance criteria. No tests were executed during this repository inspection.

Verification shall include mathematical verification, property-based testing, regression testing, integration testing, independent model validation, backtesting, concurrency testing, fault injection, security testing and performance benchmarking.

### 58\. Per-file design documentation

Every substantive source file shall have an individual design contract following the applicable repository engineering constitution.

| Section              | Required content                        |
| -------------------- | --------------------------------------- |
| Purpose              | Why the file exists                     |
| Status               | Current readiness                       |
| Responsibilities     | Authoritative functionality             |
| Non-responsibilities | Explicit boundaries                     |
| Dependencies         | Permitted dependencies                  |
| Interfaces           | Public and internal contracts           |
| Inputs and outputs   | Validated data requirements             |
| Invariants           | Conditions that must always hold        |
| Numerical precision  | Representation and rounding             |
| Model applicability  | Supported calculation conditions        |
| Security             | Authorisation requirements              |
| Concurrency          | Concurrent operation semantics          |
| Temporal semantics   | Historical and effective-time behaviour |
| Failure handling     | Explicit error conditions               |
| Recovery             | Recovery requirements                   |
| Resource management  | Computational constraints               |
| Compatibility        | Existing functionality and migration    |
| Verification         | Required evidence                       |
| Freeze criteria      | Conditions for design approval          |

No empty placeholder implementation shall be represented as a completed production feature.

### 59\. Implementation roadmap

| Phase | Required work                                                         |
| ----- | --------------------------------------------------------------------- |
| 1     | Complete repository engineering constitution inspection               |
| 2     | Complete source audit of existing market risk calculations            |
| 3     | Complete Compliance risk register audit                               |
| 4     | Complete Treasury risk audit                                          |
| 5     | Audit tax and investment risk implementations                         |
| 6     | Audit existing consumers and storage contracts                        |
| 7     | Reconcile Statistics and Actuarial designs                            |
| 8     | Establish canonical Risk domain contracts                             |
| 9     | Establish the authoritative risk register                             |
| 10    | Implement extensible risk taxonomy                                    |
| 11    | Implement qualitative assessment                                      |
| 12    | Integrate validated quantitative assessments                          |
| 13    | Implement appetite, capacity and tolerance                            |
| 14    | Implement exposure and limit management                               |
| 15    | Strengthen existing credit risk calculations                          |
| 16    | Strengthen existing market risk calculations                          |
| 17    | Integrate Treasury and Investment                                     |
| 18    | Integrate Actuarial                                                   |
| 19    | Expand operational risk                                               |
| 20    | Expand fraud risk                                                     |
| 21    | Integrate Security and Compliance                                     |
| 22    | Expand legal, tax and strategic risk                                  |
| 23    | Expand environmental and social risk                                  |
| 24    | Implement sovereign and systemic risk                                 |
| 25    | Implement model governance                                            |
| 26    | Implement concentration and aggregation                               |
| 27    | Implement scenarios and stress testing                                |
| 28    | Implement control and treatment management                            |
| 29    | Implement indicators and early warnings                               |
| 30    | Implement governance and resilience assessments                       |
| 31    | Implement group and federated risk                                    |
| 32    | Implement continuous reporting                                        |
| 33    | Integrate Accounting and Ledger Core                                  |
| 34    | Implement historical reconstruction                                   |
| 35    | Verify offline operation                                              |
| 36    | Verify concurrency and security                                       |
| 37    | Complete migration and compatibility                                  |
| 38    | Complete individual file design contracts                             |
| 39    | Execute conformance and performance verification                      |
| 40    | Establish D4 design readiness and subsequent implementation readiness |

### 60\. Current readiness assessment

Dedicated Risk domain crate

Does not exist

Complete crate directory enumeration

Verified

Existing market risk calculation crate

Verified

Existing calculation manifest

Inspected

Existing Compliance risk register

Identified

Existing Treasury risk implementation

Identified

Actuarial design introduction

Inspected

Statistics design introduction

Inspected

Existing calculation weaknesses

Identified

Complete source implementation audit

Outstanding

Complete cross-crate reconciliation

Outstanding

Expanded Risk architecture

Proposed

Individual file design contracts

Pending

D4 readiness

Not established

Production readiness

Not verified

### 61\. Final architectural mandate

The fundamental separation across Vimbai shall be:

| Fundamental question                                                      | Responsible component |
| ------------------------------------------------------------------------- | --------------------- |
| What financial resources exist?                                           | Assets                |
| Who owns them?                                                            | Ownership             |
| What obligations exist?                                                   | Liabilities           |
| What contractual conditions apply?                                        | Contracts             |
| What instruments exist?                                                   | Financial Instruments |
| What mathematical uncertainty exists?                                     | Statistics            |
| What actuarial projections exist?                                         | Actuarial             |
| What are the economic values?                                             | Valuation             |
| How are financial resources invested?                                     | Investment            |
| How are obligations funded?                                               | Treasury              |
| What could go wrong, how significant is it, and how should it be managed? | Risk                  |
| What regulations apply?                                                   | Compliance            |
| How are resources protected?                                              | Security              |
| How are financial effects recognised?                                     | Accounting            |
| Where are authoritative financial transactions recorded?                  | Ledger Core           |
| How can information across these components produce useful insights?      | Intelligence          |

One authoritative risk register. One shared mathematical foundation for each mathematical responsibility. One authoritative financial ledger. Continuous risk visibility. Explainable assessments. Configurable risk policies. Complete historical traceability. Secure and recoverable operations.

The proposed Risk domain should become the universal risk-management infrastructure for Vimbai, capable of serving everything from an individual managing personal financial uncertainty on an offline device to an international organisation evaluating interconnected financial, operational and systemic risks.

The repository inspection confirms that this should be a consolidation and expansion of existing capabilities, not a replacement of every existing risk calculation.

Verification limitation: I enumerated the complete `rust/crates/` directory and inspected the actual market risk manifest and introductory portions of the relevant source files, Actuarial design and Statistics design. I have not completed the full source audit, read the entire related design documents, verified every consumer or storage contract, or executed tests. The package name and expanded directory structure are architectural proposals. No repository files were modified.



## Candidate 117: archive-exact Risk requirements and historical NotRun acceptance

The pinned predecessor remains byte-exact above. The following is design provenance only. No source implementation, live financial acts or qualified acceptance runs are supplied. Historical fixtures are proposed NotRun.

### Ownership

This file owns risk policy, scenarios and qualified result composition.

### Does not own

This file does not own securities execution, external settlement, statutory verification or authoritative journal posting.

### Invariants

Revision 71 source evidence: Pinned source rust/crates/domains/risk/RISK-DESIGN.md (blob 05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d): The pinned Risk directory has only design documents, and its proposed design separates risk capacity, assessment, exposure and treatment.

Required behavior: Keep metric applicability, versions, context, uncertainty and limits explicit. Resist promotion of legacy sample output to qualified decisions.

Revision 41 source observation at 2187ba166dcc (blob 05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d): Dedicated Risk directory contains design only; Treasury has compiled exposure and stress services.
Proposed protected behavior: Separate observed exposure, approved model run and policy decision; unknown inputs never become zero-risk or verified compliance.

### Integration

```text
authorized observations and versioned assumptions
   ↓
risk policy, scenarios and qualified result composition
   ↓
qualified financial, risk and reporting consumers
```

### Scalability

No semantic limit is imposed on eligible positions, observations or exact monetary precision; charge explicit per-scope resource budgets.

### Determinism

Pin authorized observation cut, model revision and ordering; do not merge missing, stale or withheld input into zero.

### Resource safety

Use bounded native Safe Rust work; no remote wait under mutation locks.

### Errors

Distinguish unsupported, incomplete, indeterminate, refused and unknown committed outcome.

### Serialization

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

### Testing

Proposed acceptance IDs IV07, IV08, IV09, IV10, IV11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct. IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits. IR71-12 (NotRun): Approved limit version changes and an older risk evaluation returns after a position revision changes. Expected: Reject old precondition for protected usage; record stale evaluation historically without treating it as current permission.


---



---

## Revision 41: risk evidence qualification

**Model boundary.** A protected run specifies immutable traceable exposures, complete reconciliation cutoff, Book scope, scenario/model ID and revision, accounting/valuation basis where relevant, declared units, confidence, horizon, estimator and explicit approximation/precision policy. Admit only authorized and complete observations for qualified execution. Incomplete or stale cases may create a labeled scenario with missing evidence and cannot produce regulatory clearance, loan approval, trading authorization or posted accounting effects. Compatibility tables, heuristic flags and fixed example forecasts stay on old interfaces, without promotion into approved model output.

**Contract.** Validate finite domain values first, including probabilities within [0,1], nonnegative weights where method forbids shorts, normalized basis where required, currency dimensions, nonzero denominators and model parameter restrictions. For covariance, require aligned series or approved missing-data policy, symmetrical positive semidefinite input within declared reproducible tolerance, and consistent return periods. Project variance as weighted covariance, distinguish numerical near-zero with explicit tolerance from missing matrix. Declare sample population and model risk; record seed and deterministic aggregation when simulation is used. Use bounded Safe Rust work with cancellation and explicit Indeterminate on incomplete search; never synthesize model fit as success. For IRR, validate permitted rate domain and exact residual, show multiple brackets or unproved uniqueness, and avoid producing a result if the configured numerical budget cannot qualify it.

**Handoff and release.** Return pure candidate + completeness, warnings, rounding basis, frozen input digests and version. Risk decides applicability, Accounting interprets recognition, Ledger Services verifies posting, custodian evidence proves separately observed settlement. Do not expose restricted raw exposure rows in generic reports; derive authorized views at pinned cuts. Corrections append new editions and preserve earlier provenance, even if reported totals agree. IV01–IV15 are defined acceptance fixtures, not runtime qualification.


### Revision 71: Investment and risk evidence

Pinned source rust/crates/domains/risk/RISK-DESIGN.md (blob 05c3cf5d3160e31f78660d9d6f374fd0dbe8f55d): The pinned Risk directory has only design documents, and its proposed design separates risk capacity, assessment, exposure and treatment.

Proposed: Keep metric applicability, versions, context, uncertainty and limits explicit. Resist promotion of legacy sample output to qualified decisions.

Acceptance: IR71-09 (NotRun): Available market history has one gap and stale exposure used by an earlier example risk result. Expected: Qualified risk requires appropriate data and model. Sample-shaped result, insufficient history and finalized estimate stay distinct. IR71-10 (NotRun): VaR and expected shortfall are produced for different windows, currencies or confidence levels. Expected: Refuse direct comparison/aggregation. Retained results state exact horizon, confidence, assumptions and limits. IR71-12 (NotRun): Approved limit version changes and an older risk evaluation returns after a position revision changes. Expected: Reject old precondition for protected usage; record stale evaluation historically without treating it as current permission.

### Revision 71: Risk model, exposure and limits interfaces

An assessment request binds `(tenant, book, portfolio_scope, exposure_snapshot, measure, model_revision, data_cut, horizon, confidence, currency, assumptions_reference)`. Independently check scope/data completeness, compatible units, data freshness and model applicability. Record reproducibility fields, random seed where applicable, partial or insufficient evidence, and exact metric definition. Model output is measured or scenario-specific under its declared basis, never a prediction guarantee or observed loss.

Gross and net exposure, contingent and potential positions remain typed separately. Do not assume netting or diversification without qualified scope, offset/correlation evidence and approved methodology. The legacy calculation accepts correlation without using it, applies a fixed multiplier and returns hardcoded confidence levels; keep it backward compatible without qualifying it as interchangeable with requested risk methods.

Separate advisory result, governing limit, reservation, verified breach and approved exception. Protected limit operations pin both exposure and policy revisions and commit effects once by scoped identity, never authorizing from a stale report. Completion of treatment does not prove independent effectiveness or close residual exposure without qualified evidence. Risk owns assessment, not trades, payment, actuarial mathematics, Security authorization or accounting entries. The scope here is software contract design and synthetic test cases, not investment recommendations.

## Rev171: Risk file-level implementation readiness

The pinned map contains 755 Rust paths. This overlay adds 629 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](RISK-ACCEPTANCE-171.md) documents the qualified boundary; new acceptance is NotRun. Specialist paths remain out of this batch. No source or workflow changed.
