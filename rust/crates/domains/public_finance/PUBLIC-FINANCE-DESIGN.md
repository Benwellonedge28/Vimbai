Worked for 36s

### VIMBAI — Universal Public Finance Management Infrastructure

Design document: `PUBLIC-FINANCE-DESIGN.md` Target directory: `rust/crates/domains/public_finance/` Proposed package: `vimbai_service_public_finance` Architectural classification: Business domain Implementation language: Safe Rust Target readiness: D4 Deployment: Offline-first, local, self-hosted, distributed and federated Design status: Proposed architecture requiring implementation and independent verification

### Part I — Repository inspection and architectural foundation

### 1\. Verified repository baseline

I accessed the actual [Vimbai repository](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com) through the Mukandara Repository Manager before establishing the proposed architecture.

The inspection was pinned to the following commit:

```text
0b8d84e18fb2459ef63a3db46a090f00c5dc1ef0
```

I inspected all four pages containing the 345 entries under:

```text
rust/crates/domains/
```

### 1.1 Existing Public Finance directory

The directory:

```text
rust/crates/domains/public_finance/
```

does not exist in the inspected snapshot.

However, Vimbai already contains several implemented components directly relevant to public financial management.

Consequently, Public Finance must not be designed as an independent government accounting system that duplicates Vimbai's existing financial infrastructure.

### 1.2 Existing relevant repository components

| Existing component                     | Relevant functionality                 |
| -------------------------------------- | -------------------------------------- |
| accounting/src/fund_accounting.rs      | Fund accounting                        |
| accounting/src/standards.rs            | Accounting standards                   |
| accounting/src/departments.rs          | Departmental accounting                |
| accounting/src/periods.rs              | Accounting periods                     |
| accounting/src/ledger_book.rs          | Ledger-facing accounting functionality |
| budgeting/src/appropriation_control.rs | Appropriation control                  |
| budgeting/src/budget_register.rs       | Budget registration                    |
| budgeting/src/scenario_modeling.rs     | Budget scenarios                       |
| treasury/src/sovereign_treasury.rs     | Sovereign treasury functionality       |
| treasury/src/debt_management.rs        | Debt management                        |
| treasury/src/cash_management.rs        | Cash management                        |
| treasury/src/treasury_policy.rs        | Treasury policies                      |
| taxation/src/rates.rs                  | Tax rates                              |
| taxation/src/compliance.rs             | Tax compliance                         |
| audit/src/engagement.rs                | Audit engagements                      |
| audit/src/compliance.rs                | Compliance auditing                    |
| reporting/src/reports.rs               | Reporting                              |
| npo/src/npo.rs                         | Non-profit financial functionality     |

The repository also contains design documents for Procurement, Projects, Contracts, Liabilities, Assets, Risk, Pensions, Insurance, Environmental, Departmental and Human Resources.

These existing responsibilities must be preserved and reconciled rather than recreated.

The proposed Public Finance crate shall become the authoritative domain for public financial governance, statutory fiscal authority, public expenditure administration, intergovernmental fiscal relationships and public resource accountability.

### 2\. Existing implementation — source-level findings

### 2.1 Appropriation control

Existing file:

```text
rust/crates/domains/budgeting/src/appropriation_control.rs
```

Source size: 12,346 characters.

The inspected implementation already maintains departmental appropriations using three principal amounts:

* Approved amount.

* Committed amount.

* Spent amount.

Available appropriation is calculated as:

Available=Approved-Committed-Spent

The implementation recognises four transaction types:

```text
commit
spend
uncommit
refund
```

However, the existing source explicitly documents several inherited behaviours that require correction before government-grade deployment.

| Existing behaviour                                                 | Required architectural treatment                                           |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------- |
| Spending beyond committed amounts can produce negative commitments | Enforce applicable commitment controls and authorised exceptions           |
| Exhausted status remains exhausted                                 | Derive operational availability from current authority and valid movements |
| Unknown transaction types return not-found                         | Introduce explicit validation errors                                       |
| Missing monetary input may become zero                             | Distinguish missing, invalid and explicitly zero amounts                   |
| Fiscal year can default to an empty string                         | Require an authoritative fiscal-period reference                           |
| Overspent appropriations can initially be active                   | Validate opening appropriation conditions                                  |
| Amounts persisted using six-decimal formatting                     | Reconcile with authoritative monetary precision requirements               |
| Running control figures                                            | Introduce independently verifiable control movements                       |

[Inspected appropriation control source](https://github.com/Benwellonedge28/Vimbai/blob/0b8d84e18fb2459ef63a3db46a090f00c5dc1ef0/rust/crates/domains/budgeting/src/appropriation_control.rs?utm_source=chatgpt.com)

Public Finance must not introduce another independent appropriation balance engine.

Budgeting shall remain responsible for authoritative appropriation quantities and budget consumption. Public Finance shall establish the statutory authority under which those appropriations exist and may be exercised.

### 2.2 Sovereign treasury

Existing file:

```text
rust/crates/domains/treasury/src/sovereign_treasury.rs
```

Source size: 13,072 characters.

The inspected implementation contains three Book-scoped record families:

```rust
FISCAL_POSITION
SOVEREIGN_ACCOUNT
SOVEREIGN_DEBT
```

It recognises four sovereign account types:

```text
consolidated_revenue
stabilization_fund
debt_management
foreign_reserves
```

The source establishes functionality for sovereign account registration, debt registration and fiscal-position recording.

The following limitations were identified.

| Existing behaviour                                                                        | Required correction                                     |
| ----------------------------------------------------------------------------------------- | ------------------------------------------------------- |
| Four fixed sovereign account classifications                                              | Extensible classifications                              |
| Currency defaults to USD                                                                  | Explicit authoritative currency context                 |
| Account retrieval limited to 2,000 records before country filtering                       | Complete scoped pagination                              |
| Account balances aggregated without visible currency conversion in the inspected function | Currency-aware aggregation                              |
| Fiscal position overwritten per country                                                   | Historical, effective-dated fiscal snapshots            |
| Fiscal ratios accepted from callers                                                       | Independently derived or provenance-validated ratios    |
| Missing ratios default to zero                                                            | Explicit unavailable or indeterminate results           |
| Country represented through text                                                          | Authoritative jurisdiction and institutional references |

[Inspected sovereign treasury source](https://github.com/Benwellonedge28/Vimbai/blob/0b8d84e18fb2459ef63a3db46a090f00c5dc1ef0/rust/crates/domains/treasury/src/sovereign_treasury.rs?utm_source=chatgpt.com)

Treasury shall remain authoritative for sovereign cash management, treasury accounts, financing execution and debt-management operations.

Public Finance shall own fiscal policy context, statutory borrowing authority, public fiscal aggregates and government-wide fiscal accountability.

The existing `FISCAL_POSITION` responsibility requires an explicit ownership reconciliation.

### 2.3 Fund accounting

Existing file:

```text
rust/crates/domains/accounting/src/fund_accounting.rs
```

Source size: 10,733 characters.

The implementation uses:

```rust
FUND
FUND_TRANSACTION
```

Its existing net-assets calculation is:

NetAssets=Balance+Income-Expenses

The inspected source explicitly preserves a legacy behaviour in which fund transactions do not change the stored fund balance.

Additional findings include a fixed 1,000-record fund retrieval limit before company filtering and textual fund restrictions.

These behaviours must be reconciled with authoritative accounting semantics before government-grade operation.

Public Finance shall not create another fund accounting engine.

It shall instead administer statutory public fund mandates, permitted purposes, spending restrictions, revenue assignments and public fund governance.

[Inspected fund accounting source](https://github.com/Benwellonedge28/Vimbai/blob/0b8d84e18fb2459ef63a3db46a090f00c5dc1ef0/rust/crates/domains/accounting/src/fund_accounting.rs?utm_source=chatgpt.com)

### 2.4 Repository governance

The inspected opening section of `AGENTS.md` establishes requirements including:

* Financial correctness.

* Explicit responsibility ownership.

* Offline-first operation.

* Database neutrality.

* Privacy and security by design.

* Determinism and reproducibility.

* Internationalisation.

* Configurable deployment.

* Long-term technological independence.

* Operational resilience.

* Distinction between proposed, implemented and verified capabilities.

This design shall preserve those principles.

### Part II — Institutional purpose

### 3\. Public Finance mandate

Vimbai Public Finance shall provide comprehensive Public Financial Management (PFM) infrastructure capable of supporting the complete public resource lifecycle.

Its responsibilities shall extend from fiscal policy formulation through legislative budget authorisation, revenue mobilisation, expenditure governance, public investment, fiscal reporting, independent scrutiny and public accountability.

The architecture shall support the development of an Integrated Financial Management Information System (IFMIS) using Vimbai's existing financial domains rather than building a separate accounting platform.

### 3.1 Institutional coverage

| Institution                  | Supported public finance responsibilities  |
| ---------------------------- | ------------------------------------------ |
| National government          | National fiscal administration             |
| Federal government           | Federal fiscal relationships               |
| State government             | State-level budgets and expenditure        |
| Provincial government        | Regional fiscal administration             |
| Municipalities               | Local government finance                   |
| Rural authorities            | Local revenue and service expenditure      |
| Government ministries        | Vote and programme administration          |
| Government departments       | Delegated spending authority               |
| Public hospitals             | Health-sector financial accountability     |
| Public schools               | Education funding administration           |
| Public universities          | Institutional public finance               |
| Public corporations          | Government financial oversight             |
| Statutory bodies             | Mandate-based financial administration     |
| Social security institutions | Public fiscal exposure                     |
| Sovereign wealth funds       | Statutory fund governance                  |
| Regional institutions        | Multinational fiscal coordination          |
| International organisations  | Member contributions and programme finance |

Public Finance shall not assume that all governments have identical constitutional, administrative or fiscal structures.

### 4\. Public financial management lifecycle

Fiscal strategy

Economic assumptions, public priorities and fiscal objectives

Budget formulation

Resource envelopes and proposed expenditure

Legislative authorisation

Appropriation laws and statutory authority

Budget execution

Allotments, commitments and expenditure controls

Revenue and treasury coordination

Public receipts, cash availability and financing

Accounting and fiscal monitoring

Authoritative financial recognition and continuous reporting

Public accountability

Legislative scrutiny, audit and public disclosure

Evaluation

Service delivery, fiscal performance and future planning

The architecture shall support continuous monitoring throughout this lifecycle.

### 5\. International public finance alignment

The proposed architecture shall accommodate the following frameworks where applicable.

| Framework                               | Purpose                                |
| --------------------------------------- | -------------------------------------- |
| IPSAS                                   | Public-sector financial accounting     |
| IMF GFSM 2014 and applicable successors | Government finance statistics          |
| COFOG                                   | Classification of government functions |
| PEFA                                    | Public financial management assessment |
| IMF Fiscal Transparency Code            | Fiscal transparency                    |
| IMF Public Sector Debt Statistics       | Public debt statistics                 |
| INTOSAI and ISSAI                       | Public-sector auditing                 |
| OECD budgetary governance principles    | Budget governance                      |
| Open Contracting Data Standard          | Public procurement disclosure          |
| IATI                                    | Development assistance transparency    |
| National legislation                    | Statutory financial authority          |
| National accounting standards           | Jurisdiction-specific accounting       |

PEFA covers budget reliability, fiscal transparency, asset and liability management, fiscal strategy, execution controls, accounting and external scrutiny. These provide useful coverage targets for the proposed architecture. pefa.org +1

Government finance statistics and IPSAS financial statements serve different purposes. Vimbai shall support reconciled representations rather than assume they are interchangeable. imf.org +1

These are alignment targets, not claims of existing compliance or certification.

### Part III — Authoritative responsibility boundaries

### 6\. Cross-domain ownership

| Responsibility                             | Authoritative owner      |
| ------------------------------------------ | ------------------------ |
| Fiscal policy administration               | Public Finance           |
| Public institutional fiscal classification | Public Finance           |
| Legislative spending authority             | Public Finance           |
| Appropriation amounts and consumption      | Budgeting                |
| Statutory appropriation conditions         | Public Finance           |
| Budget calculations                        | Budgeting                |
| Public fund mandates                       | Public Finance           |
| Fund accounting                            | Accounting               |
| Government financial statements            | Accounting               |
| Government finance statistics semantics    | Public Finance           |
| General report generation                  | Reporting                |
| Sovereign cash management                  | Treasury                 |
| Treasury Single Account operations         | Treasury                 |
| Statutory borrowing authorisation          | Public Finance           |
| Debt instruments and liabilities           | Liabilities              |
| Debt management operations                 | Treasury                 |
| Public investment governance               | Public Finance           |
| Investment valuation                       | Investment and Valuation |
| Project execution                          | Projects                 |
| Public procurement governance requirements | Public Finance           |
| Procurement execution                      | Procurement              |
| Purchase transactions                      | Purchases                |
| Supplier obligations                       | Payables                 |
| Government receivables                     | Receivables              |
| Tax calculation and administration         | Taxation                 |
| Public revenue classification              | Public Finance           |
| Employee administration                    | Human Resources          |
| Public-sector remuneration                 | Payroll                  |
| Pension administration                     | Pensions                 |
| Actuarial mathematics                      | Common Actuarial         |
| Fiscal risk context                        | Public Finance           |
| Enterprise risk assessment                 | Risk                     |
| Public asset governance                    | Public Finance           |
| Asset accounting and valuation             | Assets and Accounting    |
| Independent auditing                       | Audit                    |
| Compliance assessment infrastructure       | Compliance               |
| General contracts                          | Contracts                |
| Approval execution                         | Workflow                 |
| Scheduled operations                       | Automation               |
| Financial posting integrity                | Ledger Core              |
| Ledger operational services                | Ledger Services          |

Every authoritative business fact shall have one designated owner.

Public Finance may maintain references, evidence, statutory conditions and reconstructable projections of information owned by other crates.

It shall not maintain independently editable copies of their authoritative records.

### Part IV — Complete proposed directory architecture

### 7\. Master directory structure

```text
rust/crates/domains/public_finance/
├── Cargo.toml
├── README.md
├── PUBLIC-FINANCE-DESIGN.md
├── PUBLIC-FINANCE-CONTRACT.md
├── PUBLIC-FINANCE-INVARIANTS.md
├── PUBLIC-FINANCE-INTEGRATION.md
├── PUBLIC-FINANCE-SECURITY.md
├── PUBLIC-FINANCE-MIGRATION.md
├── PUBLIC-FINANCE-VERIFICATION.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── institutions/
│   ├── government_structure/
│   ├── fiscal_jurisdictions/
│   ├── fiscal_authority/
│   ├── legislation/
│   ├── fiscal_policies/
│   ├── fiscal_calendar/
│   ├── classifications/
│   ├── public_funds/
│   ├── fiscal_strategy/
│   ├── macro_fiscal/
│   ├── fiscal_frameworks/
│   ├── fiscal_rules/
│   ├── fiscal_sustainability/
│   ├── fiscal_space/
│   ├── resource_envelopes/
│   ├── budget_preparation/
│   ├── budget_authorisation/
│   ├── appropriations/
│   ├── supplementary_budgets/
│   ├── virements/
│   ├── warrants/
│   ├── allotments/
│   ├── expenditure_ceilings/
│   ├── budget_execution/
│   ├── expenditure_control/
│   ├── commitments/
│   ├── expenditure_verification/
│   ├── expenditure_arrears/
│   ├── emergency_finance/
│   ├── contingency_reserves/
│   ├── public_revenue/
│   ├── revenue_mobilisation/
│   ├── tax_revenue_coordination/
│   ├── non_tax_revenue/
│   ├── natural_resource_revenue/
│   ├── revenue_sharing/
│   ├── fiscal_transfers/
│   ├── intergovernmental_finance/
│   ├── fiscal_equalisation/
│   ├── decentralisation/
│   ├── grants/
│   ├── development_assistance/
│   ├── subsidies/
│   ├── social_protection/
│   ├── public_programmes/
│   ├── service_delivery/
│   ├── performance_budgeting/
│   ├── public_investment/
│   ├── capital_programmes/
│   ├── public_private_partnerships/
│   ├── concessions/
│   ├── public_procurement_governance/
│   ├── public_contract_governance/
│   ├── public_assets/
│   ├── public_land/
│   ├── natural_resources/
│   ├── public_enterprises/
│   ├── sovereign_funds/
│   ├── extrabudgetary_operations/
│   ├── quasi_fiscal_operations/
│   ├── treasury_coordination/
│   ├── sovereign_debt_coordination/
│   ├── borrowing_authority/
│   ├── guarantees/
│   ├── on_lending/
│   ├── contingent_liabilities/
│   ├── fiscal_risk/
│   ├── actuarial_integration/
│   ├── public_pensions_coordination/
│   ├── public_workforce_coordination/
│   ├── tax_expenditures/
│   ├── fiscal_incidence/
│   ├── fiscal_equity/
│   ├── climate_finance/
│   ├── green_budgeting/
│   ├── disaster_finance/
│   ├── fiscal_statistics/
│   ├── fiscal_aggregates/
│   ├── fiscal_consolidation/
│   ├── fiscal_reconciliation/
│   ├── budget_accountability/
│   ├── fiscal_reporting/
│   ├── fiscal_transparency/
│   ├── open_finance/
│   ├── citizen_participation/
│   ├── legislative_oversight/
│   ├── audit_coordination/
│   ├── fiscal_integrity/
│   ├── fiscal_intelligence/
│   ├── fiscal_analytics/
│   ├── fiscal_metrics/
│   ├── institutional_profiles/
│   ├── jurisdiction_profiles/
│   ├── controls/
│   ├── approvals/
│   ├── evidence/
│   ├── integration/
│   ├── persistence/
│   ├── queries/
│   ├── projections/
│   ├── events/
│   ├── offline/
│   ├── synchronisation/
│   ├── concurrency/
│   ├── distributed/
│   ├── federation/
│   ├── resilience/
│   ├── recovery/
│   ├── security/
│   ├── privacy/
│   ├── compliance/
│   ├── interoperability/
│   ├── compatibility/
│   ├── migration/
│   ├── performance_engineering/
│   └── verification/
│
├── config/
├── schemas/
├── reference_data/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

This represents the proposed mature architecture.

Directories and source files shall be introduced as substantive capabilities are implemented. Empty modules and placeholder implementations shall not be created merely to reproduce the directory tree.

Every module directory shall contain its applicable module declaration.

### Part V — Foundations and public institutional administration

### 8\. Foundation

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── revisions.rs
├── errors.rs
├── results.rs
├── invariants.rs
├── fiscal_quantities.rs
├── fiscal_amounts.rs
├── validity_intervals.rs
├── effective_dates.rs
├── provenance.rs
├── authority_receipts.rs
└── validation.rs
```

Common shall remain authoritative for reusable monetary representations, currencies, calendars, mathematical operations and measurement units.

Public Finance shall introduce public-sector-specific semantics without recreating these foundations.

### 9\. Context

```text
src/context/
├── mod.rs
├── book_context.rs
├── organisation_context.rs
├── government_context.rs
├── institutional_context.rs
├── jurisdiction_context.rs
├── fiscal_period_context.rs
├── appropriation_context.rs
├── fund_context.rs
├── programme_context.rs
├── actor_context.rs
├── authority_context.rs
└── validation.rs
```

Every operation shall preserve its applicable Book, organisation, government institution and fiscal authority.

### 10\. Public institutions

```text
src/institutions/
├── mod.rs
├── institution_reference.rs
├── institutional_identity.rs
├── institutional_classification.rs
├── institutional_mandate.rs
├── institutional_revision.rs
├── budgetary_units/
│   ├── ministry_reference.rs
│   ├── department_reference.rs
│   ├── agency_reference.rs
│   └── spending_unit.rs
├── extrabudgetary_units/
│   ├── unit_reference.rs
│   └── fiscal_relationship.rs
├── public_corporations/
│   ├── corporation_reference.rs
│   └── government_control_evidence.rs
├── social_security_units/
│   └── institution_reference.rs
├── institutional_boundary.rs
├── institutional_history.rs
└── verification.rs
```

Public Finance shall classify institutions for fiscal administration and statistical reporting.

It shall not duplicate the underlying organisation registry.

### 11\. Government structure

```text
src/government_structure/
├── mod.rs
├── government_reference.rs
├── government_level.rs
├── government_relationship.rs
├── constitutional_structure_reference.rs
├── central_government.rs
├── federal_government.rs
├── state_government.rs
├── provincial_government.rs
├── local_government.rs
├── autonomous_authority.rs
├── special_administrative_region.rs
├── fiscal_responsibility_assignment.rs
└── verification.rs
```

These shall be extensible institutional profiles rather than a closed enumeration.

### 12\. Fiscal jurisdictions

```text
src/fiscal_jurisdictions/
├── mod.rs
├── jurisdiction_reference.rs
├── fiscal_territory.rs
├── revenue_jurisdiction.rs
├── expenditure_jurisdiction.rs
├── borrowing_jurisdiction.rs
├── overlapping_jurisdictions.rs
├── cross_border_relationship.rs
├── jurisdiction_applicability.rs
└── verification.rs
```

Common Jurisdiction shall provide reusable jurisdiction definitions.

### 13\. Fiscal authority

```text
src/fiscal_authority/
├── mod.rs
├── authority_definition.rs
├── authority_reference.rs
├── authority_revision.rs
├── authority_scope.rs
├── authority_hierarchy.rs
├── legislative_authority.rs
├── executive_authority.rs
├── treasury_authority.rs
├── accounting_officer_authority.rs
├── delegated_spending_authority.rs
├── delegation/
│   ├── delegation_record.rs
│   ├── delegation_scope.rs
│   ├── delegation_limit.rs
│   ├── delegation_expiry.rs
│   └── delegation_revocation.rs
├── authority_conflict.rs
├── authority_validation.rs
└── verification.rs
```

Authentication or administrative access shall not independently establish statutory spending authority.

### 14\. Legislation

```text
src/legislation/
├── mod.rs
├── legislation_reference.rs
├── legislative_instrument.rs
├── appropriation_act_reference.rs
├── finance_act_reference.rs
├── public_finance_act_reference.rs
├── revenue_act_reference.rs
├── borrowing_act_reference.rs
├── statutory_instrument_reference.rs
├── constitutional_requirement.rs
├── legislative_amendment.rs
├── effective_date_resolution.rs
├── legal_precedence.rs
├── legislative_evidence.rs
└── verification.rs
```

Legislative requirements shall be effective-dated and provenance-validated.

The system shall not invent legal authority from an unverified document or user assertion.

### Part VI — Fiscal policies, calendars and classifications

### 15\. Fiscal policies

```text
src/fiscal_policies/
├── mod.rs
├── policy_definition.rs
├── policy_registry.rs
├── policy_revision.rs
├── policy_applicability.rs
├── policy_precedence.rs
├── revenue_policy.rs
├── expenditure_policy.rs
├── borrowing_policy.rs
├── transfer_policy.rs
├── public_investment_policy.rs
├── fiscal_reserve_policy.rs
├── fiscal_disclosure_policy.rs
├── emergency_finance_policy.rs
└── verification.rs
```

### 16\. Fiscal calendar

```text
src/fiscal_calendar/
├── mod.rs
├── fiscal_year_reference.rs
├── budget_cycle.rs
├── budget_preparation_calendar.rs
├── legislative_calendar_reference.rs
├── appropriation_validity.rs
├── reporting_calendar.rs
├── expenditure_deadline.rs
├── supplementary_period.rs
├── carry_forward_period.rs
└── verification.rs
```

Common Calendar shall remain responsible for date calculations.

Public Finance shall define statutory fiscal deadlines and applicable fiscal cycles.

### 17\. Public finance classifications

```text
src/classifications/
├── mod.rs
├── classification_registry_reference.rs
├── administrative/
│   ├── ministry_classification.rs
│   ├── department_classification.rs
│   ├── vote_classification.rs
│   └── spending_unit_classification.rs
├── economic/
│   ├── revenue_classification.rs
│   ├── expense_classification.rs
│   ├── asset_classification.rs
│   ├── liability_classification.rs
│   └── financing_classification.rs
├── functional/
│   ├── cofog_reference.rs
│   └── national_function_mapping.rs
├── programme/
│   ├── programme_classification.rs
│   ├── subprogramme_classification.rs
│   └── activity_classification.rs
├── funding/
│   ├── fund_classification.rs
│   ├── funding_source_classification.rs
│   └── donor_classification.rs
├── geographical/
│   ├── region_reference.rs
│   └── expenditure_location.rs
├── statistical/
│   ├── gfs_classification_reference.rs
│   ├── institutional_sector_mapping.rs
│   └── transaction_classification_mapping.rs
├── crosswalks/
│   ├── accounting_mapping.rs
│   ├── budget_mapping.rs
│   └── statistical_mapping.rs
└── verification.rs
```

The same expenditure may simultaneously have administrative, economic, functional, programme, geographical and funding classifications.

These dimensions shall not require separate financial postings.

### Part VII — Public funds

### 18\. Statutory public fund governance

```text
src/public_funds/
├── mod.rs
├── fund_reference.rs
├── fund_mandate.rs
├── fund_authority.rs
├── fund_revision.rs
├── fund_purpose.rs
├── fund_restrictions.rs
├── fund_eligibility.rs
├── fund_administrator_reference.rs
├── categories/
│   ├── consolidated_revenue_fund.rs
│   ├── general_fund.rs
│   ├── special_revenue_fund.rs
│   ├── capital_fund.rs
│   ├── contingency_fund.rs
│   ├── trust_fund.rs
│   ├── sinking_fund.rs
│   ├── stabilisation_fund.rs
│   ├── revolving_fund.rs
│   └── custom_fund.rs
├── revenue_assignment.rs
├── expenditure_eligibility.rs
├── interfund_authority.rs
├── fund_establishment.rs
├── fund_closure.rs
├── accounting_reference.rs
└── reconciliation.rs
```

Accounting shall own the fund's financial records.

Public Finance shall determine whether a proposed use of public resources is permitted by the fund's statutory mandate.

### Part VIII — Fiscal strategy and macro-fiscal administration

### 19\. Fiscal strategy

```text
src/fiscal_strategy/
├── mod.rs
├── fiscal_strategy.rs
├── strategy_revision.rs
├── fiscal_objectives.rs
├── revenue_objectives.rs
├── expenditure_objectives.rs
├── debt_objectives.rs
├── fiscal_balance_objectives.rs
├── public_investment_priorities.rs
├── fiscal_adjustment_strategy.rs
├── fiscal_consolidation_strategy.rs
├── fiscal_stimulus_scenario.rs
├── strategy_approval.rs
└── verification.rs
```

### 20\. Macro-fiscal infrastructure

```text
src/macro_fiscal/
├── mod.rs
├── economic_context.rs
├── economic_data_reference.rs
├── assumptions/
│   ├── gdp_assumption.rs
│   ├── inflation_assumption.rs
│   ├── exchange_rate_assumption.rs
│   ├── interest_rate_assumption.rs
│   ├── employment_assumption.rs
│   ├── population_assumption.rs
│   └── commodity_price_assumption.rs
├── forecasts/
│   ├── economic_forecast_reference.rs
│   ├── revenue_forecast_reference.rs
│   ├── expenditure_forecast_reference.rs
│   └── financing_forecast_reference.rs
├── scenarios/
│   ├── baseline_scenario.rs
│   ├── adverse_scenario.rs
│   ├── favourable_scenario.rs
│   ├── commodity_shock.rs
│   ├── inflation_shock.rs
│   ├── exchange_rate_shock.rs
│   └── growth_shock.rs
├── forecast_revision.rs
├── assumption_provenance.rs
├── uncertainty_reference.rs
└── verification.rs
```

Analytics, Statistics, Financial Mathematics and Market Data shall provide applicable reusable calculations and observations.

Public Finance shall define the fiscal meaning and applicability of those results.

### 21\. Fiscal frameworks

```text
src/fiscal_frameworks/
├── mod.rs
├── framework_definition.rs
├── framework_revision.rs
├── annual_fiscal_framework.rs
├── medium_term_fiscal_framework.rs
├── medium_term_budget_framework.rs
├── medium_term_expenditure_framework.rs
├── long_term_fiscal_framework.rs
├── rolling_framework.rs
├── resource_envelope_reference.rs
├── expenditure_ceiling_reference.rs
├── fiscal_target_reference.rs
└── verification.rs
```

Planning horizons shall be configurable rather than restricted to three-year or five-year frameworks.

### 22\. Fiscal rules

```text
src/fiscal_rules/
├── mod.rs
├── fiscal_rule.rs
├── fiscal_rule_revision.rs
├── rule_applicability.rs
├── debt_rules/
│   ├── debt_ceiling.rs
│   └── debt_ratio_rule.rs
├── balance_rules/
│   ├── deficit_ceiling.rs
│   ├── primary_balance_rule.rs
│   └── structural_balance_rule.rs
├── expenditure_rules/
│   ├── expenditure_growth_rule.rs
│   └── expenditure_ceiling_rule.rs
├── revenue_rules/
│   └── revenue_allocation_rule.rs
├── escape_clauses/
│   ├── escape_clause_definition.rs
│   ├── activation_authority.rs
│   ├── temporary_suspension.rs
│   └── return_path.rs
├── rule_evaluation.rs
├── rule_breach.rs
├── corrective_requirement.rs
└── verification.rs
```

No universal debt-to-GDP ratio, deficit ceiling or expenditure growth limit shall be hardcoded.

### 23\. Fiscal sustainability

```text
src/fiscal_sustainability/
├── mod.rs
├── sustainability_context.rs
├── debt_dynamics_reference.rs
├── primary_balance_reference.rs
├── financing_requirement_reference.rs
├── debt_service_capacity.rs
├── long_term_expenditure_reference.rs
├── demographic_exposure.rs
├── pension_exposure_reference.rs
├── climate_exposure_reference.rs
├── intergenerational_obligations.rs
├── stress_test_reference.rs
├── sustainability_scenario.rs
├── assumption_validation.rs
└── verification.rs
```

### 24\. Fiscal space

```text
src/fiscal_space/
├── mod.rs
├── fiscal_space_definition.rs
├── revenue_capacity_reference.rs
├── expenditure_flexibility.rs
├── mandatory_expenditure_reference.rs
├── borrowing_headroom_reference.rs
├── reserve_availability_reference.rs
├── financing_constraints.rs
├── policy_tradeoff_scenario.rs
├── fiscal_space_result_reference.rs
└── verification.rs
```

Fiscal space estimates shall not constitute legal authority to spend.

### Part IX — Budget preparation and legislative authorisation

### 25\. Resource envelopes

```text
src/resource_envelopes/
├── mod.rs
├── resource_envelope.rs
├── envelope_revision.rs
├── domestic_revenue_reference.rs
├── external_grant_reference.rs
├── financing_reference.rs
├── restricted_resource_reference.rs
├── available_resource_projection.rs
├── ministry_envelope.rs
├── sector_envelope.rs
├── programme_envelope.rs
├── envelope_approval.rs
└── reconciliation.rs
```

### 26\. Budget preparation

```text
src/budget_preparation/
├── mod.rs
├── preparation_cycle.rs
├── budget_call_circular.rs
├── budget_submission_requirement.rs
├── ministry_submission.rs
├── departmental_submission.rs
├── programme_submission.rs
├── recurrent_budget_reference.rs
├── capital_budget_reference.rs
├── baseline_expenditure_reference.rs
├── new_policy_proposal.rs
├── mandatory_expenditure_reference.rs
├── budget_negotiation.rs
├── budget_hearing.rs
├── executive_budget_proposal.rs
├── legislative_submission.rs
└── verification.rs
```

Budgeting shall own the underlying budget calculations and scenarios.

### 27\. Budget authorisation

```text
src/budget_authorisation/
├── mod.rs
├── budget_authorisation.rs
├── authorisation_revision.rs
├── legislative_budget_reference.rs
├── legislative_approval.rs
├── approved_budget_reference.rs
├── appropriation_act_reference.rs
├── vote_authorisation.rs
├── programme_authorisation.rs
├── funding_source_authorisation.rs
├── effective_date.rs
├── authorisation_conditions.rs
├── authorisation_publication.rs
├── authorisation_expiry.rs
└── verification.rs
```

A proposed budget shall never be treated as an approved statutory spending authority.

### Part X — Appropriations and spending authority

### 28\. Appropriation governance

```text
src/appropriations/
├── mod.rs
├── foundation/
│   ├── appropriation_reference.rs
│   ├── appropriation_authority.rs
│   ├── appropriation_revision.rs
│   └── appropriation_classification.rs
├── legislative/
│   ├── appropriation_act_reference.rs
│   ├── vote_authority.rs
│   ├── programme_authority.rs
│   └── statutory_expenditure_authority.rs
├── categories/
│   ├── annual_appropriation.rs
│   ├── standing_appropriation.rs
│   ├── multi_year_appropriation.rs
│   ├── special_appropriation.rs
│   ├── supplementary_appropriation.rs
│   └── emergency_appropriation.rs
├── restrictions/
│   ├── purpose_restriction.rs
│   ├── institutional_restriction.rs
│   ├── fund_restriction.rs
│   ├── geographic_restriction.rs
│   ├── time_restriction.rs
│   └── funding_source_restriction.rs
├── lifecycle/
│   ├── establishment.rs
│   ├── amendment.rs
│   ├── suspension.rs
│   ├── lapse.rs
│   ├── cancellation.rs
│   └── carry_forward_authority.rs
├── budget_control_reference.rs
├── commitment_authority.rs
├── expenditure_authority.rs
├── authority_validation.rs
└── reconciliation.rs
```

### 28.1 Separation from Budgeting

Public Finance answers:

> Is this institution legally authorised to incur this expenditure for this purpose?

Budgeting answers:

> Is sufficient authorised budget capacity available?

Treasury answers:

> Is sufficient applicable cash or financing available?

Accounting answers:

> How must the resulting financial event be recognised?

Ledger Core ensures the authoritative financial posting remains correct.

These questions must not be conflated.

### 29\. Appropriation control illustration

### Public appropriation control

Illustrative amounts in a single reporting currency

Original appropriation

Supplementary authority

Net authorised transfers

Outstanding commitments

Recognised budget expenditure

Revised appropriation

### 1,200,000

Uncommitted authority

### 550,000

● Expenditure● Commitments● Available

Simplified control illustration. Production calculations belong to Budgeting and must use exact monetary arithmetic and authoritative evidence.

Outstanding commitments must exclude amounts already converted into expenditure under the applicable budget basis.

### 30\. Supplementary budgets

```text
src/supplementary_budgets/
├── mod.rs
├── supplementary_budget_request.rs
├── justification.rs
├── revised_resource_envelope.rs
├── additional_expenditure_requirement.rs
├── financing_requirement_reference.rs
├── legislative_authorisation.rs
├── supplementary_appropriation_reference.rs
├── effective_date.rs
├── publication_reference.rs
└── reconciliation.rs
```

### 31\. Virements

```text
src/virements/
├── mod.rs
├── virement_request.rs
├── source_appropriation_reference.rs
├── destination_appropriation_reference.rs
├── transfer_authority.rs
├── transfer_restrictions.rs
├── protected_expenditure.rs
├── cross_vote_transfer.rs
├── within_vote_transfer.rs
├── virement_approval.rs
├── budget_movement_receipt.rs
└── reconciliation.rs
```

An appropriation transfer must preserve the applicable statutory resource envelope unless separately authorised.

### 32\. Warrants

```text
src/warrants/
├── mod.rs
├── warrant.rs
├── warrant_identity.rs
├── warrant_revision.rs
├── warrant_authority.rs
├── general_warrant.rs
├── special_warrant.rs
├── expenditure_warrant.rs
├── warrant_scope.rs
├── warrant_validity.rs
├── warrant_amendment.rs
├── warrant_revocation.rs
└── verification.rs
```

### 33\. Allotments

```text
src/allotments/
├── mod.rs
├── allotment_reference.rs
├── allotment_authority.rs
├── allotment_schedule.rs
├── institutional_allotment.rs
├── programme_allotment.rs
├── periodic_allotment.rs
├── allotment_release.rs
├── allotment_withdrawal.rs
├── allotment_revision.rs
├── budget_control_receipt.rs
└── reconciliation.rs
```

### 34\. Expenditure ceilings

```text
src/expenditure_ceilings/
├── mod.rs
├── ceiling_definition.rs
├── ceiling_revision.rs
├── institutional_ceiling.rs
├── sector_ceiling.rs
├── programme_ceiling.rs
├── recurrent_expenditure_ceiling.rs
├── capital_expenditure_ceiling.rs
├── borrowing_related_ceiling.rs
├── ceiling_authority.rs
├── ceiling_breach.rs
└── verification.rs
```

### Part XI — Public expenditure execution

### 35\. Budget execution

```text
src/budget_execution/
├── mod.rs
├── execution_context.rs
├── execution_plan.rs
├── spending_unit_reference.rs
├── spending_authority.rs
├── execution_stage.rs
├── commitment_reference.rs
├── obligation_reference.rs
├── expenditure_reference.rs
├── settlement_reference.rs
├── execution_exception.rs
├── execution_status.rs
├── execution_history.rs
└── reconciliation.rs
```

### 36\. Expenditure control

```text
src/expenditure_control/
├── mod.rs
├── expenditure_request.rs
├── expenditure_classification.rs
├── statutory_authority_validation.rs
├── appropriation_validation.rs
├── allotment_validation.rs
├── fund_purpose_validation.rs
├── spending_officer_validation.rs
├── budget_availability_reference.rs
├── cash_availability_reference.rs
├── procurement_compliance_reference.rs
├── expenditure_exception.rs
├── exception_authority.rs
├── expenditure_control_receipt.rs
└── verification.rs
```

### 37\. Commitment governance

```text
src/commitments/
├── mod.rs
├── commitment_reference.rs
├── commitment_authority.rs
├── commitment_classification.rs
├── pre_commitment_requirement.rs
├── contractual_commitment_reference.rs
├── multi_year_commitment.rs
├── commitment_amendment.rs
├── commitment_release.rs
├── commitment_conversion_reference.rs
├── commitment_expiry.rs
├── outstanding_commitment_reference.rs
└── reconciliation.rs
```

Budgeting shall remain authoritative for reservation and commitment amounts.

Public Finance shall administer their statutory validity.

### 38\. Expenditure verification

```text
src/expenditure_verification/
├── mod.rs
├── verification_requirement.rs
├── goods_receipt_reference.rs
├── service_completion_reference.rs
├── invoice_reference.rs
├── contract_reference.rs
├── delivery_acceptance_reference.rs
├── expenditure_certification.rs
├── accounting_officer_certification.rs
├── duplicate_expenditure_check.rs
├── settlement_authorisation_reference.rs
└── verification.rs
```

### 39\. Expenditure arrears

```text
src/expenditure_arrears/
├── mod.rs
├── arrears_definition.rs
├── arrears_classification.rs
├── obligation_reference.rs
├── due_date_reference.rs
├── overdue_status.rs
├── arrears_ageing_reference.rs
├── arrears_stock_reference.rs
├── arrears_accumulation_signal.rs
├── arrears_clearance_strategy.rs
├── arrears_prevention_requirement.rs
├── disputed_obligation_reference.rs
└── reconciliation.rs
```

Payables shall own supplier obligations and their settlement status.

Public Finance shall own government arrears classification, monitoring and fiscal clearance strategies.

### 40\. End-to-end expenditure lifecycle

Legislative appropriation

Public Finance establishes statutory authority

Budget reservation

Budgeting reserves authorised capacity

Procurement

Procurement administers the sourcing process

Contract and purchase

Contracts and Purchases establish applicable obligations

Delivery verification

Operational evidence confirms receipt or completion

Liability recognition

Payables and Accounting recognise the applicable obligation

Financial settlement

Treasury coordinates authorised settlement

Authoritative recording

Ledger Core preserves committed financial effects

Fiscal reconciliation

Public Finance reconciles authority, execution and outcomes

The exact ordering of recognition and settlement shall depend on the applicable accounting and operational facts. Recognition may occur before cash settlement.

### Part XII — Emergency and contingency finance

### 41\. Emergency finance

```text
src/emergency_finance/
├── mod.rs
├── emergency_finance_context.rs
├── emergency_declaration_reference.rs
├── emergency_authority.rs
├── emergency_expenditure_requirement.rs
├── exceptional_procurement_reference.rs
├── emergency_funding_reference.rs
├── temporary_authority.rs
├── emergency_authority_expiry.rs
├── retrospective_review.rs
├── legislative_notification.rs
└── verification.rs
```

Emergency authority shall be explicit, limited, traceable and subject to applicable review.

It must not become a mechanism for bypassing ordinary financial controls indefinitely.

### 42\. Contingency reserves

```text
src/contingency_reserves/
├── mod.rs
├── reserve_reference.rs
├── reserve_mandate.rs
├── reserve_eligibility.rs
├── reserve_drawdown_request.rs
├── reserve_drawdown_authority.rs
├── reserve_replenishment_requirement.rs
├── reserve_balance_reference.rs
├── reserve_utilisation_reference.rs
└── reconciliation.rs
```

### Part XIII — Public revenue administration

### 43\. Public revenue

```text
src/public_revenue/
├── mod.rs
├── revenue_source.rs
├── revenue_source_revision.rs
├── revenue_authority.rs
├── revenue_classification.rs
├── revenue_assignment.rs
├── collecting_institution_reference.rs
├── revenue_assessment_reference.rs
├── revenue_receivable_reference.rs
├── revenue_receipt_reference.rs
├── revenue_refund_reference.rs
├── revenue_adjustment_reference.rs
├── revenue_writeoff_authority.rs
├── revenue_remission_authority.rs
├── revenue_accounting_reference.rs
└── reconciliation.rs
```

### 44\. Revenue mobilisation

```text
src/revenue_mobilisation/
├── mod.rs
├── mobilisation_strategy.rs
├── revenue_target.rs
├── revenue_capacity_reference.rs
├── collection_performance.rs
├── revenue_gap_reference.rs
├── collection_efficiency_reference.rs
├── revenue_forecast_reference.rs
├── revenue_concentration.rs
├── revenue_leakage_signal.rs
├── mobilisation_measure.rs
└── verification.rs
```

### 45\. Tax revenue coordination

```text
src/tax_revenue_coordination/
├── mod.rs
├── tax_authority_reference.rs
├── tax_revenue_classification.rs
├── income_tax_reference.rs
├── corporate_tax_reference.rs
├── consumption_tax_reference.rs
├── customs_duty_reference.rs
├── excise_duty_reference.rs
├── property_tax_reference.rs
├── resource_tax_reference.rs
├── tax_assessment_reference.rs
├── tax_collection_reference.rs
├── tax_refund_reference.rs
├── tax_arrears_reference.rs
├── tax_gap_reference.rs
└── reconciliation.rs
```

Taxation shall remain responsible for tax rules, rates, assessments and calculations.

### 46\. Non-tax revenue

```text
src/non_tax_revenue/
├── mod.rs
├── revenue_category.rs
├── fees/
│   ├── licence_fee_reference.rs
│   ├── registration_fee_reference.rs
│   └── administrative_fee_reference.rs
├── service_charges/
│   ├── utility_charge_reference.rs
│   ├── public_service_charge_reference.rs
│   └── user_charge_reference.rs
├── penalties/
│   ├── fine_reference.rs
│   └── statutory_penalty_reference.rs
├── property_income/
│   ├── rent_reference.rs
│   ├── dividend_reference.rs
│   └── interest_reference.rs
├── concession_income_reference.rs
├── royalty_reference.rs
├── revenue_authority.rs
└── reconciliation.rs
```

The classification of revenue must reflect applicable statistical and accounting rules rather than simply the name of the charge.

### 47\. Natural resource revenue

```text
src/natural_resource_revenue/
├── mod.rs
├── resource_reference.rs
├── resource_revenue_authority.rs
├── extraction_royalty_reference.rs
├── production_sharing_reference.rs
├── resource_rent_reference.rs
├── concession_revenue_reference.rs
├── mining_revenue_reference.rs
├── petroleum_revenue_reference.rs
├── forestry_revenue_reference.rs
├── fisheries_revenue_reference.rs
├── commodity_exposure_reference.rs
├── resource_revenue_forecast.rs
├── stabilisation_requirement.rs
└── reconciliation.rs
```

### Part XIV — Intergovernmental fiscal relationships

### 48\. Revenue sharing

```text
src/revenue_sharing/
├── mod.rs
├── sharing_agreement_reference.rs
├── sharing_authority.rs
├── sharing_formula_definition.rs
├── eligible_revenue_base.rs
├── participating_government.rs
├── allocation_driver.rs
├── allocation_result.rs
├── distribution_schedule.rs
├── adjustment_requirement.rs
├── distribution_receipt.rs
└── reconciliation.rs
```

### 49\. Fiscal transfers

```text
src/fiscal_transfers/
├── mod.rs
├── transfer_authority.rs
├── transfer_reference.rs
├── transfer_classification.rs
├── unconditional_transfer.rs
├── conditional_transfer.rs
├── earmarked_transfer.rs
├── matching_transfer.rs
├── capital_transfer.rs
├── recurrent_transfer.rs
├── emergency_transfer.rs
├── transfer_eligibility.rs
├── transfer_conditions.rs
├── transfer_release_requirement.rs
├── utilisation_evidence.rs
├── unspent_transfer_reference.rs
└── reconciliation.rs
```

### 50\. Intergovernmental finance

```text
src/intergovernmental_finance/
├── mod.rs
├── fiscal_relationship.rs
├── relationship_revision.rs
├── expenditure_responsibility.rs
├── revenue_assignment.rs
├── shared_revenue_reference.rs
├── transfer_dependency.rs
├── intergovernmental_agreement.rs
├── fiscal_coordination_requirement.rs
├── fiscal_dispute.rs
├── fiscal_dispute_resolution.rs
└── verification.rs
```

### 51\. Fiscal equalisation

```text
src/fiscal_equalisation/
├── mod.rs
├── equalisation_policy.rs
├── equalisation_formula.rs
├── equalisation_population.rs
├── fiscal_capacity/
│   ├── revenue_capacity_reference.rs
│   ├── taxable_base_reference.rs
│   └── own_source_revenue_reference.rs
├── expenditure_needs/
│   ├── population_reference.rs
│   ├── poverty_reference.rs
│   ├── geographic_cost_reference.rs
│   ├── infrastructure_gap_reference.rs
│   └── service_delivery_need.rs
├── allocation/
│   ├── allocation_weight.rs
│   ├── allocation_constraint.rs
│   ├── allocation_result.rs
│   └── allocation_reconciliation.rs
├── formula_revision.rs
├── transitional_arrangement.rs
└── verification.rs
```

### 51.1 Illustrative equalisation model

### Intergovernmental allocation illustration

Total distributable resources

Population weighting

50%

Fiscal need weighting: 50%

Region A

3,500,000

Region B

3,000,000

Region C

3,500,000

Synthetic example. Actual allocation formulas must be legally authorised, versioned and independently reproducible.

### 52\. Fiscal decentralisation

```text
src/decentralisation/
├── mod.rs
├── decentralisation_framework.rs
├── devolved_function.rs
├── delegated_revenue_authority.rs
├── delegated_expenditure_authority.rs
├── local_fiscal_autonomy.rs
├── unfunded_mandate_signal.rs
├── decentralised_resource_requirement.rs
├── local_borrowing_authority.rs
└── verification.rs
```

### Part XV — Grants, development assistance and social expenditure

### 53\. Public grants

```text
src/grants/
├── mod.rs
├── grant_authority.rs
├── grant_programme.rs
├── grant_agreement_reference.rs
├── grant_eligibility.rs
├── grant_award_reference.rs
├── grant_conditions.rs
├── grant_release_requirement.rs
├── matching_fund_requirement.rs
├── eligible_expenditure.rs
├── grant_utilisation_reference.rs
├── grant_performance_evidence.rs
├── unspent_grant_reference.rs
├── grant_recovery_requirement.rs
└── reconciliation.rs
```

### 54\. Development assistance

```text
src/development_assistance/
├── mod.rs
├── development_partner_reference.rs
├── assistance_programme.rs
├── bilateral_assistance.rs
├── multilateral_assistance.rs
├── budget_support.rs
├── project_support.rs
├── technical_assistance.rs
├── in_kind_assistance.rs
├── donor_commitment_reference.rs
├── disbursement_reference.rs
├── counterpart_funding_reference.rs
├── donor_reporting_requirement.rs
└── reconciliation.rs
```

### 55\. Subsidies

```text
src/subsidies/
├── mod.rs
├── subsidy_policy.rs
├── subsidy_programme.rs
├── subsidy_authority.rs
├── subsidy_classification.rs
├── eligibility/
│   ├── beneficiary_eligibility.rs
│   ├── institutional_eligibility.rs
│   └── product_eligibility.rs
├── categories/
│   ├── agricultural_subsidy.rs
│   ├── energy_subsidy.rs
│   ├── transport_subsidy.rs
│   ├── housing_subsidy.rs
│   └── industrial_subsidy.rs
├── subsidy_entitlement_reference.rs
├── subsidy_expenditure_reference.rs
├── subsidy_fiscal_cost_reference.rs
├── subsidy_leakage_signal.rs
├── subsidy_reform_scenario.rs
└── verification.rs
```

### 56\. Social protection

```text
src/social_protection/
├── mod.rs
├── social_programme_reference.rs
├── statutory_entitlement_reference.rs
├── beneficiary_eligibility_reference.rs
├── social_assistance_reference.rs
├── unemployment_support_reference.rs
├── disability_support_reference.rs
├── child_support_reference.rs
├── elderly_support_reference.rs
├── food_assistance_reference.rs
├── benefit_expenditure_reference.rs
├── coverage_measure.rs
├── programme_fiscal_exposure.rs
└── reconciliation.rs
```

Public Finance shall own the fiscal administration of these programmes.

Specialised benefit, pension and insurance calculations shall remain with their applicable authorities.

### Part XVI — Public programmes and service delivery

### 57\. Public programmes

```text
src/public_programmes/
├── mod.rs
├── programme.rs
├── programme_identity.rs
├── programme_revision.rs
├── programme_mandate.rs
├── programme_objective.rs
├── subprogramme.rs
├── programme_activity.rs
├── programme_owner_reference.rs
├── programme_budget_reference.rs
├── programme_funding_reference.rs
├── programme_expenditure_reference.rs
├── programme_performance_reference.rs
├── programme_evaluation.rs
└── verification.rs
```

### 58\. Service delivery

```text
src/service_delivery/
├── mod.rs
├── service_definition.rs
├── service_delivery_unit.rs
├── service_population.rs
├── service_standard.rs
├── resource_input_reference.rs
├── service_output.rs
├── service_outcome.rs
├── service_coverage.rs
├── service_quality_reference.rs
├── unit_cost_reference.rs
├── resource_delivery_gap.rs
├── geographic_service_gap.rs
└── verification.rs
```

### 59\. Performance budgeting

```text
src/performance_budgeting/
├── mod.rs
├── performance_framework.rs
├── performance_indicator.rs
├── indicator_definition.rs
├── performance_target.rs
├── baseline_measure.rs
├── output_measure.rs
├── outcome_measure.rs
├── impact_measure_reference.rs
├── programme_cost_reference.rs
├── efficiency_measure.rs
├── effectiveness_measure.rs
├── performance_budget_reference.rs
├── performance_variance.rs
└── verification.rs
```

Public expenditure shall be evaluated not only by how much was spent but also by the public resources and outcomes delivered.

### Part XVII — Public investment and infrastructure

### 60\. Public investment governance

```text
src/public_investment/
├── mod.rs
├── investment_proposal.rs
├── investment_mandate.rs
├── strategic_alignment.rs
├── appraisal/
│   ├── feasibility_reference.rs
│   ├── economic_appraisal_reference.rs
│   ├── social_appraisal_reference.rs
│   ├── environmental_appraisal_reference.rs
│   ├── cost_benefit_reference.rs
│   └── sensitivity_reference.rs
├── selection/
│   ├── selection_criteria.rs
│   ├── prioritisation.rs
│   ├── affordability_reference.rs
│   └── selection_authority.rs
├── implementation/
│   ├── project_reference.rs
│   ├── funding_authority.rs
│   ├── implementation_progress_reference.rs
│   └── cost_overrun_signal.rs
├── completion/
│   ├── completion_evidence.rs
│   ├── asset_handover_reference.rs
│   └── post_completion_evaluation.rs
├── investment_pipeline.rs
└── verification.rs
```

Projects shall own project execution. Finance and Common shall own reusable financial and economic appraisal calculations.

### 61\. Capital programmes

```text
src/capital_programmes/
├── mod.rs
├── capital_programme.rs
├── capital_budget_reference.rs
├── infrastructure_pipeline.rs
├── multi_year_funding_requirement.rs
├── capital_commitment_reference.rs
├── construction_progress_reference.rs
├── capital_expenditure_reference.rs
├── lifecycle_cost_reference.rs
├── maintenance_funding_requirement.rs
└── reconciliation.rs
```

### 62\. Public-private partnerships

```text
src/public_private_partnerships/
├── mod.rs
├── partnership_reference.rs
├── partnership_classification.rs
├── public_sector_mandate.rs
├── appraisal/
│   ├── affordability_reference.rs
│   ├── value_for_money_reference.rs
│   ├── public_sector_comparator_reference.rs
│   └── risk_allocation_reference.rs
├── contractual/
│   ├── contract_reference.rs
│   ├── concession_reference.rs
│   ├── performance_requirement.rs
│   └── government_support_reference.rs
├── fiscal_exposure/
│   ├── direct_obligation_reference.rs
│   ├── availability_payment_reference.rs
│   ├── minimum_revenue_guarantee_reference.rs
│   ├── termination_exposure_reference.rs
│   └── contingent_liability_reference.rs
├── monitoring/
│   ├── performance_evidence.rs
│   ├── renegotiation_requirement.rs
│   └── fiscal_exposure_revision.rs
├── expiry_reference.rs
├── asset_reversion_reference.rs
└── verification.rs
```

Public Finance shall not duplicate the Contracts or Partnerships domain.

### 63\. Concessions

```text
src/concessions/
├── mod.rs
├── concession_reference.rs
├── concession_authority.rs
├── concession_mandate.rs
├── public_resource_reference.rs
├── concession_revenue_reference.rs
├── government_obligation_reference.rs
├── concession_performance_reference.rs
├── concession_expiry.rs
├── renewal_authority.rs
└── reconciliation.rs
```

### Part XVIII — Public procurement and contract governance

### 64\. Public procurement governance

```text
src/public_procurement_governance/
├── mod.rs
├── procurement_policy_reference.rs
├── procurement_authority.rs
├── procurement_threshold_reference.rs
├── procurement_plan_reference.rs
├── appropriation_requirement.rs
├── competitive_procurement_requirement.rs
├── exceptional_procurement_authority.rs
├── conflict_of_interest_requirement.rs
├── procurement_disclosure_requirement.rs
├── procurement_complaint_reference.rs
├── contract_award_reference.rs
├── procurement_performance_reference.rs
└── verification.rs
```

Procurement shall remain authoritative for tendering, supplier selection, evaluation and award execution.

### 65\. Public contract governance

```text
src/public_contract_governance/
├── mod.rs
├── public_contract_reference.rs
├── contract_authority.rs
├── fiscal_commitment_reference.rs
├── multi_year_obligation_reference.rs
├── contract_variation_authority.rs
├── price_adjustment_reference.rs
├── performance_security_reference.rs
├── contract_completion_reference.rs
├── contract_disclosure_requirement.rs
└── reconciliation.rs
```

### Part XIX — Public assets and natural resources

### 66\. Public asset governance

```text
src/public_assets/
├── mod.rs
├── asset_reference.rs
├── public_asset_classification.rs
├── public_asset_mandate.rs
├── custodial_authority.rs
├── acquisition_authority.rs
├── public_use_restriction.rs
├── asset_transfer_authority.rs
├── disposal_authority.rs
├── asset_utilisation_reference.rs
├── asset_condition_reference.rs
├── asset_valuation_reference.rs
├── asset_maintenance_requirement.rs
└── reconciliation.rs
```

Assets shall own the asset register and applicable valuation and depreciation responsibilities.

### 67\. Public land

```text
src/public_land/
├── mod.rs
├── land_reference.rs
├── public_land_classification.rs
├── land_custody_reference.rs
├── land_use_mandate.rs
├── land_allocation_authority.rs
├── lease_reference.rs
├── land_revenue_reference.rs
├── land_disposal_authority.rs
├── public_interest_restriction.rs
└── verification.rs
```

### 68\. Natural resources

```text
src/natural_resources/
├── mod.rs
├── resource_reference.rs
├── resource_ownership_reference.rs
├── resource_classification.rs
├── extraction_authority_reference.rs
├── resource_reserve_reference.rs
├── resource_depletion_reference.rs
├── resource_valuation_reference.rs
├── resource_revenue_reference.rs
├── restoration_obligation_reference.rs
├── intergenerational_resource_policy.rs
└── verification.rs
```

### Part XX — Public enterprises and sovereign funds

### 69\. Public enterprises

```text
src/public_enterprises/
├── mod.rs
├── enterprise_reference.rs
├── government_ownership_reference.rs
├── government_control_evidence.rs
├── public_service_mandate.rs
├── dividend_policy_reference.rs
├── dividend_revenue_reference.rs
├── capital_injection_reference.rs
├── government_loan_reference.rs
├── government_guarantee_reference.rs
├── enterprise_financial_snapshot.rs
├── enterprise_fiscal_risk_reference.rs
├── performance_agreement_reference.rs
└── verification.rs
```

Ownership and Equity shall remain authoritative for ownership interests and equity transactions.

### 70\. Sovereign funds

```text
src/sovereign_funds/
├── mod.rs
├── sovereign_fund_reference.rs
├── statutory_mandate.rs
├── funding_policy.rs
├── withdrawal_policy.rs
├── stabilisation_objective.rs
├── intergenerational_savings_objective.rs
├── investment_mandate_reference.rs
├── contribution_authority.rs
├── withdrawal_authority.rs
├── investment_performance_reference.rs
├── fiscal_transfer_reference.rs
└── reconciliation.rs
```

Investment shall own portfolio management and valuation.

### 71\. Extrabudgetary operations

```text
src/extrabudgetary_operations/
├── mod.rs
├── operation_reference.rs
├── institutional_scope.rs
├── statutory_authority.rs
├── funding_source_reference.rs
├── revenue_reference.rs
├── expenditure_reference.rs
├── financing_reference.rs
├── reporting_requirement.rs
├── coverage_gap_signal.rs
└── reconciliation.rs
```

### 72\. Quasi-fiscal operations

```text
src/quasi_fiscal_operations/
├── mod.rs
├── operation_definition.rs
├── performing_institution_reference.rs
├── government_mandate_reference.rs
├── subsidised_service_reference.rs
├── directed_credit_reference.rs
├── implicit_support_reference.rs
├── fiscal_cost_reference.rs
├── compensation_requirement.rs
├── disclosure_requirement.rs
└── verification.rs
```

Fiscal transparency shall include relevant activities outside the ordinary budget where required by the applicable reporting framework. Chapter II. Public Availability of Information +1

### Part XXI — Sovereign treasury and public debt

### 73\. Treasury coordination

```text
src/treasury_coordination/
├── mod.rs
├── treasury_authority_reference.rs
├── treasury_account_reference.rs
├── treasury_single_account_reference.rs
├── cash_plan_reference.rs
├── cash_release_requirement.rs
├── cash_availability_reference.rs
├── cash_rationing_policy_reference.rs
├── expenditure_settlement_reference.rs
├── revenue_deposit_reference.rs
├── treasury_balance_reference.rs
└── reconciliation.rs
```

Treasury shall remain authoritative for cash operations and treasury account balances.

### 74\. Sovereign debt coordination

```text
src/sovereign_debt_coordination/
├── mod.rs
├── debt_portfolio_reference.rs
├── debt_instrument_reference.rs
├── domestic_debt_reference.rs
├── external_debt_reference.rs
├── multilateral_debt_reference.rs
├── bilateral_debt_reference.rs
├── commercial_debt_reference.rs
├── concessional_debt_reference.rs
├── debt_service_reference.rs
├── debt_maturity_reference.rs
├── debt_currency_exposure.rs
├── refinancing_exposure_reference.rs
├── debt_restructuring_reference.rs
├── debt_strategy_reference.rs
└── reconciliation.rs
```

Public Finance shall not create another sovereign debt register.

### 75\. Borrowing authority

```text
src/borrowing_authority/
├── mod.rs
├── borrowing_authorisation.rs
├── borrowing_authority_revision.rs
├── borrowing_purpose.rs
├── borrowing_ceiling.rs
├── annual_borrowing_authority.rs
├── multi_year_borrowing_authority.rs
├── domestic_borrowing_authority.rs
├── external_borrowing_authority.rs
├── subnational_borrowing_authority.rs
├── legislative_approval_reference.rs
├── borrowing_utilisation_reference.rs
├── borrowing_authority_expiry.rs
└── verification.rs
```

### 76\. Government guarantees

```text
src/guarantees/
├── mod.rs
├── guarantee_reference.rs
├── guarantee_authority.rs
├── guarantee_classification.rs
├── beneficiary_reference.rs
├── guaranteed_obligation_reference.rs
├── guarantee_ceiling.rs
├── guarantee_eligibility.rs
├── guarantee_fee_reference.rs
├── guarantee_exposure_reference.rs
├── guarantee_call_reference.rs
├── guarantee_recovery_reference.rs
├── guarantee_expiry.rs
└── reconciliation.rs
```

### 77\. Government on-lending

```text
src/on_lending/
├── mod.rs
├── on_lending_authority.rs
├── source_financing_reference.rs
├── recipient_institution_reference.rs
├── loan_agreement_reference.rs
├── disbursement_reference.rs
├── repayment_reference.rs
├── outstanding_receivable_reference.rs
├── credit_risk_reference.rs
├── subsidy_component_reference.rs
└── reconciliation.rs
```

### Part XXII — Fiscal risk and contingent liabilities

### 78\. Contingent liabilities

```text
src/contingent_liabilities/
├── mod.rs
├── exposure_reference.rs
├── exposure_classification.rs
├── explicit_contingent_liability.rs
├── implicit_fiscal_exposure.rs
├── legal_claim_reference.rs
├── guarantee_exposure_reference.rs
├── partnership_exposure_reference.rs
├── public_enterprise_exposure.rs
├── financial_sector_exposure.rs
├── disaster_exposure_reference.rs
├── exposure_probability_reference.rs
├── exposure_measurement_reference.rs
├── disclosure_requirement.rs
└── verification.rs
```

Accounting shall determine whether an exposure satisfies the applicable recognition or disclosure criteria.

### 79\. Fiscal risk

```text
src/fiscal_risk/
├── mod.rs
├── fiscal_risk_context.rs
├── fiscal_risk_register_reference.rs
├── macroeconomic/
│   ├── growth_exposure.rs
│   ├── inflation_exposure.rs
│   ├── exchange_rate_exposure.rs
│   └── interest_rate_exposure.rs
├── revenue/
│   ├── revenue_shortfall_exposure.rs
│   ├── commodity_exposure.rs
│   └── revenue_concentration.rs
├── expenditure/
│   ├── expenditure_overrun_exposure.rs
│   ├── mandatory_expenditure_exposure.rs
│   └── arrears_exposure.rs
├── institutional/
│   ├── public_enterprise_exposure.rs
│   ├── subnational_exposure.rs
│   └── partnership_exposure.rs
├── financing/
│   ├── debt_service_exposure.rs
│   ├── refinancing_exposure.rs
│   └── liquidity_exposure.rs
├── long_term/
│   ├── demographic_exposure.rs
│   ├── pension_exposure.rs
│   └── climate_exposure.rs
├── fiscal_stress_test_reference.rs
├── fiscal_risk_mitigation.rs
├── fiscal_risk_statement.rs
└── verification.rs
```

Risk shall own general risk modelling and aggregation.

### Part XXIII — Actuarial integration

### 80\. Public finance actuarial infrastructure

```text
src/actuarial_integration/
├── mod.rs
├── actuarial_context.rs
├── population_reference.rs
├── exposure_period.rs
├── demographic/
│   ├── population_projection_reference.rs
│   ├── mortality_reference.rs
│   ├── fertility_reference.rs
│   ├── migration_reference.rs
│   └── dependency_ratio_reference.rs
├── pensions/
│   ├── pension_population_reference.rs
│   ├── pension_liability_reference.rs
│   ├── pension_funding_gap_reference.rs
│   └── pension_cashflow_reference.rs
├── healthcare/
│   ├── healthcare_population_reference.rs
│   ├── morbidity_reference.rs
│   ├── healthcare_cost_projection.rs
│   └── healthcare_expenditure_exposure.rs
├── social_protection/
│   ├── beneficiary_population_reference.rs
│   ├── unemployment_exposure.rs
│   ├── disability_exposure.rs
│   └── social_benefit_projection.rs
├── guarantees/
│   ├── default_probability_reference.rs
│   ├── loss_severity_reference.rs
│   └── expected_fiscal_loss_reference.rs
├── catastrophe/
│   ├── catastrophe_exposure_reference.rs
│   ├── frequency_reference.rs
│   ├── severity_reference.rs
│   └── disaster_loss_distribution.rs
├── long_term_fiscal/
│   ├── intergenerational_projection.rs
│   ├── long_term_expenditure_projection.rs
│   ├── long_term_revenue_projection.rs
│   └── sustainability_result_reference.rs
├── assumption_reference.rs
├── model_validation_reference.rs
├── uncertainty_reference.rs
└── verification.rs
```

### 80.1 Applicable actuarial methodologies

| Methodology               | Public finance application                   |
| ------------------------- | -------------------------------------------- |
| Life tables               | Public pension and demographic exposure      |
| Survival models           | Long-term beneficiary populations            |
| Multiple-decrement models | Social insurance population transitions      |
| Markov models             | Population and beneficiary state transitions |
| Frequency-severity models | Disaster and guarantee exposure              |
| Stochastic simulation     | Long-term fiscal uncertainty                 |
| Present-value models      | Future statutory obligations                 |
| Cohort models             | Intergenerational fiscal projections         |
| Sensitivity analysis      | Fiscal assumption changes                    |
| Scenario analysis         | Long-term public resource sustainability     |

Common Actuarial and Statistics shall own reusable mathematical implementations.

Public Finance shall supply the applicable government populations, statutory assumptions, exposure definitions and fiscal interpretation.

### Part XXIV — Public workforce and pension coordination

### 81\. Public pensions coordination

```text
src/public_pensions_coordination/
├── mod.rs
├── public_pension_scheme_reference.rs
├── government_sponsorship_reference.rs
├── statutory_pension_mandate.rs
├── pension_contribution_reference.rs
├── pension_liability_reference.rs
├── unfunded_obligation_reference.rs
├── pension_funding_requirement.rs
├── pension_reform_scenario.rs
├── pension_fiscal_exposure.rs
└── reconciliation.rs
```

### 82\. Public workforce coordination

```text
src/public_workforce_coordination/
├── mod.rs
├── public_workforce_reference.rs
├── authorised_establishment_reference.rs
├── approved_position_reference.rs
├── headcount_ceiling_reference.rs
├── wage_bill_reference.rs
├── personnel_expenditure_reference.rs
├── recruitment_authority_reference.rs
├── workforce_budget_reference.rs
├── payroll_control_evidence.rs
├── wage_bill_sustainability.rs
└── reconciliation.rs
```

Human Resources shall own public employment relationships. Payroll shall calculate remuneration.

### Part XXV — Fiscal equity and distributional analysis

### 83\. Tax expenditures

```text
src/tax_expenditures/
├── mod.rs
├── tax_expenditure_definition.rs
├── benchmark_tax_system_reference.rs
├── exemption_reference.rs
├── deduction_reference.rs
├── preferential_rate_reference.rs
├── tax_credit_reference.rs
├── tax_holiday_reference.rs
├── revenue_forgone_reference.rs
├── behavioural_assumption_reference.rs
├── policy_objective.rs
├── effectiveness_reference.rs
├── expiry_review.rs
└── verification.rs
```

### 84\. Fiscal incidence

```text
src/fiscal_incidence/
├── mod.rs
├── incidence_context.rs
├── population_group_reference.rs
├── income_distribution_reference.rs
├── tax_incidence_reference.rs
├── expenditure_incidence_reference.rs
├── subsidy_incidence_reference.rs
├── transfer_incidence_reference.rs
├── distributional_model_reference.rs
├── poverty_impact_reference.rs
├── inequality_impact_reference.rs
└── verification.rs
```

### 85\. Fiscal equity

```text
src/fiscal_equity/
├── mod.rs
├── equity_framework.rs
├── horizontal_equity_reference.rs
├── vertical_equity_reference.rs
├── regional_equity_reference.rs
├── gender_budgeting_reference.rs
├── disability_inclusion_reference.rs
├── child_sensitive_budgeting.rs
├── intergenerational_equity.rs
├── distributional_outcome_reference.rs
└── verification.rs
```

Public Finance shall support evidence-based distributional evaluation without embedding political preferences into its core engine.

### Part XXVI — Climate and disaster finance

### 86\. Climate finance

```text
src/climate_finance/
├── mod.rs
├── climate_finance_context.rs
├── climate_funding_source_reference.rs
├── adaptation_programme_reference.rs
├── mitigation_programme_reference.rs
├── climate_grant_reference.rs
├── climate_debt_reference.rs
├── climate_expenditure_reference.rs
├── climate_fiscal_risk_reference.rs
├── climate_finance_disclosure.rs
└── reconciliation.rs
```

### 87\. Green budgeting

```text
src/green_budgeting/
├── mod.rs
├── green_budget_framework.rs
├── environmental_objective_reference.rs
├── expenditure_tagging.rs
├── revenue_tagging.rs
├── environmentally_harmful_measure_reference.rs
├── green_investment_reference.rs
├── environmental_outcome_reference.rs
├── green_budget_statement.rs
└── verification.rs
```

Environmental shall own environmental measurement and applicable environmental classifications.

### 88\. Disaster finance

```text
src/disaster_finance/
├── mod.rs
├── disaster_finance_context.rs
├── disaster_event_reference.rs
├── preparedness_funding_reference.rs
├── emergency_response_funding.rs
├── recovery_funding_reference.rs
├── reconstruction_programme_reference.rs
├── disaster_reserve_reference.rs
├── insurance_coverage_reference.rs
├── contingent_financing_reference.rs
├── disaster_fiscal_loss_reference.rs
└── reconciliation.rs
```

### Part XXVII — Government finance statistics

### 89\. Fiscal statistics

```text
src/fiscal_statistics/
├── mod.rs
├── foundation/
│   ├── statistical_context.rs
│   ├── statistical_basis.rs
│   ├── statistical_period.rs
│   └── statistical_revision.rs
├── institutional_sectors/
│   ├── general_government.rs
│   ├── central_government.rs
│   ├── state_government.rs
│   ├── local_government.rs
│   ├── social_security_funds.rs
│   └── public_sector.rs
├── classification/
│   ├── revenue_mapping.rs
│   ├── expense_mapping.rs
│   ├── nonfinancial_asset_mapping.rs
│   ├── financial_asset_mapping.rs
│   ├── liability_mapping.rs
│   └── other_economic_flow_mapping.rs
├── statements/
│   ├── statement_of_operations.rs
│   ├── sources_and_uses_of_cash.rs
│   ├── statistical_balance_sheet.rs
│   ├── other_economic_flows.rs
│   └── changes_in_net_worth.rs
├── supplementary/
│   ├── public_debt_statistics.rs
│   ├── contingent_liability_statistics.rs
│   ├── functional_expenditure_statistics.rs
│   └── public_sector_statistics.rs
├── adjustments/
│   ├── timing_adjustment.rs
│   ├── classification_adjustment.rs
│   ├── coverage_adjustment.rs
│   ├── valuation_adjustment.rs
│   └── statistical_discrepancy.rs
├── accounting_bridge.rs
├── budget_bridge.rs
├── statistical_snapshot.rs
└── verification.rs
```

Government finance statistics shall be derived from authoritative financial and economic facts.

Statistical adjustments shall not silently modify underlying accounting records.

### 90\. Fiscal aggregates

```text
src/fiscal_aggregates/
├── mod.rs
├── aggregate_definition.rs
├── aggregate_context.rs
├── revenue_aggregate.rs
├── expense_aggregate.rs
├── expenditure_aggregate.rs
├── operating_balance.rs
├── primary_balance.rs
├── overall_balance.rs
├── net_lending_borrowing.rs
├── cash_surplus_deficit.rs
├── gross_debt_reference.rs
├── net_debt_reference.rs
├── net_financial_worth.rs
├── public_sector_net_worth.rs
├── financing_requirement.rs
├── aggregate_revision.rs
└── verification.rs
```

### 90.1 Fundamental fiscal relationships

For an applicable GFS accrual representation:

NOB=Revenue-ExpenseNLB=NOB-NetAcquisitionOfNonfinancialAssets

Where:

* NOB represents net operating balance.

* NLB represents net lending or borrowing.

The financing-side reconciliation is:

NLB=NetAcquisitionOfFinancialAssets
-NetIncurrenceOfLiabilities

These relationships shall be applied according to the applicable statistical framework and consistent reporting boundaries. imf.org +1

### 90.2 Illustrative fiscal position

### Government fiscal position

Illustrative accrual-based amounts in millions

Revenue

Expense, including interest

Net nonfinancial asset acquisition

Interest expense

GDP

Net operating balance

### 200m

Net lending / borrowing

### -150m

Illustrative primary balance

### -50m

Net lending / borrowing to GDP

### -3.00%

Primary balance conventions vary by framework. This example adds interest expense to net lending/borrowing.

### 91\. Fiscal consolidation

```text
src/fiscal_consolidation/
├── mod.rs
├── consolidation_context.rs
├── consolidation_perimeter.rs
├── institutional_membership.rs
├── consolidation_period.rs
├── counterparty_identification.rs
├── reciprocal_relationship.rs
├── intergovernmental_transfer_matching.rs
├── interinstitutional_balance_matching.rs
├── elimination/
│   ├── transfer_elimination.rs
│   ├── loan_elimination.rs
│   ├── interest_elimination.rs
│   └── reciprocal_balance_elimination.rs
├── currency_translation_reference.rs
├── unmatched_relationship.rs
├── consolidation_adjustment.rs
├── consolidated_fiscal_snapshot.rs
└── verification.rs
```

Public Finance shall own the statistical consolidation perimeter and government-specific elimination semantics.

Accounting shall retain authority over financial-statement consolidation. Reusable consolidation infrastructure shall be shared through approved contracts.

### 91.1 Intergovernmental transfer example

### Government consolidation illustration

Amounts in millions, simplified single-currency example

| Central government expenditure   | 800  |
| -------------------------------- | ---- |
| Local government expenditure     | 300  |
| Internal transfer included above | −200 |
| Consolidated expenditure         | 900  |

The corresponding internal transfer revenue must also be eliminated from consolidated revenue. Original institutional records remain unchanged.

### 92\. Fiscal reconciliation

```text
src/fiscal_reconciliation/
├── mod.rs
├── appropriation_reconciliation.rs
├── budget_execution_reconciliation.rs
├── revenue_reconciliation.rs
├── expenditure_reconciliation.rs
├── commitment_reconciliation.rs
├── transfer_reconciliation.rs
├── fund_reconciliation.rs
├── treasury_reference_reconciliation.rs
├── debt_reference_reconciliation.rs
├── accounting_statistics_bridge.rs
├── budget_accounting_bridge.rs
├── cash_accrual_bridge.rs
├── consolidation_reconciliation.rs
├── stock_flow_reconciliation.rs
├── discrepancy.rs
├── discrepancy_resolution.rs
└── verification.rs
```

### Part XXVIII — Fiscal reporting and accountability

### 93\. Budget accountability

```text
src/budget_accountability/
├── mod.rs
├── original_budget_reference.rs
├── revised_budget_reference.rs
├── actual_outturn_reference.rs
├── budget_basis.rs
├── comparable_basis_mapping.rs
├── expenditure_variance.rs
├── revenue_variance.rs
├── variance_explanation.rs
├── unauthorised_expenditure_reference.rs
├── appropriation_breach_reference.rs
├── unspent_authority_reference.rs
├── appropriation_account.rs
└── verification.rs
```

Original budgets, revised budgets and actual results shall remain independently accessible.

### 94\. Fiscal reporting

```text
src/fiscal_reporting/
├── mod.rs
├── reporting_context.rs
├── reporting_requirement.rs
├── fiscal_report_definition.rs
├── budget_execution_report.rs
├── revenue_performance_report.rs
├── expenditure_performance_report.rs
├── appropriation_account_report.rs
├── commitment_report.rs
├── arrears_report.rs
├── fiscal_position_report.rs
├── public_debt_report.rs
├── fiscal_risk_statement.rs
├── tax_expenditure_statement.rs
├── public_investment_report.rs
├── intergovernmental_transfer_report.rs
├── public_enterprise_report.rs
├── consolidated_fiscal_report.rs
├── report_revision.rs
├── report_certification.rs
└── verification.rs
```

Reporting shall own general rendering, distribution, scheduling and publication infrastructure.

Public Finance shall own fiscal report definitions and interpretation.

### 95\. Fiscal transparency

```text
src/fiscal_transparency/
├── mod.rs
├── disclosure_framework.rs
├── disclosure_requirement.rs
├── disclosure_scope.rs
├── disclosure_calendar.rs
├── budget_disclosure.rs
├── expenditure_disclosure.rs
├── revenue_disclosure.rs
├── debt_disclosure.rs
├── guarantee_disclosure.rs
├── fiscal_risk_disclosure.rs
├── procurement_disclosure_reference.rs
├── public_enterprise_disclosure.rs
├── disclosure_exception.rs
├── disclosure_completeness.rs
└── verification.rs
```

### 96\. Open finance

```text
src/open_finance/
├── mod.rs
├── public_dataset_definition.rs
├── public_dataset_revision.rs
├── open_budget_dataset.rs
├── open_expenditure_dataset.rs
├── open_revenue_dataset.rs
├── open_debt_dataset.rs
├── open_transfer_dataset.rs
├── open_contract_reference.rs
├── disclosure_validation.rs
├── redaction_requirement.rs
├── dataset_provenance.rs
├── publication_reference.rs
└── verification.rs
```

Public datasets shall be generated from authorised disclosure projections, not direct unrestricted database access.

### 97\. Citizen participation

```text
src/citizen_participation/
├── mod.rs
├── participation_framework.rs
├── public_consultation.rs
├── budget_consultation.rs
├── participatory_budgeting.rs
├── citizen_budget_definition.rs
├── public_submission.rs
├── submission_classification.rs
├── consultation_response.rs
├── community_priority_reference.rs
├── public_feedback_reference.rs
└── verification.rs
```

### 98\. Legislative oversight

```text
src/legislative_oversight/
├── mod.rs
├── legislative_body_reference.rs
├── oversight_committee_reference.rs
├── budget_scrutiny_requirement.rs
├── expenditure_scrutiny_requirement.rs
├── debt_scrutiny_requirement.rs
├── fiscal_report_submission.rs
├── legislative_question_reference.rs
├── public_accounts_committee_reference.rs
├── oversight_finding_reference.rs
├── executive_response_reference.rs
├── corrective_action_reference.rs
└── verification.rs
```

### 99\. Audit coordination

```text
src/audit_coordination/
├── mod.rs
├── audit_authority_reference.rs
├── supreme_audit_institution_reference.rs
├── audit_submission_requirement.rs
├── appropriation_evidence.rs
├── expenditure_evidence.rs
├── revenue_evidence.rs
├── financial_statement_reference.rs
├── audit_engagement_reference.rs
├── audit_finding_reference.rs
├── management_response_reference.rs
├── corrective_action_reference.rs
└── reconciliation.rs
```

Audit shall remain independent of the institutions whose financial activities it examines.

Public Finance shall not issue independent audit opinions about its own operations.

### Part XXIX — Fiscal integrity, analytics and intelligence

### 100\. Fiscal integrity

```text
src/fiscal_integrity/
├── mod.rs
├── integrity_context.rs
├── unauthorised_expenditure_signal.rs
├── duplicate_expenditure_signal.rs
├── commitment_bypass_signal.rs
├── appropriation_misclassification_signal.rs
├── fund_diversion_signal.rs
├── procurement_fragmentation_signal.rs
├── revenue_leakage_signal.rs
├── suspicious_transfer_signal.rs
├── unexplained_fiscal_adjustment.rs
├── conflict_of_interest_reference.rs
├── integrity_case_reference.rs
├── evidence_preservation.rs
└── verification.rs
```

Signals shall identify matters requiring review. They shall not automatically establish fraud, corruption or individual guilt.

### 101\. Fiscal intelligence

```text
src/fiscal_intelligence/
├── mod.rs
├── intelligence_context.rs
├── revenue_shortfall_signals.rs
├── expenditure_overrun_signals.rs
├── appropriation_exhaustion_signals.rs
├── cash_pressure_signals.rs
├── debt_service_pressure_signals.rs
├── arrears_accumulation_signals.rs
├── project_cost_overrun_signals.rs
├── fiscal_rule_breach_signals.rs
├── guarantee_exposure_signals.rs
├── transfer_dependency_signals.rs
├── fiscal_sustainability_signals.rs
├── public_service_gap_signals.rs
├── unspent_resource_signals.rs
├── recommendation_explanation.rs
├── human_review_requirement.rs
└── feedback.rs
```

Vimbai Public Finance intelligence shall operate without mandatory AI.

Deterministic rules, authoritative evidence, statistical analysis and approved models shall provide explainable fiscal recommendations.

### 102\. Fiscal analytics

```text
src/fiscal_analytics/
├── mod.rs
├── analysis_context.rs
├── revenue_analysis.rs
├── expenditure_analysis.rs
├── budget_execution_analysis.rs
├── fiscal_balance_analysis.rs
├── public_debt_analysis.rs
├── transfer_analysis.rs
├── expenditure_efficiency_analysis.rs
├── public_investment_analysis.rs
├── fiscal_risk_analysis.rs
├── historical_trend_reference.rs
├── comparative_analysis_reference.rs
├── scenario_result_reference.rs
└── verification.rs
```

### 103\. Fiscal metrics

```text
src/fiscal_metrics/
├── mod.rs
├── metric_definition.rs
├── metric_population.rs
├── metric_period.rs
├── metric_basis.rs
├── revenue_metrics.rs
├── expenditure_metrics.rs
├── budget_reliability_metrics.rs
├── debt_metrics.rs
├── arrears_metrics.rs
├── service_delivery_metrics.rs
├── fiscal_sustainability_metrics.rs
├── transparency_metrics.rs
├── metric_provenance.rs
└── verification.rs
```

| Metric                    | Fiscal meaning                                                     |
| ------------------------- | ------------------------------------------------------------------ |
| Revenue-to-GDP            | Revenue relative to economic output                                |
| Tax-to-GDP                | Tax revenue relative to economic output                            |
| Expenditure-to-GDP        | Applicable expenditure relative to GDP                             |
| Debt-to-GDP               | Defined debt stock relative to GDP                                 |
| Interest-to-revenue       | Interest burden relative to public revenue                         |
| Wage bill-to-revenue      | Personnel expenditure burden                                       |
| Budget execution rate     | Actual expenditure relative to applicable budget                   |
| Commitment utilisation    | Consumed budget authority under defined control rules              |
| Arrears ratio             | Expenditure arrears relative to defined expenditure or obligations |
| Own-source revenue ratio  | Revenue raised directly by an institution                          |
| Transfer dependency       | Dependence on intergovernmental transfers                          |
| Capital expenditure ratio | Capital expenditure relative to defined total expenditure          |
| Fiscal balance-to-GDP     | Defined fiscal balance relative to GDP                             |

Every ratio shall preserve its definition, currency basis, reporting perimeter, period and denominator.

Undefined ratios must not silently become zero.

### Part XXX — Institutional and jurisdiction profiles

### 104\. Institutional profiles

```text
src/institutional_profiles/
├── mod.rs
├── profile_definition.rs
├── profile_registry.rs
├── applicability.rs
├── national_government/
│   ├── fiscal_requirements.rs
│   ├── legislative_requirements.rs
│   └── reporting_requirements.rs
├── federal_government/
│   ├── federal_relationships.rs
│   └── transfer_requirements.rs
├── provincial_government/
│   └── fiscal_requirements.rs
├── local_government/
│   ├── municipal_finance.rs
│   ├── rural_authority_finance.rs
│   ├── property_revenue_reference.rs
│   └── local_service_requirements.rs
├── public_health/
│   └── funding_requirements.rs
├── public_education/
│   └── funding_requirements.rs
├── public_infrastructure/
│   └── investment_requirements.rs
├── public_corporation/
│   └── oversight_requirements.rs
├── statutory_body/
│   └── mandate_requirements.rs
├── international_organisation/
│   ├── member_contributions.rs
│   └── programme_funding.rs
└── verification.rs
```

### 105\. Jurisdiction profiles

```text
src/jurisdiction_profiles/
├── mod.rs
├── jurisdiction_reference.rs
├── constitutional_requirements.rs
├── fiscal_legislation_reference.rs
├── appropriation_requirements.rs
├── budget_authorisation_requirements.rs
├── spending_authority_requirements.rs
├── borrowing_requirements.rs
├── transfer_requirements.rs
├── public_fund_requirements.rs
├── procurement_requirements.rs
├── accounting_basis_reference.rs
├── fiscal_reporting_requirements.rs
├── disclosure_requirements.rs
├── effective_date_resolution.rs
└── verification.rs
```

Adding a jurisdiction such as Zimbabwe, South Africa, Botswana, Kenya, India, the United Kingdom or the United States shall require validated jurisdiction-specific policies and mappings, not a rewrite of the Public Finance engine.

### Part XXXI — Controls, approvals and evidence

### 106\. Fiscal controls

```text
src/controls/
├── mod.rs
├── control_definition.rs
├── statutory_authority_control.rs
├── appropriation_control_requirement.rs
├── commitment_control_requirement.rs
├── expenditure_control_requirement.rs
├── fund_restriction_control.rs
├── revenue_authority_control.rs
├── transfer_authority_control.rs
├── borrowing_authority_control.rs
├── guarantee_authority_control.rs
├── fiscal_rule_control.rs
├── disclosure_control.rs
├── segregation_of_duties.rs
└── verification.rs
```

### 107\. Approvals

```text
src/approvals/
├── mod.rs
├── approval_requirement.rs
├── legislative_approval_reference.rs
├── executive_approval_reference.rs
├── appropriation_approval.rs
├── virement_approval.rs
├── warrant_approval.rs
├── allotment_approval.rs
├── expenditure_approval.rs
├── borrowing_approval.rs
├── guarantee_approval.rs
├── emergency_authority_approval.rs
├── disclosure_approval.rs
├── approval_receipt.rs
└── validation.rs
```

Workflow shall own general approval routing and execution.

Public Finance shall validate whether an approval satisfies the applicable statutory requirements.

### 108\. Evidence

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── legislative_evidence.rs
├── fiscal_authority_evidence.rs
├── appropriation_evidence.rs
├── budget_execution_evidence.rs
├── revenue_evidence.rs
├── expenditure_evidence.rs
├── transfer_evidence.rs
├── borrowing_evidence.rs
├── guarantee_evidence.rs
├── accounting_receipt_reference.rs
├── ledger_commitment_reference.rs
├── fiscal_statistical_evidence.rs
├── publication_evidence.rs
├── provenance.rs
└── verification.rs
```

Evidence shall bind to exact operations, applicable authority, revisions and reporting periods.

### Part XXXII — Cross-domain integration

### 109\. Integration architecture

```text
src/integration/
├── mod.rs
├── budgeting/
│   ├── appropriation_authority.rs
│   ├── budget_control_request.rs
│   ├── budget_control_receipt.rs
│   └── budget_snapshot_reference.rs
├── accounting/
│   ├── public_financial_event.rs
│   ├── fund_reference.rs
│   ├── recognition_receipt.rs
│   └── financial_snapshot_reference.rs
├── treasury/
│   ├── cash_requirement.rs
│   ├── cash_availability_reference.rs
│   ├── sovereign_debt_reference.rs
│   └── settlement_receipt.rs
├── taxation/
│   ├── revenue_classification.rs
│   ├── tax_revenue_reference.rs
│   └── tax_expenditure_reference.rs
├── procurement/
│   ├── spending_authority_reference.rs
│   └── procurement_award_reference.rs
├── purchases/
│   └── purchase_commitment_reference.rs
├── payables/
│   ├── obligation_reference.rs
│   └── arrears_reference.rs
├── receivables/
│   └── public_revenue_receivable.rs
├── projects/
│   ├── public_investment_reference.rs
│   └── project_progress_reference.rs
├── assets/
│   └── public_asset_reference.rs
├── liabilities/
│   └── public_liability_reference.rs
├── investment/
│   └── sovereign_investment_reference.rs
├── contracts/
│   └── public_contract_reference.rs
├── ownership/
│   └── government_ownership_reference.rs
├── equity/
│   └── public_equity_reference.rs
├── human_resources/
│   └── public_workforce_reference.rs
├── payroll/
│   └── personnel_expenditure_reference.rs
├── pensions/
│   └── pension_exposure_reference.rs
├── insurance/
│   └── fiscal_insurance_exposure.rs
├── risk/
│   └── fiscal_risk_context.rs
├── environmental/
│   └── climate_finance_reference.rs
├── departmental/
│   └── spending_unit_reference.rs
├── compliance/
│   └── statutory_compliance_evidence.rs
├── audit/
│   └── fiscal_audit_evidence.rs
├── analytics/
│   └── fiscal_analysis_context.rs
├── reporting/
│   └── fiscal_report_definition.rs
├── workflow/
│   └── approval_receipt.rs
├── automation/
│   └── scheduled_fiscal_requirement.rs
├── security/
│   └── authority_receipt.rs
├── ledger/
│   └── financial_commitment_reference.rs
├── operation_identity.rs
├── contract_version.rs
├── failure_semantics.rs
└── compatibility.rs
```

These modules shall contain Public Finance-facing contracts, evidence references and validation semantics.

They shall not import and reproduce sibling-domain business logic.

### 110\. Dependency architecture

```mermaid
flowchart TD
    UI[Government applications] --> APP[Application orchestration]
    APP --> PF[Public Finance]
    APP --> B[Budgeting]
    APP --> T[Treasury]
    APP --> TAX[Taxation]
    APP --> P[Procurement]
    APP --> A[Accounting]
    APP --> S[Security and Workflow]
    PF --> C[Approved Common interfaces]
    PF --> DB[Approved storage interfaces]
    A --> LS[Authoritative ledger pathway]
    LS --> LC[Ledger Core]
```

Application orchestration shall coordinate the authoritative domains.

### 111\. Proposed Cargo manifest

The existing Budgeting manifest establishes the repository's current Common and storage dependency paths.

Subject to complete dependency reconciliation, Public Finance may follow the same pattern.

```toml
[package]
name = "vimbai_service_public_finance"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Public financial governance and fiscal administration"

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde = { workspace = true }
serde_json = { workspace = true }
```

The crate root shall enforce:

```rust
#![forbid(unsafe_code)]
```

This manifest is proposed, not compiled or registered in the workspace.

### Part XXXIII — Persistence and continuous fiscal visibility

### 112\. Persistence

```text
src/persistence/
├── mod.rs
├── repositories/
│   ├── fiscal_authorities.rs
│   ├── fiscal_policies.rs
│   ├── fiscal_rules.rs
│   ├── institutional_classifications.rs
│   ├── appropriation_authorities.rs
│   ├── warrants.rs
│   ├── allotment_authorities.rs
│   ├── fund_mandates.rs
│   ├── fiscal_transfer_authorities.rs
│   ├── public_programmes.rs
│   ├── borrowing_authorities.rs
│   ├── guarantee_authorities.rs
│   ├── fiscal_snapshots.rs
│   └── disclosure_records.rs
├── transaction_requirements.rs
├── revision_control.rs
├── idempotency_records.rs
├── operation_state.rs
├── historical_snapshot.rs
├── pagination.rs
└── consistency.rs
```

Database adapters shall own actual database transactions, isolation, durability, indexing and recovery.

### 113\. Queries

```text
src/queries/
├── mod.rs
├── institution_query.rs
├── fiscal_authority_query.rs
├── appropriation_authority_query.rs
├── warrant_query.rs
├── allotment_query.rs
├── expenditure_authority_query.rs
├── public_revenue_query.rs
├── transfer_query.rs
├── programme_query.rs
├── borrowing_authority_query.rs
├── fiscal_position_query.rs
├── fiscal_risk_query.rs
├── historical_fiscal_query.rs
├── disclosure_query.rs
└── pagination.rs
```

Queries shall not silently truncate public financial populations.

### 114\. Projections

```text
src/projections/
├── mod.rs
├── fiscal_overview.rs
├── budget_execution_overview.rs
├── appropriation_overview.rs
├── revenue_overview.rs
├── expenditure_overview.rs
├── commitment_overview.rs
├── arrears_overview.rs
├── debt_overview.rs
├── transfer_overview.rs
├── public_investment_overview.rs
├── fiscal_risk_overview.rs
├── service_delivery_overview.rs
├── transparency_overview.rs
├── projection_watermark.rs
├── projection_freshness.rs
└── rebuild.rs
```

Projections shall be reconstructable and shall disclose their freshness.

They must not independently authorise expenditure.

### 115\. Continuous public finance processing

Government institutions shall not be required to wait until month-end or year-end to obtain current fiscal information.

| Information                  | Availability                                      |
| ---------------------------- | ------------------------------------------------- |
| Appropriation authority      | After valid statutory commitment                  |
| Budget availability          | After authoritative Budgeting operation           |
| Commitments                  | After reservation commitment                      |
| Revenue assessment           | After applicable assessment authority             |
| Recognised revenue           | After Accounting recognition and posting          |
| Expenditure                  | After applicable recognition and commitment       |
| Cash position                | After authoritative Treasury update               |
| Public debt position         | After applicable debt records update              |
| Fiscal balance               | After required facts are available and reconciled |
| Fiscal risk                  | After applicable exposure updates                 |
| Historical fiscal statements | At any supported historical cut-off               |

The system shall distinguish provisional, estimated, recognised, committed, reconciled, certified and audited information.

### Part XXXIV — Domain events

### 116\. Public Finance events

```text
src/events/
├── mod.rs
├── definitions.rs
├── envelope_reference.rs
├── fiscal_authority_events.rs
├── fiscal_policy_events.rs
├── fiscal_rule_events.rs
├── appropriation_events.rs
├── warrant_events.rs
├── allotment_events.rs
├── expenditure_authority_events.rs
├── revenue_events.rs
├── transfer_events.rs
├── public_programme_events.rs
├── borrowing_authority_events.rs
├── guarantee_events.rs
├── fiscal_risk_events.rs
├── fiscal_reporting_events.rs
├── disclosure_events.rs
├── event_version.rs
└── validation.rs
```

Proposed event names:

```text
public_finance.authority.established
public_finance.authority.revoked
public_finance.fiscal_policy.revised
public_finance.fiscal_rule.breached

public_finance.appropriation.authorised
public_finance.appropriation.amended
public_finance.appropriation.lapsed

public_finance.warrant.issued
public_finance.allotment.authorised
public_finance.expenditure.authorised
public_finance.expenditure.rejected

public_finance.transfer.authorised
public_finance.borrowing.authorised
public_finance.guarantee.authorised

public_finance.fiscal_risk.identified
public_finance.fiscal_snapshot.reconciled
public_finance.report.certified
public_finance.disclosure.published
```

Platform Events shall own event transport and delivery.

### Part XXXV — Offline-first operation

### 117\. Offline capabilities

```text
src/offline/
├── mod.rs
├── capabilities.rs
├── local_authority.rs
├── delegated_authority.rs
├── cached_fiscal_context.rs
├── cached_appropriation_authority.rs
├── delegated_spending_envelope.rs
├── offline_expenditure_request.rs
├── offline_revenue_evidence.rs
├── offline_delivery_evidence.rs
├── offline_fiscal_report.rs
├── pending_operations.rs
├── authority_expiry.rs
├── offline_restrictions.rs
└── verification.rs
```

| Operation                           | Offline behaviour                                           |
| ----------------------------------- | ----------------------------------------------------------- |
| View authorised fiscal information  | Available from permitted local data                         |
| Prepare budget submissions          | Permitted                                                   |
| Record revenue evidence             | Permitted with provenance                                   |
| Record delivery evidence            | Permitted                                                   |
| Request expenditure                 | Permitted                                                   |
| Authorise expenditure               | Requires valid delegated authority and reserved capacity    |
| Amend national appropriation        | Requires applicable authoritative legislative evidence      |
| Establish sovereign borrowing       | Requires applicable authority                               |
| Confirm remote financial settlement | Requires authoritative settlement evidence                  |
| Publish certified fiscal reports    | Requires applicable certification and publication authority |

A disconnected institution must not spend against the same unrestricted budget capacity as another disconnected institution.

Offline spending shall require an explicitly allocated envelope or another mechanism providing equivalent verified protection against overcommitment.

### 118\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── authority_revision_exchange.rs
├── fiscal_policy_exchange.rs
├── appropriation_authority_exchange.rs
├── warrant_exchange.rs
├── allotment_exchange.rs
├── expenditure_evidence_exchange.rs
├── revenue_evidence_exchange.rs
├── transfer_evidence_exchange.rs
├── fiscal_snapshot_exchange.rs
├── dependency_tracking.rs
├── conflict_classification.rs
├── conflict_resolution.rs
└── verification.rs
```

Last-write-wins shall not resolve conflicting statutory authorities or confirmed fiscal operations.

### Part XXXVI — Concurrency, distribution and federation

### 119\. Concurrency

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── operation_preconditions.rs
├── authority_revision_claim.rs
├── appropriation_authority_claim.rs
├── warrant_identity_claim.rs
├── allotment_authority_claim.rs
├── transfer_authority_claim.rs
├── borrowing_ceiling_claim.rs
├── guarantee_ceiling_claim.rs
├── publication_revision_claim.rs
├── conflict_detection.rs
└── verification.rs
```

### 119.1 Concurrent expenditure example

Two government departments attempt to use the same remaining budget capacity.

Remaining authorised budget

### 100,000

Department A 80,000

Department B 70,000

Statutory authority validation

Public Finance

Atomic budget reservation

Budgeting

80,000 reserved

70,000 re-evaluated

Illustration assumes Department A commits first and no authorised exception applies.

The system shall remain correct regardless of transaction arrival order.

### 120\. Distributed government administration

```text
src/distributed/
├── mod.rs
├── institutional_partition.rs
├── jurisdiction_partition.rs
├── spending_unit_partition.rs
├── fiscal_authority_assignment.rs
├── delegated_envelope_reference.rs
├── regional_execution_context.rs
├── cross_region_operation.rs
├── coordination_state.rs
├── partial_failure.rs
└── reconciliation.rs
```

Runtime shall own distributed execution, resource management and general concurrency infrastructure.

### 121\. Federation

```text
src/federation/
├── mod.rs
├── participant_reference.rs
├── government_reference.rs
├── external_institution_reference.rs
├── fiscal_relationship_reference.rs
├── external_authority.rs
├── external_fiscal_evidence.rs
├── cross_government_transfer.rs
├── shared_programme_reference.rs
├── trust_evidence.rs
├── selective_disclosure.rs
├── statistical_exchange.rs
└── reconciliation.rs
```

Federated governments shall retain their independent legal, financial and data authorities.

### Part XXXVII — Resilience and recovery

### 122\. Resilience

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── interrupted_operation.rs
├── connectivity_failure.rs
├── power_interruption.rs
├── unavailable_authority.rs
├── unavailable_budget_control.rs
├── unavailable_treasury_reference.rs
├── incomplete_financial_evidence.rs
├── degraded_operation.rs
├── retry_eligibility.rs
├── failure_isolation.rs
└── continuity.rs
```

### 123\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_authority_creation.rs
├── interrupted_appropriation_authorisation.rs
├── interrupted_warrant_issuance.rs
├── interrupted_allotment_authorisation.rs
├── interrupted_expenditure_authorisation.rs
├── interrupted_transfer_authorisation.rs
├── interrupted_borrowing_authorisation.rs
├── interrupted_guarantee_authorisation.rs
├── interrupted_fiscal_snapshot.rs
├── interrupted_publication.rs
├── missing_authority_receipt.rs
├── unknown_operation_outcome.rs
├── orphaned_operation.rs
├── compensation_request.rs
├── replay_validation.rs
├── projection_rebuild.rs
└── recovery_verification.rs
```

If Budgeting successfully reserves an expenditure amount but Public Finance loses power before recording the receipt, recovery shall retrieve the existing authoritative result using the original operation identity.

It must not create a second commitment.

Cross-domain operations shall preserve durable coordination state without claiming unsupported distributed atomicity.

### Part XXXVIII — Security, privacy and compliance

### 124\. Public Finance security

```text
src/security/
├── mod.rs
├── fiscal_resource_scope.rs
├── operation_permissions.rs
├── legislative_authority_validation.rs
├── executive_authority_validation.rs
├── spending_officer_authority.rs
├── delegated_authority_validation.rs
├── appropriation_access_scope.rs
├── revenue_access_scope.rs
├── expenditure_access_scope.rs
├── debt_access_scope.rs
├── confidential_fiscal_information.rs
├── disclosure_authority.rs
├── segregation_of_duties.rs
├── external_evidence_validation.rs
└── security_evidence.rs
```

Identity, Security, RBAC and ABAC shall provide authoritative identity and access decisions.

Public Finance shall define the additional statutory prerequisites of public financial operations.

### 125\. Privacy

```text
src/privacy/
├── mod.rs
├── fiscal_information_classification.rs
├── taxpayer_information_protection.rs
├── beneficiary_information_protection.rs
├── employee_information_protection.rs
├── supplier_information_protection.rs
├── confidential_contract_information.rs
├── national_security_disclosure_reference.rs
├── purpose_limitation.rs
├── data_minimisation.rs
├── selective_disclosure.rs
├── aggregation_requirements.rs
├── redaction_requirements.rs
├── retention_requirements.rs
└── verification.rs
```

Public accountability shall not require unrestricted publication of personal information.

### 126\. Compliance

```text
src/compliance/
├── mod.rs
├── jurisdiction_reference.rs
├── fiscal_legislation_reference.rs
├── appropriation_compliance.rs
├── expenditure_compliance.rs
├── revenue_compliance.rs
├── borrowing_compliance.rs
├── guarantee_compliance.rs
├── transfer_compliance.rs
├── public_fund_compliance.rs
├── procurement_compliance_reference.rs
├── fiscal_rule_compliance.rs
├── fiscal_reporting_compliance.rs
├── disclosure_compliance.rs
├── standards_applicability.rs
└── compliance_evidence.rs
```

### Part XXXIX — Interoperability and migration

### 127\. Interoperability

```text
src/interoperability/
├── mod.rs
├── institutional_mapping.rs
├── appropriation_mapping.rs
├── budget_mapping.rs
├── fund_mapping.rs
├── revenue_mapping.rs
├── expenditure_mapping.rs
├── debt_mapping.rs
├── transfer_mapping.rs
├── programme_mapping.rs
├── fiscal_statistics_mapping.rs
├── formats/
│   ├── gfs_exchange.rs
│   ├── cofog_mapping.rs
│   ├── sdmx_reference.rs
│   ├── open_budget_exchange.rs
│   ├── open_contracting_reference.rs
│   └── development_assistance_exchange.rs
├── import_validation.rs
├── export_validation.rs
└── compatibility.rs
```

Vimbai shall support migration from existing IFMIS, government ERP systems, treasury systems, spreadsheets, legacy databases and paper financial registers.

External connectivity shall remain within approved integration infrastructure.

### 128\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_appropriation_contract.rs
├── legacy_fund_contract.rs
├── legacy_sovereign_account_contract.rs
├── legacy_sovereign_debt_contract.rs
├── legacy_fiscal_position_contract.rs
├── legacy_classification_mapping.rs
├── contract_version.rs
├── compatibility_validation.rs
└── deprecation.rs
```

### 129\. Migration

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── migration_checkpoint.rs
├── appropriation_authority_mapping.rs
├── fund_mandate_mapping.rs
├── sovereign_account_reference_mapping.rs
├── sovereign_debt_reference_mapping.rs
├── fiscal_position_mapping.rs
├── institutional_identity_mapping.rs
├── currency_validation.rs
├── historical_snapshot_reconstruction.rs
├── opening_authority_reconciliation.rs
├── duplicate_detection.rs
├── discrepancy_quarantine.rs
├── migration_validation.rs
├── cutover_verification.rs
└── reconciliation.rs
```

### 129.1 Existing record ownership

| Existing record   | Proposed treatment                                                         |
| ----------------- | -------------------------------------------------------------------------- |
| APPROPRIATION     | Remains authoritative within Budgeting                                     |
| APPROPRIATION_TX  | Remains within Budgeting control movements                                 |
| FUND              | Remains within Accounting                                                  |
| FUND_TRANSACTION  | Remains within Accounting                                                  |
| SOVEREIGN_ACCOUNT | Remains within Treasury                                                    |
| SOVEREIGN_DEBT    | Reconciled between Treasury and applicable liability authorities           |
| FISCAL_POSITION   | Proposed migration to Public Finance fiscal snapshots, subject to approval |

Migration shall preserve historical records and their provenance.

Where legacy fiscal-position records were overwritten, missing historical values shall not be reconstructed through invented data.

### Part XL — Core domain model

### 130\. Proposed primary types

```text
FiscalAuthorityId
FiscalAuthority
FiscalAuthorityRevision
FiscalDelegation

PublicInstitutionReference
FiscalJurisdictionReference
InstitutionalSector

FiscalPolicy
FiscalRule
FiscalFramework
ResourceEnvelope

AppropriationAuthority
AppropriationAuthorityRevision
AppropriationRestriction
Warrant
AllotmentAuthority
VirementAuthority

PublicFundMandate
ExpenditureAuthority
CommitmentAuthority
RevenueAuthority

FiscalTransferAuthority
RevenueSharingAgreement
EqualisationFormula

PublicProgramme
PublicInvestmentMandate
PublicContractAuthority

BorrowingAuthority
GuaranteeAuthority
ContingentFiscalExposure

FiscalStatisticalSnapshot
FiscalAggregate
ConsolidationPerimeter
FiscalReconciliation

FiscalReportDefinition
FiscalDisclosure
FiscalEvidence
AuthorityReceipt
```

### 131\. Illustrative appropriation authority

```rust
pub struct AppropriationAuthority {
    id: AppropriationAuthorityId,
    institution: PublicInstitutionReference,
    legislation: LegislativeInstrumentReference,
    budget: AppropriationReference,
    fiscal_period: FiscalPeriodReference,
    restrictions: AppropriationRestrictions,
    validity: ValidityInterval,
    status: AuthorityStatus,
    revision: Revision,
}
```

This conceptual type intentionally references the authoritative Budgeting appropriation instead of maintaining a second approved amount, commitment balance or expenditure balance.

### 132\. Proposed command model

```text
EstablishFiscalAuthority
DelegateFiscalAuthority
RevokeFiscalAuthority

RegisterFiscalPolicy
ReviseFiscalRule
ApproveFiscalFramework

RegisterLegislativeBudgetAuthority
AuthoriseAppropriation
AmendAppropriationAuthority
AuthoriseVirement
IssueWarrant
AuthoriseAllotment

RequestPublicExpenditure
ValidateExpenditureAuthority
RecordExpenditureControlReceipt

RegisterPublicFundMandate
AuthoriseFiscalTransfer
ApproveRevenueSharingFormula

EstablishPublicProgramme
ApprovePublicInvestmentMandate

AuthoriseBorrowing
AuthoriseGuarantee
RegisterContingentFiscalExposure

ReconcileFiscalSnapshot
CertifyFiscalReport
AuthoriseFiscalDisclosure
```

Every authoritative command shall carry an operation identity, applicable authority evidence, expected revision and scoped institutional context.

### 133\. Temporal semantics

| Time dimension             | Meaning                                      |
| -------------------------- | -------------------------------------------- |
| Legislative enactment time | When an instrument was enacted               |
| Effective time             | When its provisions become applicable        |
| Authorisation time         | When a valid decision was made               |
| Economic event time        | When the underlying economic event occurred  |
| Recognition time           | When Accounting recognised the event         |
| Commitment time            | When the authoritative transaction committed |
| Recording time             | When information entered the system          |
| Reporting cut-off          | Boundary of a fiscal snapshot                |
| Publication time           | When information became publicly available   |

Historical reporting shall distinguish what was applicable at a particular date from what was known at that date.

### Part XLI — Configuration, schemas and documentation

### 134\. Configuration

```text
config/
├── institutional_profiles/
├── jurisdiction_profiles/
├── fiscal_policies/
├── fiscal_rules/
├── fiscal_frameworks/
├── appropriation_requirements/
├── expenditure_controls/
├── revenue_classifications/
├── transfer_formulas/
├── public_fund_mandates/
├── borrowing_requirements/
├── guarantee_requirements/
├── fiscal_reporting/
├── disclosure_policies/
├── offline_authority/
└── README.md
```

### 135\. Reference data

```text
reference_data/
├── institutional_sectors/
├── government_levels/
├── economic_classifications/
├── functional_classifications/
├── programme_classifications/
├── funding_classifications/
├── gfs_mappings/
├── cofog_mappings/
├── jurisdiction_requirements/
├── fiscal_metric_definitions/
├── fiscal_framework_references/
├── standards_references/
├── provenance/
└── README.md
```

Reference data shall preserve source provenance, licensing, effective dates and version history.

### 136\. Schemas

```text
schemas/
├── fiscal_authority/
├── legislation/
├── fiscal_policy/
├── fiscal_rules/
├── appropriation_authority/
├── warrants/
├── allotments/
├── public_funds/
├── fiscal_transfers/
├── public_programmes/
├── borrowing_authority/
├── guarantees/
├── fiscal_statistics/
├── fiscal_snapshots/
├── fiscal_reports/
├── disclosures/
├── reconciliation/
└── events/
```

### 137\. Engineering documentation

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── authority-boundaries.md
│   ├── dependency-rules.md
│   ├── institutional-model.md
│   ├── domain-model.md
│   └── consistency-model.md
├── fiscal-authority/
├── fiscal-strategy/
├── budget-authorisation/
├── appropriations/
├── expenditure/
├── public-revenue/
├── intergovernmental-finance/
├── grants/
├── public-investment/
├── public-assets/
├── sovereign-debt/
├── fiscal-risk/
├── actuarial-integration/
├── fiscal-statistics/
├── consolidation/
├── fiscal-transparency/
├── legislative-oversight/
├── integration/
├── offline/
├── concurrency/
├── distributed/
├── federation/
├── recovery/
├── security/
├── privacy/
├── compliance/
├── migration/
├── testing/
├── decisions/
└── components/
    └── README.md
```

Every implemented source file shall have corresponding engineering documentation describing its purpose, authority, dependencies, invariants, failure semantics, security requirements and verification.

### Part XLII — User experience

### 138\. Government fiscal workspace

### Public Finance

Illustrative national government

Fiscal year · Synthetic data · Reporting currency USD

Approved expenditure

### $12.0B

Actual expenditure

### $7.2B

Revenue collected

### $6.8B

Cash revenue less expenditure

### −$400M

Outstanding commitments

### $1.8B

Uncommitted appropriation

### $3.0B

### Budget utilisation

● Spent 60%● Committed 15%● Available 25%

Fiscal strategy

Appropriations and warrants

Revenue administration

Public expenditure

Intergovernmental transfers

Public debt and guarantees

Public investment

Fiscal transparency

Legislative oversight

### 139\. Government expenditure by function

### Public expenditure composition

Illustrative expenditure allocationActual functional classifications shall follow the applicable approved classification framework.

### 140\. Fiscal performance dashboard

### Revenue and expenditure trends

Synthetic monthly amounts in millions

### Budget execution by ministry

### 141\. Application navigation

```text
Public Finance
├── Overview
├── Government institutions
├── Fiscal strategy
│   ├── Fiscal frameworks
│   ├── Economic assumptions
│   ├── Fiscal rules
│   └── Fiscal sustainability
├── Budget governance
│   ├── Budget preparation
│   ├── Legislative authorisation
│   ├── Appropriations
│   ├── Supplementary budgets
│   ├── Virements
│   ├── Warrants
│   └── Allotments
├── Revenue
├── Expenditure
├── Public funds
├── Intergovernmental finance
├── Grants and development assistance
├── Public programmes
├── Public investment
├── Public assets
├── Public enterprises
├── Sovereign debt
├── Guarantees
├── Fiscal risks
├── Government finance statistics
├── Fiscal reports
├── Public transparency
├── Legislative oversight
├── Audit coordination
├── History
└── Settings
```

Capabilities shall be exposed progressively according to institutional profile, Book context, applicable authority and entitlement.

A rural authority shall not be required to configure sovereign borrowing or national fiscal strategy before managing its local finances.

### Part XLIII — Testing and verification

### 142\. Test architecture

```text
tests/
├── unit/
│   ├── fiscal_authority/
│   ├── fiscal_rules/
│   ├── appropriations/
│   ├── warrants/
│   ├── allotments/
│   ├── expenditure/
│   ├── revenue/
│   ├── transfers/
│   ├── borrowing/
│   ├── guarantees/
│   └── fiscal_statistics/
├── property/
│   ├── authority_validity.rs
│   ├── appropriation_conservation.rs
│   ├── virement_conservation.rs
│   ├── transfer_allocation_conservation.rs
│   ├── borrowing_ceiling_correctness.rs
│   ├── guarantee_ceiling_correctness.rs
│   ├── consolidation_correctness.rs
│   ├── stock_flow_consistency.rs
│   ├── fiscal_balance_identity.rs
│   ├── idempotency.rs
│   └── temporal_consistency.rs
├── integration/
│   ├── budgeting/
│   ├── accounting/
│   ├── treasury/
│   ├── taxation/
│   ├── procurement/
│   ├── payables/
│   ├── projects/
│   ├── payroll/
│   ├── pensions/
│   ├── reporting/
│   └── audit/
├── jurisdiction/
├── concurrency/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── recovery/
├── security/
├── privacy/
├── migration/
├── interoperability/
├── performance/
└── conformance/
```

Cross-domain integration tests shall execute through approved application and integration-suite boundaries.

### 143\. Benchmarks

```text
benches/
├── fiscal_authority_validation.rs
├── appropriation_authority_lookup.rs
├── expenditure_authority_validation.rs
├── concurrent_expenditure_requests.rs
├── fiscal_transfer_allocation.rs
├── institutional_population_query.rs
├── fiscal_statistics_generation.rs
├── fiscal_consolidation.rs
├── historical_fiscal_reporting.rs
├── fiscal_projection_rebuild.rs
└── large_government_workload.rs
```

### 144\. Performance engineering

```text
src/performance_engineering/
├── mod.rs
├── resource_requirements.rs
├── authority_lookup_requirements.rs
├── expenditure_workload.rs
├── revenue_workload.rs
├── consolidation_workload.rs
├── statistical_reporting_workload.rs
├── historical_query_requirements.rs
├── bulk_operation_requirements.rs
├── projection_workload.rs
├── backpressure_requirements.rs
└── performance_evidence.rs
```

The architecture shall target scalability from a small local authority to national governments processing billions of financial facts, subject to demonstrated capacity.

No arbitrary business population limits shall be embedded into the engine. Configurable resource protection, pagination and bounded processing remain mandatory.

### 145\. Independent verification

```text
src/verification/
├── mod.rs
├── invariant_verification.rs
├── fiscal_authority_verification.rs
├── appropriation_verification.rs
├── expenditure_verification.rs
├── revenue_verification.rs
├── transfer_verification.rs
├── borrowing_verification.rs
├── guarantee_verification.rs
├── fiscal_statistics_verification.rs
├── consolidation_verification.rs
├── fiscal_reconciliation_verification.rs
├── disclosure_verification.rs
├── migration_verification.rs
├── recovery_verification.rs
└── independent_verification.rs
```

### 146\. Verification evidence

```text
verification/
├── requirements-matrix.md
├── invariants-matrix.md
├── ownership-matrix.md
├── integration-matrix.md
├── jurisdiction-matrix.md
├── fiscal-control-matrix.md
├── statistical-conformance-matrix.md
├── security-matrix.md
├── privacy-matrix.md
├── failure-matrix.md
├── concurrency-matrix.md
├── migration-matrix.md
├── performance-matrix.md
└── readiness-assessment.md

evidence/
├── test-results/
├── conformance/
├── benchmarks/
├── fiscal-controls/
├── security/
├── privacy/
├── recovery/
├── migration/
└── release/
```

Verification evidence shall identify the exact repository commit, configuration, backend and reproducible test environment.

### Part XLIV — Mandatory Public Finance invariants

### 147\. Normative correctness contract

The following 100 invariants constitute the proposed minimum Public Finance correctness contract.

| ID     | Mandatory invariant                                                                                                     |
| ------ | ----------------------------------------------------------------------------------------------------------------------- |
| PF-001 | Every operation has an authorised institutional context.                                                                |
| PF-002 | Book and organisation isolation is enforced.                                                                            |
| PF-003 | Fiscal authority identities remain stable.                                                                              |
| PF-004 | Fiscal authority revisions remain traceable.                                                                            |
| PF-005 | Statutory authority remains distinct from system access.                                                                |
| PF-006 | Delegated authority cannot exceed its parent authority.                                                                 |
| PF-007 | Expired authority cannot authorise new operations.                                                                      |
| PF-008 | Revoked authority cannot authorise new operations.                                                                      |
| PF-009 | Legislative instruments preserve provenance.                                                                            |
| PF-010 | Applicable legislative effective dates are enforced.                                                                    |
| PF-011 | Fiscal jurisdictions remain extensible.                                                                                 |
| PF-012 | Government structures remain configurable.                                                                              |
| PF-013 | Institutional classifications preserve validity intervals.                                                              |
| PF-014 | Fiscal classifications remain versioned.                                                                                |
| PF-015 | Fiscal classifications do not duplicate accounting postings.                                                            |
| PF-016 | Public fund mandates remain distinct from fund accounting.                                                              |
| PF-017 | Restricted public resources cannot be diverted without authority.                                                       |
| PF-018 | Fiscal assumptions preserve provenance.                                                                                 |
| PF-019 | Forecasts remain distinct from actual financial results.                                                                |
| PF-020 | Fiscal rules remain jurisdiction-specific.                                                                              |
| PF-021 | Fiscal rule breaches remain traceable.                                                                                  |
| PF-022 | Escape clauses require applicable authority.                                                                            |
| PF-023 | Fiscal space does not independently authorise expenditure.                                                              |
| PF-024 | Proposed budgets remain distinct from approved budgets.                                                                 |
| PF-025 | Original approved budgets remain historically accessible.                                                               |
| PF-026 | Revised budgets preserve their authorisation history.                                                                   |
| PF-027 | Appropriations require applicable statutory authority.                                                                  |
| PF-028 | Budgeting remains authoritative for appropriation quantities.                                                           |
| PF-029 | Public Finance does not maintain duplicate appropriation balances.                                                      |
| PF-030 | Appropriation purpose restrictions are enforced.                                                                        |
| PF-031 | Appropriation time restrictions are enforced.                                                                           |
| PF-032 | Appropriation lapses remain historically traceable.                                                                     |
| PF-033 | Carry-forward requires applicable authority.                                                                            |
| PF-034 | Supplementary budgets preserve legislative authority.                                                                   |
| PF-035 | Virements preserve authorised resource totals.                                                                          |
| PF-036 | Warrants cannot exceed applicable authority.                                                                            |
| PF-037 | Allotments cannot exceed applicable authority.                                                                          |
| PF-038 | Expenditure ceilings remain independently verifiable.                                                                   |
| PF-039 | Commitments require applicable budget control.                                                                          |
| PF-040 | Commitments cannot be counted twice.                                                                                    |
| PF-041 | Expenditure cannot silently bypass appropriation control.                                                               |
| PF-042 | Exceptional expenditure requires explicit authority.                                                                    |
| PF-043 | Expenditure verification preserves source evidence.                                                                     |
| PF-044 | Cash availability remains distinct from spending authority.                                                             |
| PF-045 | Financial recognition remains within Accounting.                                                                        |
| PF-046 | Public Finance does not independently post journals.                                                                    |
| PF-047 | Ledger Core remains authoritative for posting integrity.                                                                |
| PF-048 | Arrears derive from applicable outstanding obligations.                                                                 |
| PF-049 | Emergency authority is limited and traceable.                                                                           |
| PF-050 | Contingency reserves respect statutory purposes.                                                                        |
| PF-051 | Tax calculations are not duplicated.                                                                                    |
| PF-052 | Revenue classifications preserve applicable economic meaning.                                                           |
| PF-053 | Revenue refunds require applicable authority.                                                                           |
| PF-054 | Revenue write-offs require applicable authority.                                                                        |
| PF-055 | Missing revenue information cannot silently become zero.                                                                |
| PF-056 | Revenue sharing formulas are reproducible.                                                                              |
| PF-057 | Fiscal transfer allocations reconcile to distributable resources.                                                       |
| PF-058 | Conditional transfers preserve their restrictions.                                                                      |
| PF-059 | Intergovernmental transfers preserve counterparty identity.                                                             |
| PF-060 | Internal transfers cannot inflate consolidated fiscal totals.                                                           |
| PF-061 | Public grant utilisation remains traceable.                                                                             |
| PF-062 | Subsidy authority remains distinct from benefit calculation.                                                            |
| PF-063 | Programme outcomes preserve measurement definitions.                                                                    |
| PF-064 | Public investment authority remains distinct from project execution.                                                    |
| PF-065 | Public procurement execution is not duplicated.                                                                         |
| PF-066 | Public contract authority remains distinct from contract ownership.                                                     |
| PF-067 | Public asset accounting is not duplicated.                                                                              |
| PF-068 | Sovereign fund governance remains distinct from portfolio management.                                                   |
| PF-069 | Treasury remains authoritative for cash management.                                                                     |
| PF-070 | Public debt records have one authoritative owner.                                                                       |
| PF-071 | Borrowing requires applicable statutory authority.                                                                      |
| PF-072 | Borrowing ceilings are independently verifiable.                                                                        |
| PF-073 | Guarantees preserve applicable authority and exposure.                                                                  |
| PF-074 | Contingent exposures remain distinct from recognised liabilities.                                                       |
| PF-075 | Actuarial mathematics is not duplicated.                                                                                |
| PF-076 | Fiscal risk models preserve assumptions and uncertainty.                                                                |
| PF-077 | Currency aggregation requires a consistent monetary basis.                                                              |
| PF-078 | Fiscal aggregates preserve reporting boundaries.                                                                        |
| PF-079 | Fiscal ratios preserve their denominator and period.                                                                    |
| PF-080 | Undefined fiscal ratios cannot silently become zero.                                                                    |
| PF-081 | Statistical adjustments cannot silently modify accounting records.                                                      |
| PF-082 | Fiscal consolidation preserves original institutional records.                                                          |
| PF-083 | Consolidation eliminations remain independently traceable.                                                              |
| PF-084 | Fiscal snapshots preserve their historical revisions.                                                                   |
| PF-085 | Provisional information remains distinguishable from certified results.                                                 |
| PF-086 | Audit independence is preserved.                                                                                        |
| PF-087 | Public disclosures require applicable authority.                                                                        |
| PF-088 | Confidential information is protected from unauthorised disclosure.                                                     |
| PF-089 | Fiscal integrity signals do not independently establish wrongdoing.                                                     |
| PF-090 | Duplicate operations are idempotent.                                                                                    |
| PF-091 | Concurrent conflicting revisions are detected.                                                                          |
| PF-092 | Offline operations respect delegated authority and capacity.                                                            |
| PF-093 | Synchronisation cannot silently overwrite confirmed authority.                                                          |
| PF-094 | Federated institutions retain independent authority.                                                                    |
| PF-095 | Recovery cannot duplicate budget or financial effects.                                                                  |
| PF-096 | Projections remain reconstructable and freshness-aware.                                                                 |
| PF-097 | Queries cannot silently truncate authoritative populations.                                                             |
| PF-098 | Historical migration preserves original evidence and uncertainty.                                                       |
| PF-099 | New jurisdictions do not require rewriting the core engine.                                                             |
| PF-100 | Fiscal legality, financial correctness, privacy and accountability cannot be sacrificed for performance or convenience. |

### Part XLV — Implementation roadmap

### 148\. Proposed implementation sequence

| Stage | Deliverable                                             |
| ----- | ------------------------------------------------------- |
| 1     | Complete repository governance discovery                |
| 2     | Audit existing appropriation control implementation     |
| 3     | Audit existing sovereign treasury implementation        |
| 4     | Audit existing fund accounting implementation           |
| 5     | Identify existing fiscal record consumers               |
| 6     | Reconcile Budgeting ownership                           |
| 7     | Reconcile Treasury ownership                            |
| 8     | Reconcile Accounting ownership                          |
| 9     | Approve Public Finance normative contract               |
| 10    | Register crate and foundational types                   |
| 11    | Implement public institutional classifications          |
| 12    | Implement fiscal authority                              |
| 13    | Implement legislative references                        |
| 14    | Implement fiscal policies                               |
| 15    | Implement fiscal classifications                        |
| 16    | Implement statutory public fund mandates                |
| 17    | Implement fiscal strategy                               |
| 18    | Implement fiscal frameworks                             |
| 19    | Implement fiscal rules                                  |
| 20    | Implement budget preparation coordination               |
| 21    | Implement legislative budget authorisation              |
| 22    | Implement appropriation governance                      |
| 23    | Implement supplementary budgets                         |
| 24    | Implement virements                                     |
| 25    | Implement warrants and allotments                       |
| 26    | Implement expenditure authority validation              |
| 27    | Integrate authoritative Budgeting controls              |
| 28    | Integrate Procurement and Purchases                     |
| 29    | Integrate Accounting and ledger receipts                |
| 30    | Integrate Treasury coordination                         |
| 31    | Complete first end-to-end expenditure vertical slice    |
| 32    | Implement public revenue administration                 |
| 33    | Integrate Taxation                                      |
| 34    | Implement intergovernmental transfers                   |
| 35    | Implement fiscal equalisation                           |
| 36    | Implement grants and development assistance             |
| 37    | Implement subsidies and social expenditure coordination |
| 38    | Implement public programmes                             |
| 39    | Implement performance budgeting                         |
| 40    | Implement public investment governance                  |
| 41    | Implement public asset governance                       |
| 42    | Implement public enterprise oversight                   |
| 43    | Implement sovereign fund governance                     |
| 44    | Implement borrowing authority                           |
| 45    | Implement guarantees and on-lending                     |
| 46    | Implement contingent fiscal exposures                   |
| 47    | Implement actuarial integration                         |
| 48    | Implement fiscal sustainability                         |
| 49    | Implement fiscal equity and incidence                   |
| 50    | Implement climate and disaster finance                  |
| 51    | Implement government finance statistics                 |
| 52    | Implement fiscal aggregates                             |
| 53    | Implement fiscal consolidation                          |
| 54    | Implement fiscal reconciliation                         |
| 55    | Implement fiscal reporting                              |
| 56    | Implement public transparency                           |
| 57    | Implement legislative oversight                         |
| 58    | Integrate independent audit                             |
| 59    | Implement fiscal integrity and intelligence             |
| 60    | Implement institutional and jurisdiction profiles       |
| 61    | Verify offline spending authority                       |
| 62    | Verify synchronisation conflicts                        |
| 63    | Verify concurrency                                      |
| 64    | Verify distributed operation                            |
| 65    | Verify federation                                       |
| 66    | Verify crash recovery                                   |
| 67    | Complete legacy fiscal record migration                 |
| 68    | Reconcile API compatibility                             |
| 69    | Integrate government application interfaces             |
| 70    | Complete cross-backend conformance                      |
| 71    | Complete statistical conformance verification           |
| 72    | Complete security and privacy verification              |
| 73    | Complete performance and scalability verification       |
| 74    | Complete per-file engineering documentation             |
| 75    | Conduct independent D4 assessment                       |

Financial correctness, security, authority validation, privacy and recovery shall be implemented from the first operational stage.

### 149\. First end-to-end vertical slice

The first implementation shall demonstrate a government institution purchasing medical equipment for a public hospital.

* Identify the authorised public institution and spending officer.

* Register the applicable legislative appropriation authority.

* Reference the authoritative approved Budgeting appropriation.

* Establish the applicable warrant and allotment.

* Validate the statutory purpose of the proposed purchase.

* Reserve budget capacity atomically through Budgeting.

* Execute the applicable procurement process.

* Establish the purchase and contractual commitment.

* Verify delivery and acceptance of the medical equipment.

* Recognise the applicable asset and supplier liability.

* Obtain authoritative financial commitment receipts.

* Coordinate authorised settlement through Treasury.

* Reconcile budget consumption without double-counting commitments.

* Update fiscal and public investment projections.

* Produce authorised expenditure and public accountability reports.

* Demonstrate crash recovery without duplicate expenditure or financial effects.

### Part XLVI — D4 readiness assessment

### 150\. Proposed acceptance gates

### Public Finance D4 acceptance tracker

### 0/45

### 0%

Manual acceptance checklist. No completed implementation verification is asserted.

Repository governance reconciled

Existing appropriation implementation fully audited

Existing sovereign treasury implementation fully audited

Existing fund accounting implementation fully audited

Existing fiscal consumers audited

Authority ownership approved

Safe Rust enforced

Institutional isolation verified

Statutory authority verified

Delegated authority verified

Fiscal classifications verified

Public fund restrictions verified

Fiscal rules verified

Budget authorisation verified

Appropriation authority verified

Virement conservation verified

Warrants and allotments verified

Expenditure authority verified

Concurrent budget reservations verified

Public revenue integration verified

Intergovernmental transfers verified

Fiscal equalisation verified

Public investment governance verified

Borrowing authority verified

Guarantee exposure verified

Actuarial integration verified

Fiscal statistics verified

Fiscal aggregate identities verified

Consolidation verified

Accounting reconciliation verified

Ledger receipt integration verified

Continuous fiscal reporting verified

Public disclosure controls verified

Independent audit integration verified

Offline authority verified

Synchronisation conflicts verified

Distributed operation verified

Federated authority verified

Crash recovery verified

Legacy migration verified

Cross-backend conformance verified

Security and privacy verified

Performance evidence completed

Per-file documentation completed

Independent D4 assessment approved

Copy checklistReset

### Part XLVII — Final architectural boundaries

### 151\. What Public Finance must never duplicate

Public Finance shall not contain another:

* Ledger Core or financial posting engine.

* Accounting recognition engine.

* Fund accounting engine.

* Budget calculation or appropriation balance engine.

* Treasury cash management engine.

* Sovereign debt register.

* Tax calculation engine.

* Payroll calculation engine.

* Pension valuation engine.

* Insurance calculation engine.

* Asset register.

* Procurement execution engine.

* Project management engine.

* Contract engine.

* General organisation registry.

* Statistical mathematics library.

* Actuarial mathematics library.

* Workflow engine.

* Automation scheduler.

* Database engine.

* Distributed runtime.

* Authentication or authorisation engine.

* Independent auditing engine.

* General-purpose reporting engine.

### 152\. Final authority architecture

Public Finance

Statutory fiscal authority, government resource governance and public accountability

Budgeting

Appropriation capacity

Treasury

Cash and financing

Taxation

Tax administration

Procurement

Public sourcing execution

Assets

Public asset records

Projects

Investment execution

Payroll

Public remuneration

Risk

Risk assessment

Accounting

Financial recognition, measurement and statements

Ledger Core

Authoritative financial recording integrity

Audit

Independent assurance

Reporting

Authorised information delivery

Conceptual authority relationships coordinated through approved application contracts, not direct Cargo dependencies.

### Part XLVIII — Repository verification status

### 153\. Actual inspection results

| Verification activity                               | Status                               |
| --------------------------------------------------- | ------------------------------------ |
| Actual Vimbai repository accessed                   | Completed                            |
| Exact repository commit pinned                      | Completed                            |
| All 345 business domain entries inspected           | Completed                            |
| Public Finance directory existence checked          | Confirmed absent                     |
| Existing appropriation control source identified    | Completed                            |
| Appropriation control source inspected              | Partial — 4,500 of 12,346 characters |
| Sovereign treasury source inspected                 | Partial — 4,500 of 13,072 characters |
| Fund accounting source inspected                    | Partial — 4,500 of 10,733 characters |
| Existing Budgeting Cargo manifest inspected         | Complete                             |
| Repository engineering constitution inspected       | Partial — 4,500 of 66,436 characters |
| International fiscal framework references consulted | Completed                            |
| Complete neighbouring design reconciliation         | Pending                              |
| Complete source and consumer audit                  | Pending                              |
| Complete architectural decision reconciliation      | Pending                              |
| Proposed fiscal-position ownership migration        | Requires approval                    |
| Proposed appropriation corrections                  | Require architectural reconciliation |
| Implementation                                      | Not performed                        |
| Compilation                                         | Not performed                        |
| Conformance testing                                 | Not performed                        |
| D4 readiness                                        | Not established                      |
| Repository modification                             | Not performed                        |

The repository was read before preparing this design. However, the source inspection was bounded, and I have not completed every discovery requirement specified in `AGENTS.md`.

The proposed directory architecture, statutory authority model and fiscal-position ownership migration are new design decisions, not descriptions of already implemented functionality.

### Part XLIX — Final architectural recommendation

### 154\. Institutional vision

Vimbai should establish `domains/public_finance/` as a dedicated public financial governance domain.

Its primary responsibility shall be:

The complete, secure, historically traceable, legally authorised and independently verifiable administration of public financial resources, fiscal policy, statutory expenditure authority and government accountability.

The resulting architecture should enable Vimbai to serve as the foundation of:

| System                                 | Capability                           |
| -------------------------------------- | ------------------------------------ |
| IFMIS                                  | Integrated financial management      |
| PFMIS                                  | Public financial management          |
| Government ERP                         | Integrated public administration     |
| Fiscal management system               | Fiscal strategy and monitoring       |
| Budget execution system                | Statutory expenditure administration |
| Government finance statistics system   | Fiscal statistical reporting         |
| Public investment management system    | Government investment governance     |
| Intergovernmental fiscal system        | Transfers and decentralised finance  |
| Fiscal transparency platform           | Public accountability                |
| Legislative financial oversight system | Budget and expenditure scrutiny      |

The same engine should support a small rural authority, a municipality, a ministry, an entire national government or a federation of independently administered governments.

Public Finance shall provide the statutory and institutional intelligence of government financial management, while Vimbai's existing financial domains provide the authoritative calculations, transactions, accounting, treasury operations and financial recording.

This separation is essential to making Vimbai a universal financial infrastructure rather than a collection of disconnected sector-specific accounting systems.


## Candidate 121: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md#L166). The master separates public fiscal authority and fiscal accountability from Budgeting, Treasury and Accounting. Archived target counts are planning coverage, not completed qualification or a jurisdiction-specific legal conclusion.

Reconciliation rule: A fiscal report projection carries the fiscal year, institution and separate amount/currency basis; reported availability is not a statutory mandate or treasury receipt. See [G](PUBLIC-FINANCE-ACCEPTANCE-152.md#g) (NotRun).

File-specific proposed acceptance (NotRun): Two fictional institutional reports contain USD100 available and EUR100 restricted at the same cut. Preserve two currency buckets and the distinct basis labels; neither the display nor a matching amount creates a disbursement, mandate or ledger posting.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

## Ownership

This file owns statutory authority and public finance close target design.

## Does not own

This file does not own reusable budget arithmetic, ledger posting, clearance, report rendering or external transfers.

## Invariants

Revision 70 source evidence: Pinned source rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md (blob 6eb73fd5ad2436aabd08a7981132303a6c29a08a): The pinned tree holds only the design and defines separate Public Finance, Budgeting, Treasury and Accounting authorities.

Required behavior: Implement qualified statutory decisions independently of capacity, cash and posting. No law or statutory conclusion is supplied by this design.

Revision 37 source observation at 2187ba166dcc (blob 6eb73fd5ad2436aabd08a7981132303a6c29a08a): Pinned directory is design-only; working compatibility paths are in Budgeting, Treasury, and Accounting.
Proposed protected behavior: Statutory authorization, allocation, cash release, expenditure recognition, fund restriction and published evidence are independent. Do not register a new ledger authority.

## Integration

```text
signed institutional instrument and approved evidence
   ↓
public finance authority and accountable owner handoffs
   ↓
qualified Budgeting, Treasury, Accounting and Reporting consumers
```

## Scalability

No semantic limit is imposed on institution, fund, instrument or exact amount cardinality. Enforce authorization and per-scope resource budgets.

## Determinism

Freeze legal revision, cut, currency and tie-breaking order; replay only with the original scope and identity.

## Resource safety

Use Safe Rust and bounded native concurrency. No external waits under write locks.

## Errors

Distinguish incomplete, refused, stale version, insufficient authority, unsupported atomicity and unknown commit.

## Serialization

Signed authority revision, effective cut, source digest and owner-specific receipt.

## Testing

Proposed acceptance IDs PF01, PF02, PF04, PF06, PF09, PF13, PF14, PF15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

PF70-01 (NotRun): A proposed spending plan and a separate approved appropriation for the same programme are available. Expected: Only qualified approval creates statutory authority. A planning record and approval receipt never imply cash or ledger posting. PF70-05 (NotRun): A capital-restricted receipt arrives while unrelated operating expenditure has capacity but no eligible funds. Expected: Do not authorise prohibited use or assume unrestricted cash; expose restricted source and reason. PF70-08 (NotRun): Payment request and bank confirmation arrive in stages after accounting recognised an obligation. Expected: Respect cash, payment and posted states independently. Request is not settlement; cash confirmation is not journal proof.


---




---

### Revision 37: statutory control and fiscal evidence handoff

**Status and ownership.** The directory has no working Rust crate at the pinned source. Continue serving the Budgeting, Treasury and Accounting compatibility APIs. Protected authority requires an identified instrument, institutional approval and scoped evidence; this contract specifies state/evidence, not what any jurisdiction requires. Public Finance owns legal-instrument records and warrant applicability; Budgeting owns qualified reservation and consumption under those records; Treasury owns cash and debt evidence; Accounting owns financial effects; Ledger Services verifies durable posting. Reporting composes editions only from eligible evidence. No Vimbai custody or money movement.

**Inputs.** Cut = (tenant, Book, institution, fiscal period, basis, classification revision, as-of sequence). Controlled slice adds fund, programme, appropriation line, currency, authority revision and allotment revision. Publish typed draft/enacted/suspended/expired/superseded instruments, with inclusive start and exclusive end, approval checks, explicit spending kind and supersession links. Do not reuse the legal identifier as an operation key or accept bare source titles as authorization. Commands are Reserve, ReleaseReservation, ConsumeReservation, RecordRefund, AmendAuthority, TransferAuthority (virement), and Close. Each carries expected slice revision(s), original operation identity and canonical digest, interpreted effective date, typed positive exact amount (except Close), and verified authority reference. A source transaction reference is required where there is an existing movement to apply or reverse. Validate trusted scope, state, version and exact decimal/currency before any mutation. Use actor role evaluated against current authorization and approval delegation, not from a caller label.

**Amounts and effects.** Per slice, enforce available = allotted − reserved-open − net-consumed; allotted cannot exceed currently enacted authority, and each balance must remain nonnegative. Running balance is bounded by evidence, not compile-time data limits. Consumption of a named reservation decreases its open amount and increases consumed by equal amounts; prevents commit-and-spend double deduction. Uncommitted direct expenditure is outside the protected initial path, not silently allowed. Release cannot exceed the originating reservation's open balance. Refund means independently verified return/credit as defined for the jurisdiction; cap it by the linked consumed amount less prior refunds. If reinstatement is allowed by the effective instrument and period, decrease net-consumed once. Otherwise record refund without releasing spending authority; that record is available for Accounting and reporting but does not increase current allotment. Expenditure/commitment ledger effects remain independent; no accounting publication on budget receipt alone.

**Amendment and concurrency.** Authoritative revisions are append-only. No decrease below reserved + consumed and no retroactive ordinary mutation in a closed slice. A virement changes equal amounts in two same-currency slices only under an approval permitting both, preserving the aggregate; require ordered stable keys and an atomic transaction across both slices. Cross-authority/backend operation without qualified atomic domain fails closed before effects. Apply an atomic expected-version compare, movement, resulting projection and scoped idempotency receipt; no separate POST after the accepted effect. Replay same operation with identical digest returns original receipt after current read authorization; different digest conflicts. On ambiguous network or process failure query the original key and owner effect; no new key, automatic reversal or negative balance. Process bounded work with native Safe Rust; do not await external evidence while holding state locks.

**Cash, debt and published reports.** Warrant/cleared balance is independent of authorized spending. An offline draft does not reserve funds or permit disbursement. Qualified account/debt summaries group by currency and cut; explicit conversion reference, timestamp, rate, basis and rounding required for combined presentation. Distinguish debt balances, service schedules, external movements, applied settlement, and posted effects. Fiscal positions are versioned by entity, period, classification and basis, not country alone. Ratios are optional qualified projections with comparable numerator/denominator and a positive denominator; unknown or withheld is not zero. Signed edition pins complete source coverage plus scope, currency and effective cut. Late corrections form a new edition linked to the original. Nothing inferred from a matching total grants publication or modifies old published bytes.

**Migration and rollout.** Inventory aliases, Book membership, controlled slice keys, preserved legacy statuses and original payload digests. Compare dimension and period coverage plus complete authorized movement history, not totals only. Where transactions survived but summary failed, preserve both, flag ambiguity and obtain owner decision at a chosen cut. Keep only recoverable prior fiscal years as evidence; explicitly show missing years. Replay protected fixtures against both legacy view and protected view, preserving legacy shape and recording intentional semantic differences. Next qualify concurrent changes, crash readback and isolated restore; activate protected writes only after all owner evidence exists. If rollback cannot preserve newly committed receipts, fence legacy writers, keep authorized read access and repair forward. PF01–PF15 remain design fixtures until run against the selected backing store.


#### Revision 70: Fiscal control evidence

Pinned source rust/crates/domains/public_finance/PUBLIC-FINANCE-DESIGN.md (blob 6eb73fd5ad2436aabd08a7981132303a6c29a08a): The pinned tree holds only the design and defines separate Public Finance, Budgeting, Treasury and Accounting authorities.

Proposed: Implement qualified statutory decisions independently of capacity, cash and posting. No law or statutory conclusion is supplied by this design.

Acceptance: PF70-01 (NotRun): A proposed spending plan and a separate approved appropriation for the same programme are available. Expected: Only qualified approval creates statutory authority. A planning record and approval receipt never imply cash or ledger posting. PF70-05 (NotRun): A capital-restricted receipt arrives while unrelated operating expenditure has capacity but no eligible funds. Expected: Do not authorise prohibited use or assume unrestricted cash; expose restricted source and reason. PF70-08 (NotRun): Payment request and bank confirmation arrive in stages after accounting recognised an obligation. Expected: Respect cash, payment and posted states independently. Request is not settlement; cash confirmation is not journal proof.

#### Revision 70: Fiscal authority, cash and accountability protocol

Bind a fiscal authority request to `(institution, tenant, book, fiscal_period, fund, vote, programme, purpose, currency, instrument_revision, warrant_revision, request_operation_id, immutable_digest)`. Validate the instrument, approved conditions and exact effective and recorded cuts before generating authority evidence. Public Finance decides the statutory scope and references Security for current authority; Budgeting supplies independent capacity effects, Treasury supplies available cash and settlement observations, Accounting decides recognition, and Ledger Services supplies durable financial posting evidence. One receipt cannot be substituted for another.

Before a transfer, check both scopes and revisions and verify permitted purposes, currencies and envelope. Atomic balance movement is owned by Budgeting; a Public Finance approval or a lost transport reply does not prove it happened. Cash and cross-institution transfers require their own observations; consolidation eliminates a matching pair only in a consolidated projection, never by editing the original institutions' books. Preserve balances per currency unless explicitly converting for a qualified reporting view.

An unused balance cannot activate next year's authority. Carry-forward binds prior and next fiscal year and competent authority, preserving original figures. Migration compares exact vote, fund, purpose and receipt relations under immutable historical cuts. Report generation, review, certification and independent assurance are separate. The domain remains design-only at the repository pin; these are contracts, not claims of current implementation or jurisdiction-specific legal advice.

### Rev152: Public Finance file-level implementation readiness

The repository-pinned Public Finance map contains 1,859 Rust paths. This overlay adds 1,749 missing colocated implementation contracts and retains previously documented paths. The crate is design-only. [Acceptance and ownership reconciliation](PUBLIC-FINANCE-ACCEPTANCE-152.md) separates statutory authority, Budgeting consumption, Accounting recognition, Treasury evidence and durable posting. No source or workflow was changed. Proposed acceptance remains NotRun.
