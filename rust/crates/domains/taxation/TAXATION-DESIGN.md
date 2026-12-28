**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI TAXATION

### Comprehensive domain architecture and engineering design specification

| Specification            | Definition                                                                                                |
| ------------------------ | --------------------------------------------------------------------------------------------------------- |
| Target directory         | rust/crates/domains/taxation/                                                                             |
| Existing package         | vimbai_service_tax                                                                                        |
| Proposed design document | TAXATION-DESIGN.md                                                                                        |
| Target readiness         | D4 — implementation readiness                                                                             |
| Implementation language  | Safe Rust                                                                                                 |
| Architecture             | Offline-first, sovereign, distributed, federated and resilient                                            |
| Primary responsibility   | Tax determination, obligations, assessments, returns, tax accounting requirements and lawful tax planning |
| Financial authority      | Ledger Core                                                                                               |
| Accounting authority     | Accounting                                                                                                |
| Mathematical authority   | Calculations                                                                                              |
| Jurisdiction coverage    | Global and extensible                                                                                     |
| Taxation models          | Direct, indirect, progressive, proportional, transactional, territorial and other applicable models       |
| Intended scale           | Individual offline Books through multinational organisations and governments                              |

### PART I — ACTUAL REPOSITORY VERIFICATION

### 1\. Existing repository structure

I accessed the actual Vimbai repository through the Repository Manager.

Verified commit:

`8d6cfb61a03f4d4ede7b90690a7bc2bd6150063d`

[View the verified Taxation crate](https://github.com/Benwellonedge28/Vimbai/tree/8d6cfb61a03f4d4ede7b90690a7bc2bd6150063d/rust/crates/domains/taxation)

The existing directory contains:

```text
rust/crates/domains/taxation/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── accounting.rs
    ├── compliance.rs
    ├── planning.rs
    └── rates.rs
```

Existing Rust source

### 64,159 bytes

accounting.rs

32,170 bytes

compliance.rs

13,092 bytes

planning.rs

11,141 bytes

rates.rs

6,724 bytes

lib.rs

1,032 bytes

### 2\. Existing package manifest

The actual `Cargo.toml` declares:

```toml
[package]
name = "vimbai_service_tax"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Tax services: rates and registration, the tax worked out on a transaction and returned for a period, withholding, deferred tax, and the compliance and planning services beside them. Every service here owns its own records and shares the store's Book scoping."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name and workspace conventions shall be preserved.

### 3\. Existing responsibilities

| File          | Existing responsibility                                                                                        |
| ------------- | -------------------------------------------------------------------------------------------------------------- |
| accounting.rs | Tax rates, registrations, transaction calculations, returns, withholding, deferred tax and liability reporting |
| compliance.rs | Tax obligations, filing status, compliance summaries and deadlines                                             |
| planning.rs   | Tax strategies, projected savings, implementation costs and recommendations                                    |
| rates.rs      | Applicable rate selection, default rates and inclusive/exclusive tax arithmetic                                |
| lib.rs        | Public exports and architectural documentation                                                                 |

The existing crate already establishes an important boundary:

Nothing in Taxation moves money. Collecting and paying taxes remains the responsibility of the accounting books and their authorised financial workflows.

That boundary shall be preserved.

### 4\. Verified architectural strengths

The existing implementation provides a foundation that should be strengthened rather than discarded:

* Safe Rust enforcement through `#![forbid(unsafe_code)]`.

* Use of `vimbai_common::Money`.

* Book-scoped persistent records.

* Shared tax-rate arithmetic.

* Effective-date rate selection.

* Tax-inclusive and tax-exclusive calculations.

* Tax obligation tracking.

* Tax strategy persistence.

* Existing unit tests documenting historical behaviour.

However, some of the behaviours deliberately preserved by those tests are unsuitable for a globally authoritative taxation system.

### 5\. Critical existing defects

| Verified behaviour                                          | Required correction                                          |
| ----------------------------------------------------------- | ------------------------------------------------------------ |
| VAT defaults to 20%                                         | Resolve authoritative jurisdiction-specific legislation      |
| GST defaults to 10%                                         | Remove universal production fallback                         |
| Sales tax defaults to 8%                                    | Resolve applicable national and subnational rules            |
| Unknown taxes default to 20%                                | Explicit unsupported or indeterminate result                 |
| First matching rate wins                                    | Deterministic legal precedence and conflict detection        |
| Missing rate percentage defaults to zero                    | Require validated rate definitions                           |
| Tax calculations round to two decimals                      | Apply legally applicable rounding policy                     |
| Rates represented using Money                               | Introduce dimensionally appropriate exact rate contracts     |
| Lists limited to 2,000 records                              | Complete indexed retrieval and cursor pagination             |
| Batch calculations persist sequentially                     | Explicit atomic or independently recoverable batch semantics |
| Invalid stored amounts may become zero during aggregation   | Explicit data-integrity failure                              |
| Dates compared as strings                                   | Validated temporal types and tax-point rules                 |
| Missing transaction type defaults to sale                   | Explicit transaction classification                          |
| Non-sale transactions treated as input tax in VAT breakdown | Apply actual eligibility and classification rules            |
| Liability schedule counts only filed returns                | Recognise obligations independently of filing status         |
| Filing an obligation updates its amount                     | Preserve original assessment and separate filing evidence    |
| Explicit zero filed amount treated like missing amount      | Distinguish zero from absent                                 |
| Filing status updated without external acknowledgement      | Separate preparation, submission and acceptance              |
| No obligations produces a 100% compliance score             | Distinguish verified compliance from incomplete information  |
| Upcoming deadlines fixed at 30 days                         | Configurable reporting horizon                               |
| Missing strategy risk defaults to low                       | Unknown risk must remain unknown                             |
| Tax planning uses a fixed ROI recommendation threshold      | Versioned lawful planning and suitability policies           |
| Planning ROI converted to floating point                    | Exact decision arithmetic                                    |
| Tax planning assumes savings cannot create refunds          | Model jurisdiction-specific refund and credit rules          |
| Strategy savings are added independently                    | Evaluate interactions and prevent double-counting            |

The existing default rate table is particularly dangerous for production.

These are historical software defaults, not verified tax rates for Zimbabwe or any other jurisdiction.

Taxation must never invent a tax obligation simply because a legally applicable rate could not be found.

### 6\. Critical cross-crate discovery: existing tax duplication

I also inspected the neighbouring Accounting crate at the same commit.

The following files already exist:

```text
rust/crates/domains/accounting/
└── src/
    ├── tax.rs
    ├── tax_ledger.rs
    └── taxes.rs
```

Their responsibilities are significant.

| Existing Accounting file | Verified responsibility                                                                                        |
| ------------------------ | -------------------------------------------------------------------------------------------------------------- |
| tax.rs                   | Reads posted tax amounts from the ledger and produces tax summaries                                            |
| tax_ledger.rs            | Reads tax account movements and posts tax settlements                                                          |
| taxes.rs                 | Defines Book-specific tax rules, effective dates, rates, applicable transactions and compound tax dependencies |

In particular, `accounting/src/taxes.rs` already supports:

* Configurable tax definitions.

* Effective-dated rates.

* Sales and purchase applicability.

* Tax collection and reclaim account mappings.

* Tax expense account mappings.

* Compound taxes through `applies_after`.

* Historical rate preservation.

Both Accounting and Taxation also use the existing `TAX_RATE` record kind.

This creates a genuine architectural overlap that must be resolved.

### Required ownership correction

| Responsibility                         | Proposed authoritative owner   |
| -------------------------------------- | ------------------------------ |
| Tax legislation and statutory rules    | Taxation                       |
| Tax rate determination                 | Taxation                       |
| Tax applicability                      | Taxation                       |
| Compound tax calculation               | Taxation                       |
| Tax exemptions and recoverability      | Taxation                       |
| Tax-specific accounting requirements   | Taxation                       |
| Chart of accounts and account mappings | Accounting / Ledger Services   |
| Tax journal preparation                | Accounting                     |
| Committed tax journal entries          | Ledger Core                    |
| Actual posted tax balances             | Ledger Core                    |
| Tax settlement accounting              | Accounting through Ledger Core |
| Statutory tax returns                  | Taxation                       |
| Report presentation and distribution   | Reporting                      |

The existing `accounting/src/taxes.rs` must not simply be copied into Taxation. Its tax determination responsibilities should be reconciled into a single canonical implementation, while accounting-specific mappings remain with Accounting.

Existing public functions and consumers must be preserved through compatible delegation until migration is complete.

### 7\. Other verified neighbouring components

At the same commit, I verified:

```text
rust/crates/domains/compliance/
├── COMPLIANCE-DESIGN.md
└── src/
    ├── lib.rs
    ├── privacy.rs
    ├── regulation.rs
    ├── risks.rs
    └── sox.rs

rust/crates/kernel/ledger-core/
├── LEDGER-DESIGN.md
└── src/
    ├── lib.rs
    ├── analytics.rs
    ├── double_entry.rs
    ├── hash_chain.rs
    └── reversal.rs
```

Taxation shall own tax-specific obligations and legal determination. General regulatory compliance, enterprise risk, privacy and audit infrastructure shall remain outside it.

### PART II — FUNDAMENTAL PURPOSE

### 8\. Universal taxation infrastructure

Vimbai Taxation shall become a jurisdiction-independent taxation system capable of determining, measuring, tracking, reconciling and administering applicable tax obligations throughout the economic lifecycle.

It shall serve individuals, households, communities, sole traders, partnerships, companies, cooperatives, trusts, foundations, non-profit organisations, financial institutions, governments and international organisations.

Taxation must support jurisdictions with different tax systems, including jurisdictions that impose no particular tax.

Adding a jurisdiction, tax type, tax rate, exemption, treaty, filing requirement or legislative amendment shall not require rewriting the taxation engine.

### 9\. End-to-end taxation architecture

Economic transaction

Sale, purchase, employment, investment, transfer or other taxable event

### Vimbai Taxation

Jurisdiction · Applicability · Tax base · Rate · Relief · Determination

Accounting

Recognition, classification and journal preparation

Ledger Core

Authoritative committed financial records

Tax reconciliation and assessment

Continuous tax position based on authoritative evidence

Returns

Obligations

Disclosures

Certificates

Planning

Reporting

Tax determination must occur as part of the transaction workflow where required.

Users should not have to wait until the end of a month or financial year to discover their available tax position.

### PART III — NON-DUPLICATION ARCHITECTURE

### 10\. Authoritative responsibility boundaries

| Component       | Responsibility                                                 |
| --------------- | -------------------------------------------------------------- |
| Taxation        | Tax rules, determination, assessments, obligations and returns |
| Ledger Core     | Authoritative financial postings and balances                  |
| Ledger Services | Ledger interfaces and control-account services                 |
| Accounting      | Financial recognition, journals and accounting classifications |
| Common          | Money, identifiers and shared foundational types               |
| Calculations    | Reusable mathematical algorithms                               |
| Compliance      | General regulatory obligations and compliance governance       |
| Reporting       | Report composition, dashboards and publication                 |
| Analytics       | Analytical models and benchmarking                             |
| Audit           | Independent assurance                                          |
| Payroll         | Employment remuneration and payroll processing                 |
| Equity          | Ownership and corporate capital events                         |
| Investment      | Investment instruments and portfolios                          |
| Assets          | Asset management and asset lifecycle                           |
| Inventory       | Stock quantities, movements and inventory facts                |
| Treasury        | Liquidity and financial settlement management                  |
| Finance         | Financial planning and capital decisions                       |
| Risk            | General risk assessment                                        |
| Identity        | Taxpayer and counterparty identity evidence                    |
| Books           | Book lifecycle and capabilities                                |
| Security        | Security policies and decisions                                |
| Access Control  | RBAC and ABAC                                                  |
| Documents       | Document rendering and artifact management                     |
| Multimodal      | Document extraction and OCR                                    |
| Intelligence    | Explainable reasoning and recommendations                      |
| Monetization    | Feature entitlements                                           |
| Runtime         | Scheduling and execution infrastructure                        |
| Database        | Persistence and transaction isolation                          |
| Synchronisation | Replication and distributed synchronisation                    |
| Application     | Cross-domain orchestration                                     |

The exact interfaces for components not exhaustively inspected must be reconciled before implementation.

### 11\. Prohibited duplication

Taxation shall not implement another:

* Financial ledger.

* General ledger posting engine.

* Accounting recognition engine.

* Payroll processing system.

* Payment processor.

* General-purpose compliance engine.

* Identity management system.

* Cryptographic library.

* Database engine.

* Distributed consensus mechanism.

* General-purpose reporting engine.

* Document rendering system.

* Authentication or authorisation system.

* General-purpose mathematical library.

Taxation shall own tax-specific economic facts and statutory obligations, but these shall not become an alternative source of committed financial balances.

### PART IV — ROOT DIRECTORY

### 12\. Proposed expanded root structure

```text
rust/crates/domains/taxation/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── TAXATION-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── definitions/
├── jurisdictions/
├── legislation/
├── treaties/
├── taxonomies/
├── policies/
├── profiles/
├── forms/
├── locales/
├── fixtures/
├── docs/
│
├── src/
├── tests/
├── benches/
└── examples/
```

All new directories described below are proposed expansions of the verified existing implementation.

### PART V — FOUNDATION

### 13\. Foundational tax contracts

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── tax_context.rs
│   ├── taxpayer_context.rs
│   ├── jurisdiction_context.rs
│   ├── organisation_context.rs
│   ├── book_context.rs
│   ├── tax_scope.rs
│   ├── effective_date.rs
│   ├── observation_time.rs
│   ├── provenance.rs
│   ├── version.rs
│   ├── uncertainty.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── tax.rs
│   ├── tax_type.rs
│   ├── tax_rule.rs
│   ├── tax_rate.rs
│   ├── tax_base.rs
│   ├── tax_event.rs
│   ├── tax_determination.rs
│   ├── tax_assessment.rs
│   ├── tax_obligation.rs
│   ├── tax_credit.rs
│   ├── tax_return.rs
│   ├── tax_adjustment.rs
│   ├── tax_registration.rs
│   ├── tax_evidence.rs
│   └── tax_status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── legislation_provider.rs
    ├── jurisdiction_provider.rs
    ├── identity_provider.rs
    ├── accounting_provider.rs
    ├── ledger_provider.rs
    ├── calculation_provider.rs
    ├── compliance_provider.rs
    ├── authority_provider.rs
    ├── submission_provider.rs
    ├── policy_provider.rs
    └── operation_outcome.rs
```

Canonical types shall be defined once. The same tax obligation must not acquire incompatible representations in separate tax modules.

### PART VI — TAX REGISTRY

### 14\. Extensible tax definitions

```text
src/registry/
├── mod.rs
├── tax_registry.rs
├── tax_definition.rs
├── tax_identifier.rs
├── tax_namespace.rs
├── tax_classification.rs
├── tax_capabilities.rs
│
├── registration/
│   ├── mod.rs
│   ├── definition_registration.rs
│   ├── definition_validation.rs
│   ├── duplicate_definition_guard.rs
│   ├── dependency_validation.rs
│   └── registration_receipt.rs
│
├── discovery/
│   ├── mod.rs
│   ├── tax_discovery.rs
│   ├── jurisdiction_filter.rs
│   ├── taxpayer_filter.rs
│   ├── book_capability_filter.rs
│   └── applicable_tax_catalogue.rs
│
└── lifecycle/
    ├── mod.rs
    ├── tax_activation.rs
    ├── tax_revision.rs
    ├── tax_suspension.rs
    ├── tax_retirement.rs
    └── tax_history.rs
```

The registry must support newly introduced taxes without requiring new hardcoded enum variants throughout the system.

### PART VII — JURISDICTIONS

### 15\. Universal jurisdiction management

```text
src/jurisdictions/
├── mod.rs
├── jurisdiction.rs
├── jurisdiction_registry.rs
├── jurisdiction_reference.rs
├── jurisdiction_hierarchy.rs
├── jurisdiction_authority.rs
│
├── territorial/
│   ├── mod.rs
│   ├── national_jurisdiction.rs
│   ├── regional_jurisdiction.rs
│   ├── provincial_jurisdiction.rs
│   ├── municipal_jurisdiction.rs
│   ├── local_jurisdiction.rs
│   ├── special_economic_zone.rs
│   └── customs_territory.rs
│
├── determination/
│   ├── mod.rs
│   ├── jurisdiction_resolution.rs
│   ├── territorial_nexus.rs
│   ├── economic_nexus.rs
│   ├── residence_binding.rs
│   ├── source_jurisdiction.rs
│   ├── destination_jurisdiction.rs
│   ├── place_of_supply.rs
│   └── jurisdiction_conflict.rs
│
└── lifecycle/
    ├── mod.rs
    ├── jurisdiction_activation.rs
    ├── jurisdiction_revision.rs
    ├── territorial_change.rs
    └── historical_jurisdiction.rs
```

Tax jurisdiction must not be determined solely from a user's device location, citizenship or registered address.

Different taxes may apply different jurisdictional tests to the same transaction.

### PART VIII — LEGISLATION

### 16\. Versioned tax legislation

```text
src/legislation/
├── mod.rs
├── legislation_registry.rs
├── legislative_instrument.rs
├── legislation_reference.rs
├── legislative_authority.rs
├── legislation_version.rs
│
├── instruments/
│   ├── mod.rs
│   ├── tax_act.rs
│   ├── regulation.rs
│   ├── statutory_instrument.rs
│   ├── administrative_guidance.rs
│   ├── judicial_decision_binding.rs
│   └── tax_ruling.rs
│
├── temporal/
│   ├── mod.rs
│   ├── enactment_date.rs
│   ├── commencement_date.rs
│   ├── effective_period.rs
│   ├── retrospective_application.rs
│   ├── transitional_provision.rs
│   └── repeal.rs
│
├── interpretation/
│   ├── mod.rs
│   ├── legal_precedence.rs
│   ├── applicability_resolution.rs
│   ├── conflicting_provisions.rs
│   ├── interpretation_evidence.rs
│   └── unresolved_interpretation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── legislation_import.rs
    ├── legislation_validation.rs
    ├── legislation_review.rs
    ├── legislation_approval.rs
    ├── legislation_activation.rs
    └── legislation_supersession.rs
```

Every production statutory tax rule must be traceable to its applicable legal authority.

A user-defined rate may support legitimate local bookkeeping requirements, but it must not automatically be represented as a verified statutory rate.

### PART IX — TAX RULE ENGINE

### 17\. Declarative taxation rules

```text
src/rules/
├── mod.rs
├── rule_definition.rs
├── rule_registry.rs
├── rule_version.rs
├── rule_context.rs
├── rule_schema.rs
│
├── conditions/
│   ├── mod.rs
│   ├── taxpayer_condition.rs
│   ├── transaction_condition.rs
│   ├── jurisdiction_condition.rs
│   ├── product_condition.rs
│   ├── threshold_condition.rs
│   ├── temporal_condition.rs
│   └── evidence_condition.rs
│
├── expressions/
│   ├── mod.rs
│   ├── tax_expression.rs
│   ├── base_expression.rs
│   ├── rate_expression.rs
│   ├── relief_expression.rs
│   ├── threshold_expression.rs
│   ├── calculation_binding.rs
│   └── expression_validation.rs
│
├── composition/
│   ├── mod.rs
│   ├── rule_dependency.rs
│   ├── rule_dependency_graph.rs
│   ├── compound_rule.rs
│   ├── rule_precedence.rs
│   ├── rule_override.rs
│   └── cycle_detection.rs
│
└── execution/
    ├── mod.rs
    ├── rule_compilation.rs
    ├── determination_plan.rs
    ├── rule_evaluation.rs
    ├── evaluation_trace.rs
    ├── rule_conflict.rs
    └── evaluation_result.rs
```

The rule engine shall be deterministic, resource-bounded and declarative.

Untrusted jurisdiction packages must not execute arbitrary native code, access the filesystem or bypass security controls.

### PART X — TAX RATES

### 18\. Expansion of `rates.rs`

```text
src/rates/
├── mod.rs
├── rate.rs
├── rate_registry.rs
├── rate_definition.rs
├── rate_version.rs
├── rate_provenance.rs
│
├── models/
│   ├── mod.rs
│   ├── proportional_rate.rs
│   ├── progressive_rate.rs
│   ├── regressive_rate.rs
│   ├── fixed_amount_rate.rs
│   ├── per_unit_rate.rs
│   ├── marginal_rate.rs
│   ├── tiered_rate.rs
│   ├── minimum_rate.rs
│   ├── maximum_rate.rs
│   └── compound_rate.rs
│
├── schedules/
│   ├── mod.rs
│   ├── rate_schedule.rs
│   ├── tax_band.rs
│   ├── threshold.rs
│   ├── bracket_boundary.rs
│   ├── rate_indexation.rs
│   └── schedule_validation.rs
│
├── resolution/
│   ├── mod.rs
│   ├── effective_rate.rs
│   ├── applicable_rate.rs
│   ├── preferential_rate.rs
│   ├── treaty_rate.rs
│   ├── rate_precedence.rs
│   ├── overlapping_rate.rs
│   └── unresolved_rate.rs
│
└── lifecycle/
    ├── mod.rs
    ├── rate_registration.rs
    ├── rate_review.rs
    ├── rate_approval.rs
    ├── rate_activation.rs
    ├── rate_revision.rs
    └── rate_retirement.rs
```

The existing `default_rate()` production behaviour must be retired.

Rate resolution must return an explicit outcome:

| Outcome        | Meaning                                        |
| -------------- | ---------------------------------------------- |
| Applicable     | Verified applicable rate determined            |
| Zero-rated     | Legislation explicitly establishes a zero rate |
| Exempt         | Tax exemption applies                          |
| Outside scope  | Transaction is outside the tax's scope         |
| Not applicable | Tax does not apply to the circumstances        |
| Indeterminate  | Required information is unavailable            |
| Conflict       | Multiple incompatible rules remain unresolved  |
| Unsupported    | Required taxation model is not implemented     |

Zero-rated, exempt and outside-scope transactions must not be treated as interchangeable.

### PART XI — TAXPAYER MANAGEMENT

### 19\. Taxpayer-specific domain facts

```text
src/taxpayers/
├── mod.rs
├── taxpayer_reference.rs
├── taxpayer_profile.rs
├── taxpayer_classification.rs
├── taxpayer_status.rs
│
├── classifications/
│   ├── mod.rs
│   ├── individual.rs
│   ├── sole_trader.rs
│   ├── partnership.rs
│   ├── corporation.rs
│   ├── trust.rs
│   ├── foundation.rs
│   ├── cooperative.rs
│   ├── nonprofit.rs
│   ├── public_institution.rs
│   └── custom_taxpayer.rs
│
├── residence/
│   ├── mod.rs
│   ├── tax_residence.rs
│   ├── residence_evidence.rs
│   ├── dual_residence.rs
│   ├── residence_period.rs
│   └── residence_determination.rs
│
└── status/
    ├── mod.rs
    ├── taxable_person.rs
    ├── exempt_person.rs
    ├── withholding_agent.rs
    ├── registered_vendor.rs
    ├── nonresident_taxpayer.rs
    └── taxpayer_status_history.rs
```

Identity owns the taxpayer's underlying identity.

Taxation owns the tax consequences of that identity, economic activity, registration and residence.

### PART XII — TAX REGISTRATION

### 20\. Registration lifecycle

```text
src/registration/
├── mod.rs
├── registration.rs
├── registration_registry.rs
├── registration_reference.rs
├── registration_requirement.rs
│
├── eligibility/
│   ├── mod.rs
│   ├── mandatory_registration.rs
│   ├── voluntary_registration.rs
│   ├── turnover_threshold.rs
│   ├── activity_requirement.rs
│   └── registration_exemption.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration_application.rs
│   ├── registration_submission.rs
│   ├── registration_confirmation.rs
│   ├── registration_amendment.rs
│   ├── registration_suspension.rs
│   ├── deregistration.rs
│   └── registration_history.rs
│
└── evidence/
    ├── mod.rs
    ├── taxpayer_identifier_binding.rs
    ├── registration_certificate.rs
    ├── authority_confirmation.rs
    └── registration_verification.rs
```

A registration recorded by a user must not automatically be represented as registration confirmed by a tax authority.

### PART XIII — TAXABLE EVENTS

### 21\. Economic event classification

```text
src/events_taxable/
├── mod.rs
├── taxable_event.rs
├── taxable_event_reference.rs
├── event_classification.rs
├── event_context.rs
│
├── commercial/
│   ├── mod.rs
│   ├── sale.rs
│   ├── purchase.rs
│   ├── supply.rs
│   ├── import.rs
│   ├── export.rs
│   ├── discount.rs
│   ├── credit_note.rs
│   └── return_of_goods.rs
│
├── income/
│   ├── mod.rs
│   ├── employment_income.rs
│   ├── business_income.rs
│   ├── investment_income.rs
│   ├── rental_income.rs
│   ├── royalty_income.rs
│   └── dividend_income.rs
│
├── capital/
│   ├── mod.rs
│   ├── asset_disposal.rs
│   ├── asset_transfer.rs
│   ├── share_disposal.rs
│   ├── inheritance_event.rs
│   ├── gift_event.rs
│   └── restructuring_event.rs
│
└── timing/
    ├── mod.rs
    ├── tax_point.rs
    ├── invoice_date_binding.rs
    ├── payment_date_binding.rs
    ├── supply_date_binding.rs
    ├── recognition_date_binding.rs
    └── timing_resolution.rs
```

The date on which an accounting transaction is recognised may differ from the statutory tax point.

Both must remain distinguishable.

### PART XIV — TAX BASE DETERMINATION

### 22\. Taxable amount measurement

```text
src/bases/
├── mod.rs
├── tax_base.rs
├── tax_base_definition.rs
├── base_context.rs
├── base_determination.rs
│
├── monetary/
│   ├── mod.rs
│   ├── gross_amount_base.rs
│   ├── net_amount_base.rs
│   ├── taxable_income_base.rs
│   ├── taxable_profit_base.rs
│   ├── market_value_base.rs
│   ├── customs_value_base.rs
│   └── consideration_base.rs
│
├── nonmonetary/
│   ├── mod.rs
│   ├── quantity_base.rs
│   ├── weight_base.rs
│   ├── volume_base.rs
│   ├── energy_base.rs
│   ├── emissions_base.rs
│   └── property_measurement_base.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── discount_adjustment.rs
│   ├── allowance_adjustment.rs
│   ├── deduction_adjustment.rs
│   ├── related_party_adjustment.rs
│   ├── valuation_adjustment.rs
│   └── currency_adjustment.rs
│
└── verification/
    ├── mod.rs
    ├── source_fact_binding.rs
    ├── base_completeness.rs
    ├── base_validation.rs
    └── base_evidence.rs
```

Taxation shall support taxes based on physical quantities and other statutory measures, not only percentages of money.

### PART XV — TAX DETERMINATION

### 23\. Canonical determination engine

```text
src/determination/
├── mod.rs
├── determination_request.rs
├── determination_context.rs
├── determination_identity.rs
├── determination_result.rs
│
├── applicability/
│   ├── mod.rs
│   ├── taxpayer_applicability.rs
│   ├── transaction_applicability.rs
│   ├── jurisdiction_applicability.rs
│   ├── registration_applicability.rs
│   └── exemption_applicability.rs
│
├── calculation/
│   ├── mod.rs
│   ├── tax_exclusive.rs
│   ├── tax_inclusive.rs
│   ├── compound_tax.rs
│   ├── progressive_tax.rs
│   ├── per_unit_tax.rs
│   ├── minimum_tax.rs
│   ├── maximum_tax.rs
│   ├── tax_allocation.rs
│   └── calculation_binding.rs
│
├── execution/
│   ├── mod.rs
│   ├── determination_plan.rs
│   ├── single_determination.rs
│   ├── batch_determination.rs
│   ├── streaming_determination.rs
│   ├── determination_validation.rs
│   └── determination_receipt.rs
│
└── explanation/
    ├── mod.rs
    ├── applicable_rule_trace.rs
    ├── rate_explanation.rs
    ├── base_explanation.rs
    ├── relief_explanation.rs
    ├── rounding_explanation.rs
    └── determination_evidence.rs
```

Tax determination shall support a side-effect-free preview before a transaction is committed.

A preview must not create a tax liability or duplicate taxable event.

### 24\. Illustrative tax calculation

### Tax determination demonstration

Illustrative rates only — not jurisdiction-specific tax advice.Transaction amount (USD)

Illustrative tax rate

15%

Tax exclusiveTax inclusive

Net amount $1,000.00

Tax amount $150.00

Gross transaction amount

### $1,150.00

Net

Tax

The demonstration illustrates the calculation concept. Production Rust must use exact arithmetic and legally applicable rounding rather than JavaScript floating-point arithmetic.

### PART XVI — MONETARY PRECISION

### 25\. Exact taxation arithmetic

```text
src/precision/
├── mod.rs
├── monetary_binding.rs
├── rate_precision.rs
├── quantity_precision.rs
├── intermediate_precision.rs
├── rounding_policy.rs
├── line_rounding.rs
├── invoice_rounding.rs
├── period_rounding.rs
├── statutory_rounding.rs
├── residual_allocation.rs
└── precision_validation.rs
```

| Information      | Required representation                   |
| ---------------- | ----------------------------------------- |
| Monetary amounts | vimbai_common::Money                      |
| Tax rates        | Exact decimal or rational rate type       |
| Quantities       | Appropriate exact quantity representation |
| Exchange rates   | Authoritative exact rate representation   |
| Missing values   | Explicit unavailable state                |
| Rounding         | Versioned statutory policy                |

Vimbai's six-decimal monetary wire-boundary policy shall be preserved.

However, a six-decimal wire representation must not be confused with statutory rounding requirements. Different jurisdictions may require rounding per invoice, transaction line, reporting period or whole currency unit.

The existing universal `.round(2)` behaviour must therefore be replaced by explicit rounding policies.

### PART XVII — INDIRECT TAXATION

### 26\. VAT and GST

```text
src/indirect/
├── mod.rs
├── indirect_tax_context.rs
│
├── vat/
│   ├── mod.rs
│   ├── vat_definition.rs
│   ├── taxable_supply.rs
│   ├── output_tax.rs
│   ├── input_tax.rs
│   ├── input_tax_recoverability.rs
│   ├── zero_rated_supply.rs
│   ├── exempt_supply.rs
│   ├── outside_scope_supply.rs
│   ├── reverse_charge.rs
│   ├── partial_exemption.rs
│   ├── mixed_supply.rs
│   ├── deemed_supply.rs
│   ├── bad_debt_relief.rs
│   ├── capital_goods_adjustment.rs
│   ├── import_vat.rs
│   ├── export_vat.rs
│   ├── vat_adjustment.rs
│   └── vat_position.rs
│
├── gst/
│   ├── mod.rs
│   ├── gst_definition.rs
│   ├── supply_classification.rs
│   ├── input_credit.rs
│   ├── destination_tax.rs
│   ├── reverse_charge_binding.rs
│   └── gst_position.rs
│
├── sales_tax/
│   ├── mod.rs
│   ├── sales_tax_definition.rs
│   ├── retail_sale.rs
│   ├── use_tax.rs
│   ├── resale_exemption.rs
│   ├── economic_nexus.rs
│   └── sales_tax_position.rs
│
└── turnover/
    ├── mod.rs
    ├── turnover_tax.rs
    ├── turnover_base.rs
    ├── turnover_threshold.rs
    └── turnover_assessment.rs
```

VAT and GST shall reuse common indirect-tax determination contracts rather than implement separate copies of identical arithmetic.

### PART XVIII — PERSONAL INCOME TAX

### 27\. Individual taxation

```text
src/income/
├── mod.rs
├── income_tax_context.rs
├── income_classification.rs
├── taxable_income.rs
│
├── personal/
│   ├── mod.rs
│   ├── personal_income_tax.rs
│   ├── employment_income.rs
│   ├── self_employment_income.rs
│   ├── rental_income.rs
│   ├── investment_income.rs
│   ├── pension_income.rs
│   ├── foreign_income.rs
│   └── other_income.rs
│
├── deductions/
│   ├── mod.rs
│   ├── personal_allowance.rs
│   ├── allowable_expense.rs
│   ├── pension_deduction.rs
│   ├── dependent_allowance.rs
│   ├── charitable_deduction.rs
│   └── deduction_limitation.rs
│
└── assessment/
    ├── mod.rs
    ├── taxable_income_assessment.rs
    ├── progressive_assessment.rs
    ├── tax_credit_application.rs
    ├── advance_payment_binding.rs
    └── final_income_tax_position.rs
```

A personal Book shall be able to maintain tax information without requiring the user to operate a registered company.

### PART XIX — CORPORATE TAXATION

### 28\. Business income taxation

```text
src/corporate/
├── mod.rs
├── corporate_tax_context.rs
├── corporate_tax_definition.rs
│
├── taxable_profit/
│   ├── mod.rs
│   ├── accounting_profit_binding.rs
│   ├── taxable_profit_bridge.rs
│   ├── allowable_expenses.rs
│   ├── disallowed_expenses.rs
│   ├── exempt_income.rs
│   ├── permanent_differences.rs
│   └── temporary_differences.rs
│
├── allowances/
│   ├── mod.rs
│   ├── capital_allowances.rs
│   ├── investment_allowances.rs
│   ├── research_allowances.rs
│   ├── accelerated_allowances.rs
│   └── balancing_adjustments.rs
│
├── losses/
│   ├── mod.rs
│   ├── tax_loss.rs
│   ├── loss_carryforward.rs
│   ├── loss_carryback.rs
│   ├── loss_expiry.rs
│   ├── loss_utilisation.rs
│   └── loss_restrictions.rs
│
└── assessment/
    ├── mod.rs
    ├── corporate_tax_assessment.rs
    ├── minimum_tax_assessment.rs
    ├── provisional_tax.rs
    ├── instalment_assessment.rs
    └── final_corporate_tax.rs
```

Accounting profit and taxable profit must remain separate concepts.

Taxation shall produce an explainable bridge between them.

### PART XX — EMPLOYMENT TAXATION

### 29\. PAYE and employment-related taxes

```text
src/employment/
├── mod.rs
├── employment_tax_context.rs
├── payroll_fact_binding.rs
│
├── paye/
│   ├── mod.rs
│   ├── paye_definition.rs
│   ├── taxable_remuneration.rs
│   ├── cumulative_assessment.rs
│   ├── noncumulative_assessment.rs
│   ├── bonus_tax.rs
│   ├── benefits_in_kind.rs
│   ├── termination_tax.rs
│   └── paye_determination.rs
│
├── contributions/
│   ├── mod.rs
│   ├── employee_contribution.rs
│   ├── employer_contribution.rs
│   ├── social_security_binding.rs
│   ├── statutory_levy.rs
│   └── contribution_threshold.rs
│
└── reconciliation/
    ├── mod.rs
    ├── employee_tax_record.rs
    ├── employer_tax_obligation.rs
    ├── annual_reconciliation.rs
    └── employment_certificate_binding.rs
```

Payroll remains responsible for gross remuneration, employee records, payroll runs and payslips.

Taxation determines applicable statutory deductions and tax obligations.

### PART XXI — WITHHOLDING TAX

### 30\. Expansion of existing withholding functionality

```text
src/withholding/
├── mod.rs
├── withholding_context.rs
├── withholding_definition.rs
├── withholding_event.rs
├── withholding_record.rs
│
├── classifications/
│   ├── mod.rs
│   ├── dividend_withholding.rs
│   ├── interest_withholding.rs
│   ├── royalty_withholding.rs
│   ├── service_withholding.rs
│   ├── contractor_withholding.rs
│   ├── rental_withholding.rs
│   └── nonresident_withholding.rs
│
├── determination/
│   ├── mod.rs
│   ├── withholding_agent.rs
│   ├── recipient_classification.rs
│   ├── applicable_rate.rs
│   ├── treaty_relief.rs
│   ├── gross_up.rs
│   ├── withholding_exemption.rs
│   └── withholding_calculation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── withholding_confirmation.rs
    ├── withholding_adjustment.rs
    ├── withholding_certificate.rs
    ├── remittance_obligation.rs
    └── withholding_reconciliation.rs
```

The existing ability to accept a caller-stated withholding amount must be separated into verified external evidence, authorised adjustments and calculated statutory amounts.

A caller-supplied number must not silently override an authoritative determination.

### PART XXII — CAPITAL GAINS TAX

### 31\. Asset and investment disposals

```text
src/capital_gains/
├── mod.rs
├── capital_gains_context.rs
├── disposal_event.rs
├── taxable_disposal.rs
│
├── basis/
│   ├── mod.rs
│   ├── acquisition_cost.rs
│   ├── adjusted_tax_basis.rs
│   ├── improvement_cost.rs
│   ├── disposal_cost.rs
│   ├── indexed_basis.rs
│   └── inherited_basis.rs
│
├── determination/
│   ├── mod.rs
│   ├── disposal_proceeds.rs
│   ├── deemed_disposal.rs
│   ├── capital_gain.rs
│   ├── capital_loss.rs
│   ├── holding_period.rs
│   └── capital_gains_assessment.rs
│
└── relief/
    ├── mod.rs
    ├── primary_residence_relief.rs
    ├── rollover_relief.rs
    ├── replacement_asset_relief.rs
    ├── restructuring_relief.rs
    └── capital_loss_utilisation.rs
```

Assets and Investment own the underlying asset records and disposal facts.

Taxation owns the statutory tax basis and tax consequences.

### PART XXIII — CUSTOMS AND EXCISE

### 32\. International trade taxation

```text
src/customs/
├── mod.rs
├── customs_context.rs
├── customs_authority_binding.rs
│
├── classification/
│   ├── mod.rs
│   ├── tariff_classification.rs
│   ├── harmonised_system_binding.rs
│   ├── country_of_origin.rs
│   └── preferential_origin.rs
│
├── valuation/
│   ├── mod.rs
│   ├── transaction_value.rs
│   ├── customs_value.rs
│   ├── valuation_adjustment.rs
│   └── valuation_evidence.rs
│
└── duties/
    ├── mod.rs
    ├── import_duty.rs
    ├── export_duty.rs
    ├── preferential_duty.rs
    ├── anti_dumping_duty.rs
    ├── safeguard_duty.rs
    └── duty_assessment.rs

src/excise/
├── mod.rs
├── excise_definition.rs
├── excisable_product.rs
├── excise_quantity.rs
├── specific_excise.rs
├── ad_valorem_excise.rs
├── excise_suspension.rs
├── excise_relief.rs
└── excise_assessment.rs
```

Inventory and logistics systems remain responsible for goods, quantities, shipment records and physical movements.

### PART XXIV — PROPERTY AND WEALTH TAXATION

### 33\. Ownership-related taxes

```text
src/property/
├── mod.rs
├── property_tax_context.rs
├── property_reference.rs
├── assessed_value_binding.rs
├── land_tax.rs
├── building_tax.rs
├── municipal_property_tax.rs
├── property_transfer_tax.rs
├── property_exemption.rs
└── property_tax_assessment.rs

src/wealth/
├── mod.rs
├── wealth_tax_context.rs
├── taxable_wealth.rs
├── asset_inclusion.rs
├── liability_deduction.rs
├── wealth_threshold.rs
├── wealth_exemption.rs
└── wealth_tax_assessment.rs
```

Taxation must consume authoritative valuation evidence rather than independently establish asset market values.

### PART XXV — ESTATE, INHERITANCE AND GIFT TAXATION

### 34\. Intergenerational transfers

```text
src/estate/
├── mod.rs
├── estate_tax_context.rs
├── estate_reference.rs
├── estate_tax_base.rs
├── estate_deduction.rs
├── estate_exemption.rs
├── inheritance_tax.rs
├── beneficiary_tax_position.rs
└── estate_tax_assessment.rs

src/gifts/
├── mod.rs
├── gift_tax_context.rs
├── gift_event.rs
├── gift_valuation_binding.rs
├── gift_exemption.rs
├── cumulative_gifts.rs
├── lifetime_allowance.rs
└── gift_tax_assessment.rs
```

Trust, succession, ownership and estate administration remain outside Taxation.

### PART XXVI — TRANSACTION AND SPECIAL TAXES

### 35\. Extensible special taxation

```text
src/transaction_taxes/
├── mod.rs
├── financial_transaction_tax.rs
├── money_transfer_tax.rs
├── securities_transaction_tax.rs
├── stamp_duty.rs
├── insurance_premium_tax.rs
├── digital_services_tax.rs
├── tourism_levy.rs
└── transaction_tax_assessment.rs

src/environmental/
├── mod.rs
├── environmental_tax_context.rs
├── carbon_tax.rs
├── emissions_tax.rs
├── fuel_levy.rs
├── energy_tax.rs
├── waste_tax.rs
├── resource_extraction_tax.rs
└── environmental_tax_assessment.rs

src/sectoral/
├── mod.rs
├── mining_royalty.rs
├── petroleum_tax.rs
├── telecommunications_levy.rs
├── banking_levy.rs
├── agricultural_tax.rs
├── sectoral_definition.rs
└── sectoral_assessment.rs
```

These shall be reusable statutory rule profiles where possible, not independent tax engines.

### PART XXVII — INTERNATIONAL TAXATION

### 36\. Cross-border taxation

```text
src/international/
├── mod.rs
├── international_tax_context.rs
│
├── nexus/
│   ├── mod.rs
│   ├── permanent_establishment.rs
│   ├── fixed_establishment.rs
│   ├── economic_presence.rs
│   ├── source_income.rs
│   └── cross_border_activity.rs
│
├── double_taxation/
│   ├── mod.rs
│   ├── double_taxation_context.rs
│   ├── foreign_tax_credit.rs
│   ├── exemption_method.rs
│   ├── credit_limitation.rs
│   ├── tax_sparing_binding.rs
│   └── double_tax_relief.rs
│
├── controlled_entities/
│   ├── mod.rs
│   ├── controlled_foreign_company.rs
│   ├── ownership_binding.rs
│   ├── attributable_income.rs
│   ├── substance_requirement.rs
│   └── controlled_entity_assessment.rs
│
└── minimum_tax/
    ├── mod.rs
    ├── global_minimum_tax_context.rs
    ├── constituent_entity_binding.rs
    ├── covered_tax_binding.rs
    ├── effective_tax_rate_binding.rs
    ├── top_up_tax.rs
    ├── safe_harbour.rs
    └── minimum_tax_assessment.rs
```

International tax rules must be effective-dated and jurisdiction-specific.

Global minimum tax rules must not be assumed to apply to every organisation.

### PART XXVIII — TAX TREATIES

### 37\. Treaty registry and application

```text
src/treaties/
├── mod.rs
├── treaty_registry.rs
├── treaty_definition.rs
├── treaty_reference.rs
├── treaty_version.rs
│
├── applicability/
│   ├── mod.rs
│   ├── treaty_residence.rs
│   ├── covered_person.rs
│   ├── covered_tax.rs
│   ├── beneficial_ownership_binding.rs
│   ├── limitation_of_benefits.rs
│   └── principal_purpose_test.rs
│
├── provisions/
│   ├── mod.rs
│   ├── business_profit.rs
│   ├── dividend_provision.rs
│   ├── interest_provision.rs
│   ├── royalty_provision.rs
│   ├── employment_provision.rs
│   ├── capital_gains_provision.rs
│   └── permanent_establishment_provision.rs
│
└── relief/
    ├── mod.rs
    ├── treaty_rate_resolution.rs
    ├── treaty_exemption.rs
    ├── relief_at_source.rs
    ├── treaty_refund.rs
    └── treaty_application_evidence.rs
```

Treaty benefits must not be granted merely because two jurisdictions have a treaty.

Eligibility and documentary requirements must also be satisfied.

### PART XXIX — TRANSFER PRICING

### 38\. Related-party tax determination

```text
src/transfer_pricing/
├── mod.rs
├── transfer_pricing_context.rs
├── related_party_binding.rs
├── controlled_transaction.rs
│
├── methods/
│   ├── mod.rs
│   ├── comparable_price_binding.rs
│   ├── resale_price_binding.rs
│   ├── cost_plus_binding.rs
│   ├── net_margin_binding.rs
│   └── profit_split_binding.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── arm_length_adjustment.rs
│   ├── corresponding_adjustment.rs
│   ├── compensating_adjustment.rs
│   └── adjustment_evidence.rs
│
└── documentation/
    ├── mod.rs
    ├── master_file_binding.rs
    ├── local_file_binding.rs
    ├── country_by_country_binding.rs
    ├── comparability_evidence.rs
    └── documentation_requirements.rs
```

Transfer-pricing calculations and valuation models should consume authoritative mathematical and analytical services.

Taxation determines their statutory applicability.

### PART XXX — TAX GROUPS

### 39\. Group taxation

```text
src/groups/
├── mod.rs
├── tax_group.rs
├── tax_group_registry.rs
├── group_membership_binding.rs
├── group_eligibility.rs
├── group_registration.rs
├── group_tax_assessment.rs
├── group_loss_relief.rs
├── group_vat_binding.rs
├── intercompany_tax_adjustment.rs
├── joint_liability.rs
├── group_entry.rs
├── group_exit.rs
└── group_reconciliation.rs
```

A financial reporting group and a statutory tax group may have different membership.

Taxation must not assume that accounting consolidation automatically establishes tax grouping.

### PART XXXI — EXEMPTIONS AND RELIEFS

### 40\. Statutory tax relief

```text
src/reliefs/
├── mod.rs
├── relief_registry.rs
├── relief_definition.rs
├── relief_eligibility.rs
├── relief_evidence.rs
│
├── exemptions/
│   ├── mod.rs
│   ├── taxpayer_exemption.rs
│   ├── transaction_exemption.rs
│   ├── product_exemption.rs
│   ├── sector_exemption.rs
│   └── institutional_exemption.rs
│
├── incentives/
│   ├── mod.rs
│   ├── tax_holiday.rs
│   ├── preferential_rate.rs
│   ├── investment_incentive.rs
│   ├── special_economic_zone_relief.rs
│   └── employment_incentive.rs
│
└── lifecycle/
    ├── mod.rs
    ├── relief_application.rs
    ├── relief_approval.rs
    ├── relief_utilisation.rs
    ├── relief_expiry.rs
    ├── relief_revocation.rs
    └── relief_clawback.rs
```

Taxation shall prevent the same relief from being applied more than once where legislation prohibits duplicate utilisation.

### PART XXXII — TAX CREDITS

### 41\. Credit entitlement and utilisation

```text
src/credits/
├── mod.rs
├── tax_credit.rs
├── credit_registry.rs
├── credit_entitlement.rs
├── credit_balance_binding.rs
├── refundable_credit.rs
├── nonrefundable_credit.rs
├── foreign_tax_credit.rs
├── input_tax_credit.rs
├── withholding_credit.rs
├── credit_allocation.rs
├── credit_carryforward.rs
├── credit_expiry.rs
├── credit_transfer.rs
├── credit_utilisation.rs
└── credit_reconciliation.rs
```

Tax credit entitlement is a statutory domain fact.

Any corresponding financial asset or liability must be recognised through Accounting and Ledger Core.

### PART XXXIII — TAX ACCOUNTING

### 42\. Expansion of `accounting.rs`

```text
src/accounting/
├── mod.rs
├── tax_accounting_context.rs
├── tax_accounting_requirements.rs
│
├── current/
│   ├── mod.rs
│   ├── current_tax_measurement.rs
│   ├── current_tax_expense_requirement.rs
│   ├── current_tax_asset_requirement.rs
│   ├── current_tax_liability_requirement.rs
│   └── current_tax_reconciliation.rs
│
├── recognition/
│   ├── mod.rs
│   ├── taxable_event_binding.rs
│   ├── recognition_requirement.rs
│   ├── recoverability_requirement.rs
│   ├── tax_expense_classification.rs
│   └── accounting_treatment_binding.rs
│
├── posting/
│   ├── mod.rs
│   ├── tax_posting_intent.rs
│   ├── account_purpose_binding.rs
│   ├── accounting_command_binding.rs
│   ├── ledger_commit_receipt.rs
│   ├── posting_reconciliation.rs
│   └── uncertain_posting.rs
│
└── disclosures/
    ├── mod.rs
    ├── tax_expense_facts.rs
    ├── effective_tax_rate_binding.rs
    ├── tax_reconciliation_facts.rs
    └── disclosure_requirement_binding.rs
```

Taxation shall not independently construct and commit arbitrary financial journals.

It shall provide typed tax determinations and accounting requirements to the authorised accounting workflow.

### PART XXXIV — DEFERRED TAX

### 43\. Deferred tax measurement

```text
src/deferred/
├── mod.rs
├── deferred_tax_context.rs
├── deferred_tax_position.rs
│
├── differences/
│   ├── mod.rs
│   ├── carrying_amount_binding.rs
│   ├── tax_base.rs
│   ├── temporary_difference.rs
│   ├── taxable_difference.rs
│   ├── deductible_difference.rs
│   └── permanent_difference.rs
│
├── measurement/
│   ├── mod.rs
│   ├── applicable_future_rate.rs
│   ├── deferred_tax_asset.rs
│   ├── deferred_tax_liability.rs
│   ├── recoverability_assessment.rs
│   ├── recognition_exception.rs
│   ├── loss_carryforward_binding.rs
│   └── measurement_revision.rs
│
└── reconciliation/
    ├── mod.rs
    ├── opening_position.rs
    ├── movement_schedule.rs
    ├── reversal_schedule.rs
    ├── rate_change_effect.rs
    ├── accounting_recognition_binding.rs
    └── deferred_tax_disclosure_facts.rs
```

The Taxation crate shall own statutory tax bases and applicable tax-rate evidence.

Accounting shall retain authority over financial recognition under applicable accounting standards, including IAS 12 where applicable.

### PART XXXV — TAX ASSESSMENTS

### 44\. Assessment lifecycle

```text
src/assessments/
├── mod.rs
├── assessment.rs
├── assessment_registry.rs
├── assessment_identity.rs
├── assessment_version.rs
│
├── types/
│   ├── mod.rs
│   ├── self_assessment.rs
│   ├── provisional_assessment.rs
│   ├── authority_assessment.rs
│   ├── estimated_assessment.rs
│   ├── additional_assessment.rs
│   └── amended_assessment.rs
│
└── lifecycle/
    ├── mod.rs
    ├── assessment_creation.rs
    ├── assessment_review.rs
    ├── assessment_confirmation.rs
    ├── assessment_revision.rs
    ├── assessment_dispute.rs
    ├── assessment_supersession.rs
    └── assessment_history.rs
```

A self-assessment, accounting estimate and tax authority assessment must remain distinguishable.

### PART XXXVI — TAX OBLIGATIONS

### 45\. Statutory obligation management

```text
src/obligations/
├── mod.rs
├── obligation.rs
├── obligation_registry.rs
├── obligation_identity.rs
├── obligation_requirement.rs
│
├── types/
│   ├── mod.rs
│   ├── registration_obligation.rs
│   ├── filing_obligation.rs
│   ├── payment_obligation.rs
│   ├── withholding_obligation.rs
│   ├── disclosure_obligation.rs
│   └── recordkeeping_obligation.rs
│
├── deadlines/
│   ├── mod.rs
│   ├── statutory_deadline.rs
│   ├── deadline_calculation.rs
│   ├── holiday_calendar_binding.rs
│   ├── deadline_extension.rs
│   └── deadline_revision.rs
│
└── lifecycle/
    ├── mod.rs
    ├── obligation_creation.rs
    ├── obligation_confirmation.rs
    ├── obligation_fulfilment.rs
    ├── partial_fulfilment.rs
    ├── overdue_obligation.rs
    ├── obligation_waiver.rs
    └── obligation_history.rs
```

Filing and payment obligations shall be independently tracked.

Filing a return does not establish that the tax has been paid.

### PART XXXVII — TAX RETURNS

### 46\. Return preparation and lifecycle

```text
src/returns/
├── mod.rs
├── return_definition.rs
├── return_registry.rs
├── return_identity.rs
├── return_version.rs
│
├── preparation/
│   ├── mod.rs
│   ├── return_request.rs
│   ├── return_period.rs
│   ├── taxpayer_scope.rs
│   ├── source_snapshot_binding.rs
│   ├── return_field_mapping.rs
│   ├── return_calculation.rs
│   ├── supporting_schedule.rs
│   └── return_completeness.rs
│
├── validation/
│   ├── mod.rs
│   ├── statutory_validation.rs
│   ├── arithmetic_validation_binding.rs
│   ├── ledger_reconciliation_binding.rs
│   ├── required_evidence.rs
│   └── validation_receipt.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── draft.rs
│   ├── prepared.rs
│   ├── reviewed.rs
│   ├── approved.rs
│   ├── submitted.rs
│   ├── accepted.rs
│   ├── rejected.rs
│   ├── amended.rs
│   └── superseded.rs
│
└── corrections/
    ├── mod.rs
    ├── amended_return.rs
    ├── supplementary_return.rs
    ├── voluntary_disclosure.rs
    ├── correction_reason.rs
    └── correction_history.rs
```

### 47\. Return state model

Draft

Initial return preparation

Validated

Required facts and reconciliations checked

Approved

Authorised taxpayer or representative approval

Submitted

Submission transport evidence exists

Accepted

Applicable authority acknowledgement obtained

RejectedCorrection required

UncertainOutcome reconciliation required

Payment status shall be maintained separately from this return lifecycle.

### PART XXXVIII — TAX FILING

### 48\. Tax authority submission

```text
src/filing/
├── mod.rs
├── filing_context.rs
├── filing_request.rs
├── filing_identity.rs
├── filing_authority.rs
│
├── channels/
│   ├── mod.rs
│   ├── electronic_filing_binding.rs
│   ├── manual_filing_evidence.rs
│   ├── bulk_filing_binding.rs
│   ├── authorised_agent_binding.rs
│   └── submission_adapter_binding.rs
│
├── submission/
│   ├── mod.rs
│   ├── filing_package.rs
│   ├── filing_authorisation.rs
│   ├── submission_receipt.rs
│   ├── authority_acknowledgement.rs
│   ├── authority_rejection.rs
│   └── uncertain_submission.rs
│
└── history/
    ├── mod.rs
    ├── filing_history.rs
    ├── filing_revision.rs
    ├── filing_reconciliation.rs
    └── filing_evidence.rs
```

Actual authority integrations shall depend on supported interfaces, jurisdiction requirements and taxpayer authorisation.

Taxation must also support manually filed returns with appropriately classified evidence.

### PART XXXIX — TAX SETTLEMENT

### 49\. Payment and settlement integration

```text
src/settlement/
├── mod.rs
├── settlement_context.rs
├── settlement_request.rs
├── settlement_reference.rs
├── payment_obligation_binding.rs
├── payment_evidence_binding.rs
├── ledger_payment_binding.rs
├── authority_receipt_binding.rs
├── partial_payment.rs
├── instalment_payment.rs
├── overpayment.rs
├── underpayment.rs
├── payment_allocation.rs
├── settlement_reversal.rs
├── uncertain_settlement.rs
└── settlement_reconciliation.rs
```

Taxation shall not hold, transmit or independently transfer users' money.

It shall record and reconcile authorised settlement evidence.

The existing `pay_return()` implementation must not simply set a return's status to paid without sufficient evidence.

### PART XL — TAX REFUNDS

### 50\. Refund entitlement and tracking

```text
src/refunds/
├── mod.rs
├── refund_context.rs
├── refund_entitlement.rs
├── refund_assessment.rs
├── refund_request.rs
├── refund_submission.rs
├── refund_approval.rs
├── refund_rejection.rs
├── refund_offset.rs
├── partial_refund.rs
├── refund_receipt_binding.rs
├── refund_interest.rs
└── refund_reconciliation.rs
```

A tax credit, refund entitlement, approved refund and actual received refund are distinct economic states.

### PART XLI — PENALTIES AND INTEREST

### 51\. Statutory additions

```text
src/penalties/
├── mod.rs
├── penalty_definition.rs
├── late_filing_penalty.rs
├── late_payment_penalty.rs
├── underpayment_penalty.rs
├── incorrect_return_penalty.rs
├── penalty_assessment.rs
├── penalty_waiver.rs
├── penalty_reduction.rs
└── penalty_reconciliation.rs

src/interest/
├── mod.rs
├── tax_interest_definition.rs
├── interest_rate_binding.rs
├── interest_period.rs
├── late_payment_interest.rs
├── refund_interest.rs
├── compound_interest_binding.rs
├── interest_assessment.rs
└── interest_reconciliation.rs
```

Penalty amounts, grace periods and interest rates shall come from applicable statutory rules rather than universal constants.

### PART XLII — TAX DISPUTES

### 52\. Objections and appeals

```text
src/disputes/
├── mod.rs
├── tax_dispute.rs
├── dispute_registry.rs
├── disputed_assessment.rs
├── dispute_reason.rs
├── supporting_evidence.rs
│
├── objections/
│   ├── mod.rs
│   ├── objection_request.rs
│   ├── objection_deadline.rs
│   ├── objection_submission.rs
│   └── objection_decision.rs
│
├── appeals/
│   ├── mod.rs
│   ├── appeal_request.rs
│   ├── appeal_authority.rs
│   ├── appeal_submission.rs
│   └── appeal_decision.rs
│
└── resolution/
    ├── mod.rs
    ├── disputed_liability.rs
    ├── payment_suspension_binding.rs
    ├── settlement_agreement.rs
    ├── assessment_revision.rs
    └── dispute_history.rs
```

Disputing an assessment must not automatically remove an existing financial liability or statutory payment obligation.

### PART XLIII — TAX COMPLIANCE

### 53\. Expansion of `compliance.rs`

```text
src/compliance/
├── mod.rs
├── tax_compliance_context.rs
├── compliance_requirement.rs
├── compliance_assessment.rs
│
├── monitoring/
│   ├── mod.rs
│   ├── registration_monitoring.rs
│   ├── filing_monitoring.rs
│   ├── payment_monitoring.rs
│   ├── recordkeeping_monitoring.rs
│   └── disclosure_monitoring.rs
│
├── status/
│   ├── mod.rs
│   ├── compliant.rs
│   ├── noncompliant.rs
│   ├── pending.rs
│   ├── overdue.rs
│   ├── indeterminate.rs
│   └── not_applicable.rs
│
└── integration/
    ├── mod.rs
    ├── enterprise_compliance_binding.rs
    ├── regulatory_requirement_binding.rs
    ├── risk_assessment_binding.rs
    ├── remediation_binding.rs
    └── compliance_evidence.rs
```

Taxation owns tax-specific compliance facts.

The general Compliance crate consumes those facts alongside other regulatory obligations.

An empty tax obligation register must not automatically produce a perfect compliance score.

### PART XLIV — TAX PLANNING

### 54\. Expansion of `planning.rs`

```text
src/planning/
├── mod.rs
├── planning_context.rs
├── tax_plan.rs
├── tax_strategy.rs
├── planning_assumption.rs
│
├── scenarios/
│   ├── mod.rs
│   ├── baseline_scenario.rs
│   ├── alternative_scenario.rs
│   ├── investment_scenario.rs
│   ├── financing_scenario.rs
│   ├── restructuring_scenario.rs
│   └── cross_border_scenario.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── projected_tax.rs
│   ├── estimated_savings.rs
│   ├── implementation_cost.rs
│   ├── net_benefit_binding.rs
│   ├── return_on_investment_binding.rs
│   ├── strategy_interaction.rs
│   ├── uncertainty_assessment.rs
│   └── sensitivity_binding.rs
│
├── legality/
│   ├── mod.rs
│   ├── statutory_eligibility.rs
│   ├── economic_substance.rs
│   ├── anti_avoidance_binding.rs
│   ├── disclosure_requirement.rs
│   ├── professional_review_binding.rs
│   └── legal_uncertainty.rs
│
└── lifecycle/
    ├── mod.rs
    ├── plan_creation.rs
    ├── plan_evaluation.rs
    ├── plan_revision.rs
    ├── plan_approval.rs
    ├── implementation_monitoring.rs
    └── realised_benefit_binding.rs
```

Tax planning shall support lawful optimisation, not concealment, fabricated expenses, false declarations or tax evasion.

Hypothetical scenarios must not modify actual tax obligations or committed ledger balances.

### 55\. Illustrative tax planning comparison

Hypothetical business scenario · USD

Baseline tax

### $50,000

Projected tax

### $38,000

Estimated tax savings $12,000

Implementation costs $3,000

Estimated net benefit $9,000

Actual eligibility, strategy interactions, legal requirements and uncertainty must be evaluated before implementation.

### PART XLV — ANTI-AVOIDANCE

### 56\. Statutory anti-avoidance requirements

```text
src/anti_avoidance/
├── mod.rs
├── anti_avoidance_context.rs
├── general_anti_avoidance_rule.rs
├── specific_anti_avoidance_rule.rs
├── economic_substance.rs
├── artificial_arrangement_signal.rs
├── interest_limitation.rs
├── thin_capitalisation.rs
├── hybrid_mismatch.rs
├── treaty_abuse_binding.rs
├── mandatory_disclosure.rs
├── risk_escalation_binding.rs
└── professional_review_binding.rs
```

Potential anti-avoidance concerns must be represented as evidence-based findings requiring appropriate review, not automatic accusations.

### PART XLVI — TAX DOCUMENTS AND CERTIFICATES

### 57\. Statutory document requirements

```text
src/documents/
├── mod.rs
├── tax_document_definition.rs
├── tax_document_reference.rs
├── required_document.rs
│
├── invoices/
│   ├── mod.rs
│   ├── tax_invoice_requirements.rs
│   ├── simplified_invoice_requirements.rs
│   ├── credit_note_requirements.rs
│   ├── debit_note_requirements.rs
│   └── invoice_validation.rs
│
├── certificates/
│   ├── mod.rs
│   ├── tax_registration_certificate.rs
│   ├── tax_clearance_certificate.rs
│   ├── withholding_certificate.rs
│   ├── tax_residence_certificate.rs
│   ├── exemption_certificate.rs
│   └── certificate_verification.rs
│
└── evidence/
    ├── mod.rs
    ├── document_evidence_binding.rs
    ├── document_extraction_binding.rs
    ├── authority_signature_binding.rs
    ├── document_validity.rs
    └── document_retention_binding.rs
```

Taxation defines the statutory information required in tax documents.

Documents owns document generation. Multimodal owns OCR and document extraction.

Taxation must never fabricate a tax clearance certificate or authority-issued document.

### PART XLVII — ELECTRONIC INVOICING AND FISCALISATION

### 58\. Fiscal reporting integration

```text
src/fiscalisation/
├── mod.rs
├── fiscal_context.rs
├── fiscal_requirement.rs
├── fiscal_document_reference.rs
│
├── invoicing/
│   ├── mod.rs
│   ├── electronic_invoice_contract.rs
│   ├── fiscal_invoice_mapping.rs
│   ├── invoice_sequence_requirement.rs
│   ├── invoice_clearance_requirement.rs
│   └── invoice_validation.rs
│
├── authority/
│   ├── mod.rs
│   ├── fiscal_authority_binding.rs
│   ├── fiscal_device_binding.rs
│   ├── submission_binding.rs
│   ├── clearance_receipt.rs
│   └── rejection_receipt.rs
│
└── offline/
    ├── mod.rs
    ├── permitted_offline_issuance.rs
    ├── deferred_submission.rs
    ├── fiscal_sequence_reconciliation.rs
    └── fiscalisation_recovery.rs
```

Offline fiscal invoicing must comply with applicable jurisdiction requirements.

Where prior authority clearance is mandatory, Vimbai must not represent an uncleared invoice as legally cleared.

### PART XLVIII — TAX PERIODS

### 59\. Temporal taxation

```text
src/periods/
├── mod.rs
├── tax_period.rs
├── tax_calendar_binding.rs
├── fiscal_year_binding.rs
├── reporting_period.rs
├── assessment_period.rs
├── filing_period.rs
├── payment_period.rs
├── shortened_period.rs
├── extended_period.rs
├── transitional_period.rs
├── period_alignment.rs
└── period_validation.rs
```

A tax period shall not necessarily equal an accounting period.

Taxation must support different tax periods for different taxes within the same Book.

### PART XLIX — CONTINUOUS TAXATION

### 60\. Real-time tax positions

```text
src/continuous/
├── mod.rs
├── continuous_tax_context.rs
├── tax_position.rs
├── tax_snapshot.rs
├── tax_watermark.rs
│
├── updates/
│   ├── mod.rs
│   ├── committed_transaction_binding.rs
│   ├── taxable_event_update.rs
│   ├── determination_update.rs
│   ├── assessment_update.rs
│   ├── obligation_update.rs
│   └── incremental_reconciliation.rs
│
└── queries/
    ├── mod.rs
    ├── current_tax_position.rs
    ├── historical_tax_position.rs
    ├── as_of_tax_position.rs
    ├── as_known_at_position.rs
    ├── projected_tax_position.rs
    └── freshness_status.rs
```

Users shall be able to observe their available tax position continuously.

### Tax position

Illustrative

Current reporting snapshot · USD

Output tax

### $18,500

Recoverable input tax

### $7,200

Net tax obligation

### $11,300

Confirmed payments

### $4,000

Outstanding tax position

### $7,300

35.4% settled64.6% outstanding

Actual results must be reconciled against authoritative accounting and settlement evidence.

Continuous tax visibility does not eliminate statutory filing periods or authority assessment procedures.

### PART L — TAX RECONCILIATION

### 61\. Financial and statutory reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_plan.rs
├── reconciliation_result.rs
│
├── financial/
│   ├── mod.rs
│   ├── ledger_tax_binding.rs
│   ├── tax_control_account_binding.rs
│   ├── determination_to_posting.rs
│   ├── tax_liability_reconciliation.rs
│   ├── tax_asset_reconciliation.rs
│   └── settlement_reconciliation.rs
│
├── statutory/
│   ├── mod.rs
│   ├── return_to_assessment.rs
│   ├── assessment_to_obligation.rs
│   ├── authority_statement_binding.rs
│   ├── credit_reconciliation.rs
│   └── refund_reconciliation.rs
│
└── exceptions/
    ├── mod.rs
    ├── missing_posting.rs
    ├── duplicate_tax_event.rs
    ├── amount_difference.rs
    ├── classification_difference.rs
    ├── timing_difference.rs
    ├── unresolved_difference.rs
    └── reconciliation_evidence.rs
```

The statutory amount owed may differ from the amount currently recognised in the financial ledger.

Such differences must be explained, not silently overwritten.

### PART LI — TAX REPORTING CONTRACTS

### 62\. Authoritative tax facts

```text
src/views/
├── mod.rs
├── tax_summary.rs
├── tax_position_view.rs
├── tax_transaction_view.rs
├── tax_liability_schedule.rs
├── tax_credit_schedule.rs
├── tax_loss_schedule.rs
├── withholding_schedule.rs
├── deferred_tax_schedule.rs
├── jurisdiction_summary.rs
├── compliance_summary.rs
├── tax_deadline_view.rs
├── effective_tax_rate_binding.rs
└── reporting_provider.rs
```

These modules expose authoritative tax-specific facts and schedules.

The Reporting crate shall compose dashboards, financial reports, PDF outputs, comparative reports and distribution workflows.

### PART LII — MULTI-CURRENCY TAXATION

### 63\. Currency-specific tax requirements

```text
src/currency/
├── mod.rs
├── tax_currency_context.rs
├── transaction_currency_binding.rs
├── statutory_currency_binding.rs
├── functional_currency_binding.rs
├── authority_exchange_rate_binding.rs
├── tax_point_exchange_rate.rs
├── customs_exchange_rate.rs
├── conversion_result_binding.rs
├── foreign_tax_conversion.rs
├── currency_rounding_policy.rs
└── currency_reconciliation.rs
```

A jurisdiction may require tax measurement using a different exchange rate or currency from the accounting transaction.

Taxation shall preserve both representations and their provenance.

### PART LIII — ADJUSTMENTS AND REVERSALS

### 64\. Historical corrections

```text
src/adjustments/
├── mod.rs
├── tax_adjustment.rs
├── adjustment_identity.rs
├── adjustment_reason.rs
├── adjustment_authority.rs
├── credit_note_adjustment.rs
├── debit_note_adjustment.rs
├── classification_correction.rs
├── rate_correction.rs
├── period_correction.rs
├── relief_correction.rs
├── assessment_adjustment.rs
└── adjustment_evidence.rs

src/reversals/
├── mod.rs
├── tax_reversal_request.rs
├── original_determination_reference.rs
├── original_rule_version.rs
├── reversal_determination.rs
├── partial_reversal.rs
├── ledger_reversal_binding.rs
├── reversal_reconciliation.rs
└── reversal_receipt.rs
```

Taxation must not delete original determinations or recompute historical reversals using unrelated current rates.

Ledger Core remains responsible for financial reversal integrity.

### PART LIV — TAX AUTHORITIES

### 65\. Authority integration

```text
src/authorities/
├── mod.rs
├── authority_registry.rs
├── authority_reference.rs
├── authority_jurisdiction.rs
├── authority_capabilities.rs
├── authority_trust_binding.rs
│
├── interfaces/
│   ├── mod.rs
│   ├── registration_interface.rs
│   ├── return_submission_interface.rs
│   ├── assessment_interface.rs
│   ├── statement_interface.rs
│   ├── certificate_interface.rs
│   └── fiscalisation_interface.rs
│
└── verification/
    ├── mod.rs
    ├── authority_identity_binding.rs
    ├── authority_response_validation.rs
    ├── acknowledgement_verification.rs
    ├── authority_status.rs
    └── authority_evidence.rs
```

Actual network communication, credentials and protocol implementation belong to authorised adapters and security infrastructure.

### PART LV — TAX RULE PACKAGES

### 66\. Jurisdiction-independent extensibility

```text
src/packages/
├── mod.rs
├── tax_package.rs
├── package_manifest.rs
├── package_version.rs
├── package_dependency.rs
│
├── validation/
│   ├── mod.rs
│   ├── schema_validation.rs
│   ├── legislative_source_validation.rs
│   ├── signature_binding.rs
│   ├── dependency_validation.rs
│   ├── conflict_validation.rs
│   └── package_test_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── package_import.rs
    ├── package_review.rs
    ├── package_activation.rs
    ├── package_upgrade.rs
    ├── package_rollback.rs
    └── package_history.rs
```

### 67\. Illustrative jurisdiction package structure

```text
taxation/jurisdictions/
├── package.schema.json
│
├── ZW/
│   ├── manifest.json
│   ├── legislation/
│   ├── definitions/
│   ├── rates/
│   ├── thresholds/
│   ├── exemptions/
│   ├── calendars/
│   ├── obligations/
│   ├── forms/
│   ├── treaties/
│   └── verification/
│
├── ZA/
├── BW/
├── KE/
├── NG/
├── GB/
├── US/
├── IN/
└── custom/
```

These are proposed package locations, not existing verified jurisdiction implementations.

Vimbai should eventually support all applicable jurisdictions through validated packages.

A jurisdiction package may be independently updated without replacing the entire application.

### PART LVI — TAX SECURITY

### 68\. Zero-trust integration

```text
src/security/
├── mod.rs
├── authenticated_actor_binding.rs
├── taxpayer_scope_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── tax_record_access_binding.rs
├── rate_configuration_authority.rs
├── legislation_activation_authority.rs
├── assessment_approval_binding.rs
├── adjustment_authorisation.rs
├── return_approval_binding.rs
├── filing_authorisation.rs
├── settlement_authorisation.rs
├── segregation_of_duties.rs
├── sensitive_data_binding.rs
├── export_authorisation.rs
└── security_evidence.rs
```

Taxation shall consume authoritative Security and Access Control decisions.

It shall not implement its own RBAC, ABAC, authentication or zero-trust policy engine.

### PART LVII — TAX PRIVACY

### 69\. Confidential taxpayer information

```text
src/privacy/
├── mod.rs
├── taxpayer_data_classification.rs
├── sensitive_identifier_binding.rs
├── processing_purpose.rs
├── disclosure_scope.rs
├── disclosure_policy_binding.rs
├── authorised_tax_agent.rs
├── data_minimisation.rs
├── redaction_binding.rs
├── cross_border_disclosure.rs
├── retention_policy_binding.rs
├── legal_hold_binding.rs
└── privacy_evidence.rs
```

Tax records must remain protected even when reporting, exporting, synchronising or submitting information to external authorities.

### PART LVIII — OFFLINE-FIRST TAXATION

### 70\. Local taxation capabilities

```text
src/offline/
├── mod.rs
├── offline_tax_context.rs
├── local_tax_package.rs
├── local_rate_resolution.rs
├── local_tax_determination.rs
├── local_tax_assessment.rs
├── local_tax_position.rs
├── local_return_preparation.rs
├── cached_authority_evidence.rs
├── legislation_freshness.rs
├── provisional_determination.rs
├── deferred_submission.rs
├── synchronisation_binding.rs
└── offline_reconciliation.rs
```

| Operation                                  | Offline capability                |
| ------------------------------------------ | --------------------------------- |
| Determine tax using validated local rules  | Supported                         |
| Preview tax on a transaction               | Supported                         |
| Maintain local tax obligations             | Supported                         |
| View local tax positions                   | Supported                         |
| Prepare returns                            | Supported                         |
| Calculate withholding                      | Supported                         |
| Evaluate tax planning scenarios            | Supported                         |
| Verify newly issued authority certificates | Depends on available evidence     |
| Submit electronic returns                  | Deferred without connectivity     |
| Obtain external authority acknowledgement  | Requires applicable communication |
| Retrieve new legislation                   | Requires a trusted update source  |

Vimbai must not require a permanent internet connection for ordinary tax determination.

However, expired, incomplete or potentially outdated legislation must be clearly identified.

### PART LIX — DISTRIBUTED AND FEDERATED TAXATION

### 71\. Multi-organisation taxation

```text
src/distributed/
├── mod.rs
├── distributed_tax_context.rs
├── tax_authority_scope.rs
├── taxpayer_partition.rs
├── jurisdiction_partition.rs
│
├── determination/
│   ├── mod.rs
│   ├── partition_determination.rs
│   ├── distributed_rule_version.rs
│   ├── determination_consistency.rs
│   └── conflicting_determination.rs
│
├── aggregation/
│   ├── mod.rs
│   ├── federated_tax_position.rs
│   ├── group_assessment_binding.rs
│   ├── duplicate_population_guard.rs
│   ├── distributed_completeness.rs
│   └── partition_reconciliation.rs
│
└── sovereignty/
    ├── mod.rs
    ├── local_tax_authority.rs
    ├── data_residency_binding.rs
    ├── cross_border_tax_evidence.rs
    ├── federated_disclosure.rs
    └── sovereign_verification.rs
```

An organisation must be able to operate its own tax infrastructure without surrendering control of all its financial records to a central Vimbai server.

### PART LX — CONCURRENCY AND IDEMPOTENCY

### 72\. Tax operation integrity

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── determination_guard.rs
├── taxable_event_guard.rs
├── rate_revision_guard.rs
├── legislation_activation_guard.rs
├── assessment_revision_guard.rs
├── credit_utilisation_guard.rs
├── loss_utilisation_guard.rs
├── return_revision_guard.rs
├── filing_identity_guard.rs
├── settlement_identity_guard.rs
├── adjustment_identity_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

| Concurrent operation                 | Required guarantee                             |
| ------------------------------------ | ---------------------------------------------- |
| Same transaction calculated twice    | No duplicate authoritative tax event           |
| Same tax credit claimed concurrently | No prohibited double utilisation               |
| Same tax loss applied concurrently   | No prohibited double utilisation               |
| Same return submitted twice          | Idempotent or explicitly reconciled submission |
| Same payment evidence imported twice | No duplicate settlement allocation             |
| Rate changed during calculation      | Pinned rule version                            |
| Assessment amended concurrently      | Explicit version conflict                      |
| Offline devices disagree             | Authoritative reconciliation                   |

Taxation must not independently implement database locking or distributed consensus.

### PART LXI — RESILIENCE AND RECOVERY

### 73\. Failure handling

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_determination.rs
├── interrupted_batch.rs
├── interrupted_assessment.rs
├── interrupted_return_preparation.rs
├── interrupted_filing.rs
├── uncertain_authority_response.rs
├── uncertain_settlement.rs
├── interrupted_credit_utilisation.rs
├── interrupted_legislation_update.rs
├── tax_projection_rebuild.rs
├── recovery_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

| Failure                         | Required behaviour                                    |
| ------------------------------- | ----------------------------------------------------- |
| Power failure                   | Recover durable tax operations                        |
| Unknown tax rate                | Indeterminate determination                           |
| Invalid stored amount           | Explicit data-integrity failure                       |
| Missing legislation             | No invented statutory rate                            |
| Authority unavailable           | Pending or uncertain submission                       |
| Database failure                | No false success                                      |
| Ledger commit failure           | No false committed tax position                       |
| Duplicate operation             | Idempotent handling                                   |
| Network partition               | Local operation within valid authority                |
| Organisation failure            | Isolate affected organisation                         |
| Incompatible legislation update | Preserve last valid package with freshness disclosure |

### PART LXII — SCALABILITY

### 74\. Resource-adaptive tax workloads

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── transaction_tax_workload.rs
├── batch_tax_workload.rs
├── payroll_tax_workload.rs
├── assessment_workload.rs
├── return_preparation_workload.rs
├── reconciliation_workload.rs
├── legislation_update_workload.rs
├── tax_planning_workload.rs
├── streaming_contract.rs
├── partitioning_contract.rs
├── cancellation_contract.rs
├── checkpoint_binding.rs
└── resource_requirements.rs
```

Personal offline Book

Local tax calculations with limited memory and power

Small business

VAT, sales taxes, income tax and withholding

Enterprise

High-volume transaction taxation and payroll integration

Multinational organisation

Multiple jurisdictions, tax groups and international obligations

Government

Authorised statutory assessment and institutional tax reporting

Global federated infrastructure

Independent taxation environments with controlled evidence exchange

No arbitrary hardcoded population limit shall determine tax correctness.

The existing 2,000-record retrieval restriction must be replaced with complete indexed queries, pagination, streaming and configurable resource budgets.

### PART LXIII — DOMAIN EVENTS

### 75\. Taxation events

```text
src/events/
├── mod.rs
├── taxation_event.rs
├── tax_definition_registered.rs
├── legislation_activated.rs
├── tax_rate_revised.rs
├── taxpayer_registered.rs
├── taxable_event_recorded.rs
├── tax_determined.rs
├── tax_determination_revised.rs
├── assessment_created.rs
├── assessment_amended.rs
├── obligation_created.rs
├── obligation_fulfilled.rs
├── tax_credit_granted.rs
├── tax_credit_utilised.rs
├── tax_return_prepared.rs
├── tax_return_approved.rs
├── tax_return_submitted.rs
├── tax_return_accepted.rs
├── tax_return_rejected.rs
├── settlement_confirmed.rs
├── refund_confirmed.rs
├── tax_dispute_opened.rs
├── tax_dispute_resolved.rs
└── publication_binding.rs
```

Events shall describe actual domain transitions.

A `tax_return_submitted` event must not be emitted merely because a user pressed a filing button.

### PART LXIV — AUDIT AND INDEPENDENT VERIFICATION

### 76\. Tax evidence

```text
src/evidence/
├── mod.rs
├── tax_evidence.rs
├── evidence_reference.rs
├── legislative_evidence.rs
├── rate_evidence.rs
├── taxable_event_evidence.rs
├── calculation_evidence.rs
├── assessment_evidence.rs
├── relief_evidence.rs
├── filing_evidence.rs
├── settlement_evidence.rs
├── adjustment_evidence.rs
├── authority_evidence.rs
└── evidence_manifest.rs

src/verification/
├── mod.rs
├── verification_context.rs
├── rule_version_verification.rs
├── determination_reproduction.rs
├── assessment_reproduction.rs
├── return_reproduction.rs
├── source_fact_verification.rs
├── ledger_reference_verification.rs
├── evidence_integrity_binding.rs
├── authority_receipt_verification.rs
└── verification_receipt.rs
```

Every material tax determination must be reproducible from its original economic facts, applicable legislation, rate version, rounding policy and calculation contract.

Audit owns independent assurance. Security owns cryptographic verification primitives.

### PART LXV — TAX POLICIES

### 77\. Configurable policy framework

```text
src/policies/
├── mod.rs
├── tax_policy.rs
├── policy_registry.rs
├── policy_resolution.rs
├── policy_version.rs
├── policy_effective_date.rs
│
├── determination/
│   ├── mod.rs
│   ├── applicability_policy.rs
│   ├── rounding_policy.rs
│   ├── rate_resolution_policy.rs
│   └── uncertainty_policy.rs
│
├── compliance/
│   ├── mod.rs
│   ├── deadline_policy.rs
│   ├── approval_policy.rs
│   ├── filing_policy.rs
│   └── evidence_policy.rs
│
└── operations/
    ├── mod.rs
    ├── offline_policy.rs
    ├── reconciliation_policy.rs
    ├── recovery_policy.rs
    ├── retention_policy_binding.rs
    └── resource_policy_binding.rs
```

Organisational configuration may impose additional controls but must not silently override mandatory statutory requirements.

### PART LXVI — MACHINE-READABLE CONTRACTS

### 78\. Contract directory

```text
taxation/contracts/
├── tax-definition.schema.json
├── tax-rule.schema.json
├── tax-rate.schema.json
├── rate-schedule.schema.json
├── jurisdiction.schema.json
├── legislation.schema.json
├── treaty.schema.json
├── taxpayer-profile.schema.json
├── tax-registration.schema.json
├── taxable-event.schema.json
├── tax-base.schema.json
├── tax-determination.schema.json
├── tax-assessment.schema.json
├── tax-obligation.schema.json
├── tax-credit.schema.json
├── tax-loss.schema.json
├── tax-relief.schema.json
├── withholding-record.schema.json
├── deferred-tax-position.schema.json
├── tax-return.schema.json
├── filing-request.schema.json
├── filing-receipt.schema.json
├── settlement-reference.schema.json
├── refund-request.schema.json
├── tax-adjustment.schema.json
├── tax-dispute.schema.json
├── tax-plan.schema.json
├── tax-evidence.schema.json
├── tax-package.schema.json
├── taxation-event.schema.json
└── operation-outcome.schema.json
```

Every contract shall specify authority, version, scope, validation, state transitions, provenance, failure semantics and compatibility.

### PART LXVII — BOOK PROFILES

### 79\. Tax capabilities by Book

```text
taxation/profiles/
├── profile.schema.json
├── personal/
│   └── default.json
├── household/
│   └── default.json
├── community/
│   └── default.json
├── sole_trader/
│   └── default.json
├── partnership/
│   └── default.json
├── company/
│   └── default.json
├── cooperative/
│   └── default.json
├── nonprofit/
│   └── default.json
├── trust/
│   └── default.json
├── foundation/
│   └── default.json
├── government/
│   └── default.json
├── international/
│   └── default.json
└── custom/
```

| Book          | Example applicable capabilities                                      |
| ------------- | -------------------------------------------------------------------- |
| Personal      | Income tax, capital gains and personal tax records                   |
| Household     | Applicable household tax information and authorised member records   |
| Community     | Contributions, exemptions and applicable organisational taxes        |
| Sole trader   | Business income tax, VAT and withholding                             |
| Partnership   | Partnership obligations and partner tax allocation                   |
| Company       | Corporate tax, payroll taxes, VAT and deferred tax                   |
| Non-profit    | Exemption eligibility and statutory disclosures                      |
| Trust         | Trust and beneficiary taxation                                       |
| Government    | Public institutional obligations and authorised assessment workflows |
| International | Cross-border taxation and treaty application                         |

Book type alone shall not establish tax liability or exemption.

Adding a Book type must require an appropriate capability profile rather than rewriting Taxation.

Commercial access to advanced features shall be resolved through Monetization, without hardcoded subscription prices.

### PART LXVIII — STANDARDS AND INTEROPERABILITY

### 80\. Applicable frameworks

| Framework                        | Integration                                    |
| -------------------------------- | ---------------------------------------------- |
| IAS 12                           | Current and deferred income tax accounting     |
| IFRIC 23                         | Uncertainty over income tax treatments         |
| IFRS for SMEs Section 29         | Applicable SME income tax accounting           |
| OECD Model Tax Convention        | Treaty-related interpretation where applicable |
| OECD Transfer Pricing Guidelines | Applicable transfer-pricing requirements       |
| OECD BEPS                        | Applicable international taxation measures     |
| OECD GloBE rules                 | Applicable global minimum tax                  |
| WCO Harmonized System            | Customs classification binding                 |
| SAF-T                            | Applicable standard audit file requirements    |
| UBL                              | Structured business document integration       |
| Peppol                           | Applicable electronic invoicing integration    |
| National legislation             | Statutory tax determination                    |
| Regional tax frameworks          | Applicable regional taxation requirements      |

These frameworks require jurisdiction-specific applicability, versioning and legal validation.

Their inclusion in the architecture does not establish legal compliance or certification.

### PART LXIX — LEGACY MIGRATION

### 81\. Existing source migration

| Existing file | Proposed destination                                                                               |
| ------------- | -------------------------------------------------------------------------------------------------- |
| accounting.rs | Accounting integration, registrations, determination, returns, withholding, deferred tax and views |
| compliance.rs | Obligations, deadlines, filing and tax compliance                                                  |
| planning.rs   | Tax planning and scenario evaluation                                                               |
| rates.rs      | Rate registry, rate resolution and canonical determination                                         |
| lib.rs        | Stable exports and compatibility interfaces                                                        |

### 82\. Existing persistent records

| Existing record kind | Proposed authoritative representation          |
| -------------------- | ---------------------------------------------- |
| TAX_RATE             | Versioned tax rate and rule references         |
| TAX_REGISTRATION     | Tax registration lifecycle                     |
| TAX_TRANSACTION      | Tax determination and taxable event references |
| TAX_RETURN           | Versioned tax return                           |
| WITHHOLDING_ENTRY    | Withholding determination and evidence         |
| DEFERRED_TAX         | Deferred tax measurement records               |
| TAX_REPORT           | Tax-specific result snapshots                  |
| TAX_OBLIGATION       | Statutory obligation lifecycle                 |
| TAX_STRATEGY         | Versioned lawful tax planning strategy         |

The existing Accounting and Taxation uses of `TAX_RATE` require particular care because their record shapes and responsibilities differ.

### 83\. Migration directory

```text
src/migration/
├── mod.rs
├── legacy_tax_rate.rs
├── legacy_default_rate.rs
├── legacy_accounting_tax_rule.rs
├── legacy_compound_tax.rs
├── legacy_registration.rs
├── legacy_tax_transaction.rs
├── legacy_tax_return.rs
├── legacy_filed_status.rs
├── legacy_paid_status.rs
├── legacy_withholding.rs
├── legacy_deferred_tax.rs
├── legacy_obligation.rs
├── legacy_strategy.rs
├── legacy_report.rs
├── legacy_rounding.rs
├── legacy_timestamp.rs
├── legacy_currency.rs
├── legacy_adjustment.rs
├── duplicate_rate_resolution.rs
├── historical_determination_preservation.rs
├── ledger_reconciliation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

Historical determinations produced using fallback rates must be preserved as historical evidence, not automatically certified as legally correct.

### 84\. Compatibility directory

```text
src/compatibility/
├── mod.rs
├── legacy_accounting_exports.rs
├── legacy_compliance_exports.rs
├── legacy_planning_exports.rs
├── legacy_rates_exports.rs
├── legacy_commands.rs
├── legacy_responses.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

### 85\. Verified existing public functions

| Existing function     | Proposed destination                       |
| --------------------- | ------------------------------------------ |
| create_rate()         | Rate registration                          |
| list_rates()          | Authorised rate queries                    |
| get_rate()            | Rate lookup                                |
| update_rate()         | Versioned rate revision                    |
| create_registration() | Registration lifecycle                     |
| list_registrations()  | Registration queries                       |
| calculate()           | Canonical determination                    |
| calculate_batch()     | Recoverable batch determination            |
| create_return()       | Return preparation                         |
| list_returns()        | Return queries                             |
| file_return()         | Filing workflow                            |
| pay_return()          | Settlement reconciliation                  |
| record_withholding()  | Withholding determination and evidence     |
| list_withholding()    | Withholding queries                        |
| summary_report()      | Authoritative tax summary facts            |
| vat_by_jurisdiction() | Jurisdiction-specific tax position         |
| create_obligation()   | Obligation registration                    |
| list_obligations()    | Obligation queries                         |
| file_obligation()     | Filing evidence and obligation fulfilment  |
| summary()             | Tax compliance assessment                  |
| create_strategy()     | Tax strategy registry                      |
| list_strategies()     | Tax strategy queries                       |
| plan()                | Lawful scenario evaluation                 |
| default_rate()        | Retire from authoritative production paths |
| applicable()          | Deterministic legal rate resolution        |
| split()               | Canonical inclusive/exclusive calculation  |
| percent_for()         | Validated rate resolution                  |

Additional public functions in the uninspected remainder of `accounting.rs` must be inventoried before the migration contract is frozen.

### PART LXX — TESTING

### 86\. Comprehensive test structure

```text
taxation/tests/
├── conformance/
├── integration/
├── registry/
├── jurisdictions/
├── legislation/
├── rules/
├── rates/
├── taxpayers/
├── registration/
├── taxable_events/
├── bases/
├── determination/
├── precision/
├── indirect/
├── income/
├── corporate/
├── employment/
├── withholding/
├── capital_gains/
├── customs/
├── excise/
├── property/
├── wealth/
├── estate/
├── gifts/
├── transaction_taxes/
├── environmental/
├── sectoral/
├── international/
├── treaties/
├── transfer_pricing/
├── groups/
├── reliefs/
├── credits/
├── accounting/
├── deferred/
├── assessments/
├── obligations/
├── returns/
├── filing/
├── settlement/
├── refunds/
├── penalties/
├── interest/
├── disputes/
├── compliance/
├── planning/
├── anti_avoidance/
├── documents/
├── fiscalisation/
├── periods/
├── continuous/
├── reconciliation/
├── currency/
├── adjustments/
├── reversals/
├── authorities/
├── packages/
├── security/
├── privacy/
├── offline/
├── distributed/
├── concurrency/
├── recovery/
├── property_based/
├── fault_injection/
├── migration/
├── compatibility/
└── scale/
```

### 87\. Benchmarks

```text
taxation/benches/
├── rule_compilation.rs
├── jurisdiction_resolution.rs
├── rate_resolution.rs
├── transaction_determination.rs
├── compound_tax_determination.rs
├── progressive_tax_determination.rs
├── batch_determination.rs
├── payroll_tax_workload.rs
├── tax_position_query.rs
├── incremental_tax_position.rs
├── return_preparation.rs
├── reconciliation.rs
├── concurrent_credit_utilisation.rs
├── distributed_assessment.rs
└── legislation_package_loading.rs
```

### 88\. Mandatory acceptance criteria

| Scenario                        | Required outcome                      |
| ------------------------------- | ------------------------------------- |
| Unknown tax type                | No fabricated default rate            |
| Missing applicable legislation  | Explicit indeterminate outcome        |
| Overlapping incompatible rates  | Conflict detected                     |
| Invalid date                    | Rejected                              |
| Explicit zero tax               | Distinguished from missing tax        |
| Zero-rated supply               | Distinguished from exemption          |
| Compound tax dependency cycle   | Rejected                              |
| Inclusive tax calculation       | Net plus tax equals gross             |
| Progressive tax boundaries      | Exact applicable marginal treatment   |
| Missing currency conversion     | No invalid aggregation                |
| More than 2,000 transactions    | No silent truncation                  |
| Invalid persisted amount        | Explicit integrity failure            |
| Duplicate taxable event         | No duplicate authoritative obligation |
| Duplicate tax credit claim      | Prevented where prohibited            |
| Historical reversal             | Original applicable rule preserved    |
| Backdated legislative amendment | Versioned reassessment                |
| Failed filing transmission      | No false filed status                 |
| Authority rejection             | Explicit rejected status              |
| Payment not confirmed           | No false paid status                  |
| Uncertain external response     | Recoverable uncertain state           |
| Offline determination           | Supported under valid local rules     |
| Expired legislation package     | Explicit freshness restriction        |
| Cross-Book unauthorised access  | Prevented                             |
| Revoked filing permission       | Submission blocked                    |
| Tax planning scenario           | No mutation of actual balances        |
| Ledger failure                  | No false committed tax position       |
| Unsafe Rust                     | Prohibited                            |

### PART LXXI — FUNDAMENTAL GUARANTEES

### 89\. Engineering characteristics

| Guarantee            | Taxation interpretation                                        |
| -------------------- | -------------------------------------------------------------- |
| Atomicity            | Related tax operations remain consistent                       |
| Consistency          | Tax determinations follow applicable rules                     |
| Isolation            | Organisations and concurrent operations remain protected       |
| Durability           | Committed tax records survive failure                          |
| Immutability         | Historical tax determinations remain traceable                 |
| Determinism          | Identical facts and rule versions reproduce equivalent results |
| Idempotency          | Retries do not duplicate tax obligations                       |
| Traceability         | Tax figures link to authoritative evidence                     |
| Recoverability       | Interrupted operations resume or reconcile safely              |
| Legal provenance     | Statutory rules identify their authority                       |
| Explainability       | Every material determination can be explained                  |
| Confidentiality      | Taxpayer information remains protected                         |
| Sovereignty          | Organisations retain control of their tax information          |
| Extensibility        | New taxes and jurisdictions do not require engine rewrites     |
| Temporal correctness | Historical rules remain applicable to historical events        |

### PART LXXII — DOCUMENTATION

### 90\. Documentation directory

```text
taxation/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── tax-determination-model.md
│   ├── jurisdiction-model.md
│   ├── legislation-model.md
│   ├── tax-rule-language.md
│   ├── rate-resolution.md
│   ├── monetary-precision.md
│   ├── tax-accounting-integration.md
│   ├── ledger-reconciliation.md
│   ├── assessment-lifecycle.md
│   ├── obligation-lifecycle.md
│   ├── return-lifecycle.md
│   ├── filing-model.md
│   ├── settlement-model.md
│   ├── tax-planning-model.md
│   ├── offline-taxation.md
│   ├── distributed-taxation.md
│   └── security-model.md
│
├── subsystems/
├── files/
├── contracts/
├── jurisdictions/
├── legislation/
├── treaties/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 91\. Independent per-file design requirements

Every implementation file shall have a corresponding independent design contract containing:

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
TAX_INVARIANTS
FINANCIAL_INVARIANTS
LEGISLATIVE_REQUIREMENTS
TEMPORAL_REQUIREMENTS
MONETARY_PRECISION
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONCURRENCY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

No empty placeholder implementation shall satisfy implementation acceptance.

### PART LXXIII — CONSOLIDATED TARGET STRUCTURE

### 92\. Complete proposed Taxation crate

```text
rust/crates/domains/taxation/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── TAXATION-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── definitions/
├── jurisdictions/
├── legislation/
├── treaties/
├── taxonomies/
├── policies/
├── profiles/
├── forms/
├── locales/
├── fixtures/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── registry/
│   ├── jurisdictions/
│   ├── legislation/
│   ├── rules/
│   ├── rates/
│   ├── taxpayers/
│   ├── registration/
│   ├── events_taxable/
│   ├── bases/
│   ├── determination/
│   ├── precision/
│   ├── indirect/
│   ├── income/
│   ├── corporate/
│   ├── employment/
│   ├── withholding/
│   ├── capital_gains/
│   ├── customs/
│   ├── excise/
│   ├── property/
│   ├── wealth/
│   ├── estate/
│   ├── gifts/
│   ├── transaction_taxes/
│   ├── environmental/
│   ├── sectoral/
│   ├── international/
│   ├── treaties/
│   ├── transfer_pricing/
│   ├── groups/
│   ├── reliefs/
│   ├── credits/
│   ├── accounting/
│   ├── deferred/
│   ├── assessments/
│   ├── obligations/
│   ├── returns/
│   ├── filing/
│   ├── settlement/
│   ├── refunds/
│   ├── penalties/
│   ├── interest/
│   ├── disputes/
│   ├── compliance/
│   ├── planning/
│   ├── anti_avoidance/
│   ├── documents/
│   ├── fiscalisation/
│   ├── periods/
│   ├── continuous/
│   ├── reconciliation/
│   ├── views/
│   ├── currency/
│   ├── adjustments/
│   ├── reversals/
│   ├── authorities/
│   ├── packages/
│   ├── security/
│   ├── privacy/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── workloads/
│   ├── events/
│   ├── evidence/
│   ├── verification/
│   ├── policies/
│   ├── migration/
│   └── compatibility/
│
├── tests/
├── benches/
└── examples/
```

The tax-specific directories describe distinct statutory responsibilities. They must reuse the canonical rule engine, determination engine, obligation lifecycle, assessment model and evidence contracts.

They must not become dozens of independent taxation engines.

### PART LXXIV — IMPLEMENTATION ROADMAP

### 93\. Dependency-first implementation

* Repository reconciliation — Complete inspection of Taxation, Accounting tax modules, consumers, database contracts and repository governance.

* Eliminate tax duplication — Reconcile the two existing `TAX_RATE` representations and tax calculation paths.

* Correct unsafe defaults — Remove invented production rates, missing-to-zero conversions and unsupported filing or payment statuses.

* Foundation — Establish canonical typed tax contracts.

* Legislation and jurisdiction engine — Introduce versioned statutory authority and jurisdiction resolution.

* Rate and rule engine — Implement deterministic applicability, compound taxes, thresholds and exact rounding.

* Transaction determination — Integrate tax preview and authoritative transaction processing.

* Accounting integration — Establish tax requirements, posting evidence and ledger reconciliation.

* Core tax families — Implement indirect, income, corporate, employment and withholding taxation.

* Assessment and obligation lifecycle — Establish independently verifiable statutory obligations.

* Continuous taxation — Provide current and historical tax positions.

* Returns and filing — Implement genuine preparation, validation and submission evidence.

* Settlement and refunds — Reconcile actual financial and authority evidence.

* Advanced taxation — Implement international, treaty, customs, sectoral and other tax profiles.

* Tax planning — Introduce lawful, evidence-based scenario evaluation.

* Offline and distributed resilience — Verify local determination, synchronisation and independent organisation operation.

* Migration and compatibility — Preserve historical records while correcting defective behaviours.

* Production assurance — Complete independent file contracts, tests, benchmarks and D4 assessment.

### PART LXXV — ULTIMATE CAPABILITIES

### 94\. Target taxation capabilities

Universal taxation

Multi-jurisdiction

Versioned legislation

Dynamic tax rates

Compound taxes

Progressive taxation

VAT

GST

Sales tax

Turnover tax

Personal income tax

Corporate tax

PAYE

Withholding tax

Capital gains tax

Customs duties

Excise duties

Property tax

Wealth tax

Inheritance tax

Gift tax

Transaction taxes

Environmental taxes

Sectoral taxes

International taxation

Tax treaties

Transfer pricing

Tax groups

Tax exemptions

Tax reliefs

Tax credits

Tax losses

Deferred tax

Current tax

Tax assessments

Tax obligations

Tax returns

Electronic filing

Fiscalisation

Tax settlements

Tax refunds

Penalties and interest

Tax disputes

Tax compliance

Lawful tax planning

Continuous tax positions

Historical taxation

Tax reconciliation

Tax certificates

Exact arithmetic

Multi-currency

Multilingual

Offline-first

Self-hostable

Distributed

Federated

Sovereign

Resource-adaptive

Concurrent

Idempotent

Recoverable

Independently verifiable

Zero-trust integration

Safe Rust

These are target capabilities, not claims about existing implementation.

### PART LXXVI — FINAL ARCHITECTURAL BOUNDARIES

### 95\. Taxation within Vimbai

```text
rust/crates/
├── common/
│   └── Exact monetary and foundational types
│
├── calculations/
│   └── Reusable mathematical algorithms
│
├── kernel/
│   ├── ledger-core/
│   │   └── Authoritative financial truth
│   └── ledger-services/
│       └── Ledger integration
│
├── platform/
│   └── Access and platform capabilities
│
└── domains/
    ├── accounting/
    │   └── Financial recognition and accounting
    ├── taxation/
    │   └── Statutory tax determination and obligations
    ├── compliance/
    │   └── General regulatory compliance
    ├── reporting/
    │   └── Report composition and publication
    ├── audit/
    │   └── Independent assurance
    └── security/
        └── Security policy and decisions
```

| Question                                    | Authoritative owner                          |
| ------------------------------------------- | -------------------------------------------- |
| Which tax applies?                          | Taxation                                     |
| What statutory rate applies?                | Taxation                                     |
| What is the taxable amount?                 | Taxation using authoritative economic facts  |
| Is a tax exemption applicable?              | Taxation                                     |
| What tax should be charged?                 | Taxation                                     |
| How should tax be recognised financially?   | Accounting                                   |
| Was tax actually posted?                    | Ledger Core                                  |
| What is the committed tax account balance?  | Ledger Core                                  |
| What statutory tax obligation exists?       | Taxation                                     |
| Has a return been accepted?                 | Verified authority evidence                  |
| Has tax actually been paid?                 | Authoritative settlement and ledger evidence |
| How is the tax report presented?            | Reporting                                    |
| Is the organisation generally compliant?    | Compliance                                   |
| Who independently verifies the tax records? | Audit and authorised reviewers               |

Taxation owns statutory tax meaning. Accounting owns financial recognition. Ledger Core owns committed financial truth. Reporting owns the presentation of those results.

### PART LXXVII — FINAL REPOSITORY ASSESSMENT

### 96\. Verification status

| Requirement                             | Status              |
| --------------------------------------- | ------------------- |
| Existing Taxation directory             | Verified            |
| Existing package manifest               | Inspected           |
| Existing lib.rs                         | Inspected           |
| Existing rates.rs                       | Inspected           |
| Existing planning.rs                    | Inspected           |
| Existing compliance.rs                  | Partially inspected |
| Existing accounting.rs                  | Partially inspected |
| Accounting tax modules                  | Partially inspected |
| Existing tax duplication                | Confirmed           |
| Hardcoded rate fallback                 | Confirmed           |
| Unsupported filing and payment statuses | Confirmed           |
| Expanded architecture                   | Specified           |
| Complete dependency reconciliation      | Outstanding         |
| Jurisdiction-specific legal validation  | Outstanding         |
| Independent per-file contracts          | Outstanding         |
| Implementation                          | Not performed       |
| Compilation and testing                 | Not performed       |
| D4 readiness freeze                     | Outstanding         |

### 97\. Final recommendation

Retain and strengthen the existing `vimbai_service_tax` crate.

The highest priority is not adding more tax types. It is establishing a single authoritative tax determination system across Vimbai, eliminating the existing duplication between `domains/accounting/src/taxes.rs` and `domains/taxation/`.

The resulting Taxation crate should be capable of handling any legally expressible taxation model, from a single offline personal transaction to multinational tax obligations, without duplicating Ledger Core, Accounting, Compliance or Reporting.

I inspected the actual repository at commit `8d6cfb61a03f4d4ede7b90690a7bc2bd6150063d`. Retrieval limits prevented complete inspection of several larger files, and I have not exhaustively reconciled every consumer, database schema, calculation module or repository governance document. The proposed directory structure is therefore a comprehensive target architecture, not yet a frozen D4 implementation contract.

The fundamental objective is that whenever an economic transaction enters Vimbai, its applicable tax consequences can be determined, explained, accounted for, reconciled and made available immediately, without inventing statutory rules or compromising the integrity of the financial ledger.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 099 reconciliation.** Separate fixed legacy rates, filing sentinels, VAT classification and limited XBRL completeness from verified policy and filing evidence. See [xtask companion coverage](../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

**Batch 091 implementation handoff reconciliation.** Retain exact evidence but do not infer tax qualification or jurisdictional treatment from the product profile. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Do not infer document tax eligibility from accrual estimate; the synthetic same-currency initial example is tax-free. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Configured synthetic deduction is not a statutory amount, filing availability, remittance instruction or confirmation. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** A debit or separately itemized provider fee does not establish statutory tax treatment or determine whether original fiscal documents should be corrected. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Even itemized provider charge amounts do not establish tax treatment, recoverability or tax withholding. Qualify original evidence and governing policy separately. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Do not infer tax legitimacy from timing of advance, bank evidence or equal-sized supplier credit. Preserve independently authorized document treatment and original components. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Exact bill components and approved effective policy drive tax handling. Synthetic zero extras do not establish policy or tax rules. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Bind tax treatment to original exact components and authorized policy. Synthetic zero does not establish exemption or jurisdictional applicability. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 19 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Tax decisions consume supplied approved policies; planning, filing evidence, settlement and posting are separate outcome classes. This is not a tax ruling or filing authorization. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns authority boundary for policy, calculation, obligation, return and external evidence.

# Does not own

This file does not own adjacent domain decisions or independent ledger commitment.

# Invariants

Observed pinned source `rust/crates/domains/taxation/src/lib.rs:17` (`pub mod compliance;`): Taxation source root names accounting, compliance, planning and rates as separate modules.

Revision 60 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): The master defines independent tax, filing and settlement lifecycles, plus a planned full source tree.

Proposed qualified behavior: Keep compatibility output readable while qualifying statutory rates, return states and payment only on appropriate independent receipts.

Revision 48 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): Taxation contains rates, compliance, accounting and planning routes.

Proposed protected behavior: Require approved effective jurisdiction/rule/configuration and separately verify filing, settlement and ledger effects.

Revision 23 source observation at 2187ba166dcc (blob 513f5835e91a6771919488fd0177e4df8e8d542d): The pinned taxation crate includes compatibility defaults, local return/obligation status changes, and reporting projections.

Proposed protected behavior: Protected tax treatment starts only after approved effective policy and scoped classification, registration and source cut. Taxation owns determinations and return preparations; Accounting owns recognition; Ledger Services verifies journal effects. Regulatory owns source policy governance. Filing acknowledgement, assessment, liability, externally observed payment and allocation are independent. No live filing or payment is invoked by these contracts.

Keep existing compatibility data and distinguish actual observations from proposed effects.

Reconciliation rule: Master design distinguishes existing administrative records from proposed framework reference and authority-evidence designs; an exact planned location does not establish existing runtime support or legal qualification.

# Integration

```text
verified scope, exact values and owner evidence
   ↓
taxation, accounting or reporting owner module
   ↓
authorized consumer
```

# Scalability

No semantic limit is imposed on eligible record counts or amount precision. Bound staged working sets and concurrent operations.

# Determinism

Use immutable source revisions and deterministic ordering.

# Resource safety

Use Safe Rust and native concurrency; release allocations and transaction resources on failure.

# Errors

Distinguish invalid, refused, conflict, incomplete and unknown.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Protected representation: Version every policy pack, tax basis, revision and evidence schema. Preserve old status history without converting it to proof.

Keep exact Money, scoped IDs and versioned receipt types.

# Testing

File-specific proposed acceptance (NotRun): Synthetic stored return R and proposed assessment adapter A appear in design inventory; label R source-backed and A planned with independent fixture NotRun.

Proposed acceptance IDs TFX01, TFX02, TFX04, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC01, TC02, TC03, TC06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TX01, TX04, TX06, TX07, TX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Preserve existing compatibility tests; new readiness cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Revision 23: independent evidence for protected tax outcomes

This section specifies software behavior using fictional test values; it
does not certify any current legal rate, eligibility, form or deadline.
Keep compatibility calculations and histories addressable without allowing
their status labels to satisfy protected evidence gates.

| Owner | Content of owner receipt |
|---|---|
| Regulatory policy governance | Approved source snapshot, version, applicability and effective interval; missing or ambiguous coverage is Indeterminate. |
| Taxation determination | Scoped Book, legal reporting entity, registration, jurisdiction, period, currency, classified source cut, exact basis and rounding result. |
| Accounting / Ledger Services | Recognized liability or asset and booked allocation, exact immutable journal receipt and booking period. |
| External authority evidence | Independently verified response status, edition fingerprint, reporting entity, tax period, destination and acknowledged instant. |
| External payment evidence | Scoped original source, currency, direction, exact transferred amount and settlement reference. This never initiates a transfer. |

1. Resolve authorized scope and the taxing subject. Normalize dates using the
   approved tax calendar and effective policy interval. Reject overlapping
   candidates without explicit precedence, unbound registrations and unknown
   currency. Do not silently use the compatibility default.
2. Freeze the period cut, eligible transaction keys and coverage digest. For
   every line maintain the tax classification, exact gross/net/tax values and
   rate basis, with an explicit rounding point and residual treatment. Sum
   grouped exact values by tax code and currency. Reconcile completeness and
   totals independently; a balanced but incomplete cut stays incomplete.
3. Assign an immutable return revision ID and a canonical edition digest.
   Draft generation, artifact validation, approval and authority acceptance
   are separate transitions. Verify the authority receipt against the same
   entity, period, destination and edition. A mismatched or unavailable
   receipt cannot move the accepted state. A late correction generates a new
   linked edition; original approvals and prior outcomes remain readable.
4. For an external payment use its original scoped evidence ID and exact
   unapplied balance. Against expected obligation and open period revisions,
   commit the permitted allocation and linked financial effects once. If cash
   was already posted, require an eligible clearing/allocation treatment
   rather than posting cash again. No return label triggers payment.
5. Describe uncertainty explicitly. A lost response resolves with the
   original owner key: exact match returns the same authorized receipt,
   changed intent gives Conflict, unavailable verification remains Unknown.
   Neither an operational retry nor a reprint is new filing authorization.
6. Migrate historical status and amounts verbatim as compatibility evidence.
   Promote historical acceptance, liability or payment only after independent
   owner corroboration. Compare scoped entity, registration, cut and original
   reference as well as exact amounts. Keep all proposed acceptance cases
   synthetic and do not call live authority or payment endpoints.


---

## Revision 48: rule-backed tax return, close and remittance contract

**Admission.** Bind trusted tenant/Book and entity, tax type, eligible jurisdiction facts, original operation identity, source transaction and effective business date, currency, accounting cut, authorization and approved legal-rule release. Record rule source digest, applicability range, priority, approval revision and quantization. No rule, conflicting same-priority rules or missing jurisdiction yields Incomplete/Indeterminate; compatibility rates stay solely on the compatibility interface. Use exact decimal calculations under explicit inclusive/exclusive basis; preserve eligibility and residual audit details. Display policy evidence as software inputs, not a statement that the policy is legally current.

**Filing.** Compute candidate from complete authorized source facts. Freeze input coverage, legal rules and report/context versions at preparation. Stages Draft, Validated, Approved, Submitted, OutcomeUnknown, Accepted, Rejected have separate issuer evidence. Only trusted authority receipt ID with matching scoped artifact digest qualifies Accepted. Never infer acceptance from generated receipt, local flag or API status. On ambiguous handoff query original effect key with current read authority; retry only with same identity and bytes where the authority supports it. Amendment creates a new edition referencing original, explicit delta, approval and the appropriate accounting cut. Historical accepted bytes remain unchanged.

**Remittance and close.** Independently observe external movement and apply up to open exact liability against the identified obligation using a monotonic owner state version; overpayment remains explicitly unapplied. Accounting owns recognition, Ledger Core validates and durable owner receipt proves posted. Close freezes member/source cut and wins or loses the race against postings at atomic period revision. Unauthorized late work does not reopen period; use correction or formally approved reopening. Do not give withheld lines safe-looking zero values or qualify from numerical agreement alone. Preserve compatibility records, distinguish unknown proof from absent events and count tests only for conditions actually executed. TC01–TC12 are design-only fixtures.


## Revision 60: tax evidence, statutory selection and filing qualification

Planned file contracts refer to modules named in this master and state that implementation does not exist there at this pin. Existing flat Rust modules remain untouched. When migrating a proposed directory that shares an existing flat module's logical name, keep its public compatibility facade stable and arrange one Rust module entry point; do not register both a same-named file and directory module simultaneously. This is an engineering contract and does not assert any jurisdiction’s laws, currently applicable rate or permission to submit or remit.

### Type boundaries and qualification

- RuleEvidence: authority, jurisdiction, opaque source version and digest, interpretation proof, approved reviewer and period. Store effective applicability and recorded/known cut independently. A historical rule can be selected only relative to a qualified determination date and legal authority; a staged import, unverified local fallback or data from currently inactive package is not an authorized source. Unknown, conflicting, exempt, zero-rated and not-applicable are separate type states.
- TaxFact and Determination: bind taxpayer, Book, program, fact ID and source revision/cut with exact money, units, event and recorded dates. Require the approved rule and rate source including precedence/rounding. Determine side-effect-free preview with no tax, payments or Ledger writes. Keep pre-round amount, exact rate, output and residual trace distinct. In synthetic conformance tests USD 120 inclusive at a qualified example rate of 20 percent produces USD 100 base and USD 20 charge; not an applicable rate claim.
- ReturnEdition: immutable scoped taxpayer/program/authority/period, taxonomy and schema versions, complete source manifest and exact byte digest. Draft, validated content, authorized for submission, submission recorded, accepted, rejected and unknown are independent transitions with typed owner receipts. A locally generated file or transport acknowledgment does not make a return accepted. A changed payload/period must not inherit earlier approval even if total is unchanged.
- ScopedOperation: operation ID, approved result/destination and canonical semantic digest, expected owner revision, actor scope and time. Same ID and digest obtains original outcome, distinct digest conflicts. After timeout the state is Unknown until original authorized status lookup; no repeat effects, no substitute destination and no auto-resubmission. The compliance design does not authorize any action against a live authority.
- Settlement and Accounting: preserve separately verified external payment, approved allocation, authority application and durable Ledger posting references. No component carries or moves funds. Scope/period-valid Accounting decision and independent Ledger receipt are required before reporting a posted outcome.

### Protocol, failure and migration

Authorize fact/read scope before looking up metadata and recheck purpose and version at any release or execution fence. Stage and qualify policy signatures and interpretation separately. Freeze source cut(s), typed approved policy and applicable currencies; assess complete, deduplicated coverage rather than numeric equality. Use Safe Rust with bounded inputs and cursors bound to approved source revision and freshness; never trim an input stream and claim completeness. Calculate purely with explicit rounding policy. Before committed assessment/return or allocation, use deterministic writer key ordering and an atomic expected version fence; no provider reads while locks held. Concurrency over usage caps must not exceed the qualified scope's capacity. Publication rechecks audience, permission epoch and data residency.

Correct later facts through a reviewed successor calculation/assessment or return adjustment, under independently eligible Accounting and tax periods, without modifying prior issued bytes or old recognition. Historical fallback rate, filed and paid values remain readable as compatibility data but cannot upgrade to statutory or recognized status without independent proof. At cutover, reconcile original IDs, rule/source versions, amount/unit/time, receipts and qualified statuses. Missing mappings block affected scope despite equal totals. Preserve original writer until activation succeeds.

The TFX cases are **NotRun**. Required readiness evidence is exact build/profile and separate proof for source qualification, offline freshness, no-effect refusals, durable local effects, protected disclosure and any external authority status. Aggregate figures alone do not establish any of these.

## Rev162: Taxation file-level implementation readiness

The pinned map contains 1,467 Rust paths. This overlay adds the remaining 1,371 colocated contracts and preserves original source and design content. [Acceptance and compatibility](TAXATION-ACCEPTANCE-162.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
