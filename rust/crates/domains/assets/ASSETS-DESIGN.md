**Status:** design specification. It is not evidence that anything described here is implemented.

### Vimbai Assets — Comprehensive System Design

Target crate: `rust/crates/domains/assets/`

The Assets crate should become Vimbai's comprehensive asset lifecycle management, measurement, valuation and asset-specific financial processing domain, supporting individuals, households, communities, businesses, governments and international organisations.

It must expand the existing implementation rather than introduce a separate V2 assets engine. It must support offline-first operation, self-hosting, distributed organisations, immediate financial processing, exact monetary arithmetic and independent verification.

### 1\. Repository verification

Repository structure verified

I inspected the actual Vimbai repository using the Mukandara Repository Manager.

| Property                   | Verified result             |
| -------------------------- | --------------------------- |
| Repository                 | Benwellonedge28/Vimbai      |
| Crate                      | rust/crates/domains/assets/ |
| Existing Rust source files | 16                          |
| Cargo manifests            | 1                           |
| Source organisation        | Flat                        |
| Directory enumeration      | Complete                    |

Inspected commit:

`a8d6fd427f6ae99c3b63349e85318bb444ba5c8d`

[View the existing Assets crate on GitHub](https://github.com/Benwellonedge28/Vimbai/tree/a8d6fd427f6ae99c3b63349e85318bb444ba5c8d/rust/crates/domains/assets)

### 1.1 Existing directory structure

The following files actually exist in the repository:

```text
assets/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── amortization.rs
    ├── asset_schedule.rs
    ├── biological_assets.rs
    ├── depreciation.rs
    ├── disposal_account.rs
    ├── disposal_groups.rs
    ├── fixed_assets.rs
    ├── fixed_assets_register.rs
    ├── goodwill.rs
    ├── intangible_assets.rs
    ├── inventory.rs
    ├── investment_property.rs
    ├── lease_termination.rs
    ├── revaluation.rs
    └── revaluation_reserve.rs
```

These existing capabilities must be preserved, reconciled and expanded where appropriate. File existence alone does not establish implementation correctness or production readiness.

### 2\. Existing implementation assessment

The actual Cargo package is named `vimbai_assets`.

Its verified dependencies are:

```toml
[dependencies]
vimbai_common = { path = "../../common" }
serde = { workspace = true }
serde_json = { workspace = true }
vimbai_store = { path = "../../adapters/database" }
```

The existing crate already declares `#![forbid(unsafe_code)]`, which must be retained.

### 2.1 Existing capabilities to preserve

The crate's source documentation and public exports establish the following responsibilities.

| Existing module          | Responsibility                                               |
| ------------------------ | ------------------------------------------------------------ |
| amortization.rs          | Amortisation calculations                                    |
| asset_schedule.rs        | Asset schedules and register summaries                       |
| biological_assets.rs     | Biological asset classification, measurement and disclosures |
| depreciation.rs          | Depreciation methods and schedules                           |
| disposal_account.rs      | Disposal calculations and journal preparation                |
| disposal_groups.rs       | Disposal groups and impairment testing                       |
| fixed_assets.rs          | Fixed asset analysis                                         |
| fixed_assets_register.rs | Asset registration and lifecycle records                     |
| goodwill.rs              | Goodwill impairment testing                                  |
| intangible_assets.rs     | Intangible asset registration and amortisation               |
| inventory.rs             | Moved on 2026-12-27 to calculations/performance_measures       |
| investment_property.rs   | Investment property processing                               |
| lease_termination.rs     | Lease exits and settlements                                  |
| revaluation.rs           | Asset revaluation                                            |
| revaluation_reserve.rs   | Revaluation reserve management                               |

### 2.2 Verified architectural weaknesses

Inspection of the manifest, public API and portions of the inventory and fixed asset implementations identified concrete issues.

| Finding                                                   | Required correction                                                          |
| --------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Inventory monetary calculations use f64                   | Adopt authoritative exact monetary arithmetic                                |
| Inventory uses py_round2                                  | Apply configurable, currency-aware rounding policies                         |
| Fixed asset schedule has a hardcoded limit of 10 assets   | Replace with pagination and resource-aware processing                        |
| Replacement needs use a flat 10% assumption               | Use evidence-based asset condition and configurable assumptions              |
| Fixed asset reports expose floating-point monetary values | Introduce exact monetary output contracts                                    |
| Inventory valuation aggregates sales quantities           | Support chronological, transaction-level valuation                           |
| Inventory valuation permits LIFO                          | Restrict methods according to applicable accounting frameworks               |
| Multiple responsibilities occupy individual large files   | Decompose into maintainable, independently testable modules                  |
| Direct database adapter dependency                        | Separate domain calculations from persistence through appropriate interfaces |

These are verified findings from the inspected source portions, not hypothetical deficiencies.

The remaining source files have been enumerated but have not yet been audited line by line. Consequently, this document distinguishes the existing architecture from the proposed expansion and does not certify production readiness.

### 3\. Fundamental design objectives

The Assets crate shall support:

* Every supported asset class and lifecycle stage.

* Continuous depreciation, amortisation and asset measurement.

* Immediate asset-specific financial processing.

* Multiple accounting frameworks and measurement bases.

* Arbitrary organisational and asset portfolio sizes.

* Exact monetary and quantity arithmetic.

* Historical and point-in-time asset reconstruction.

* Offline, distributed, federated and self-hosted operation.

* Component-level asset management.

* Independent verification and complete traceability.

* Configurable policies rather than hardcoded business limits.

* Secure, deterministic and idempotent operations.

* Failure isolation between books and organisations.

* Extensible asset classes without rewriting the entire crate.

* Safe Rust throughout.

### 4\. Separation of responsibilities

The Assets crate must not become a second accounting engine, ledger, actuarial engine, inventory logistics platform or database.

| Component                                          | Authoritative responsibility                                                                 |
| -------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| domains/assets                                     | Asset lifecycle, carrying amounts, asset-specific measurements and financial event proposals |
| ledger_core                                        | Authoritative journal recording, balances, posting invariants and transaction integrity      |
| Accounting domain                                  | Accounting principles, recognition policies, account mapping and financial statements        |
| Common monetary primitives                         | Exact monetary arithmetic and rounding                                                       |
| Currency capabilities                              | Exchange rates, currency definitions and conversion                                          |
| Actuarial capabilities                             | Actuarial assumptions, probabilities and actuarial valuations                                |
| Statistics capabilities                            | General statistical calculations                                                             |
| Economic events capabilities                       | Shared economic event semantics                                                              |
| Contracts capabilities                             | Contractual rights, obligations and contractual terms                                        |
| Inventory or logistics capabilities, where present | Physical stock movement, warehousing and fulfilment                                          |
| Security domain                                    | Authorisation and security policy decisions                                                  |
| Database adapter                                   | Durable persistence, transactions and storage queries                                        |
| Synchronisation infrastructure                     | Replication, transport and conflict coordination                                             |
| Reporting capabilities                             | Report rendering, export and consolidated presentation                                       |

The names in this table describe architectural responsibilities. Except for the inspected Assets crate and its verified dependencies, they are not a claim that every corresponding crate already exists at the inspected commit.

### 4.1 Asset-specific financial processing

Target architecture: one authoritative ledger, with asset-specific calculations owned by the Assets domain.

Asset processing and ledger posting must participate in a coordinated atomic transaction where supported. Distributed workflows must use durable, idempotent coordination with explicit pending and reconciliation states.

An asset operation must never be reported as financially posted before authoritative ledger confirmation.

### 5\. Supported asset universe

| Asset class                   | Required coverage                                                                                 |
| ----------------------------- | ------------------------------------------------------------------------------------------------- |
| Property, plant and equipment | Land, buildings, machinery, vehicles and equipment                                                |
| Intangible assets             | Software, licences, patents, copyrights and qualifying development costs                          |
| Goodwill                      | Cash-generating unit allocation and impairment                                                    |
| Biological assets             | Livestock, crops, plantations and biological transformation                                       |
| Investment property           | Rental property and capital appreciation                                                          |
| Inventory                     | Raw materials, work in progress, finished goods and merchandise valuation                         |
| Right-of-use assets           | Lease-related asset measurement and derecognition                                                 |
| Natural resources             | Mineral assets, timber and depletion                                                              |
| Infrastructure                | Roads, bridges, dams, utilities and public infrastructure                                         |
| Heritage assets               | Museums, monuments and cultural assets                                                            |
| Digital assets                | Qualifying digital property and asset-specific measurement                                        |
| Construction in progress      | Capital projects and assets under construction                                                    |
| Personal assets               | Household property, vehicles, valuables and personal possessions                                  |
| Held-for-sale assets          | Disposal groups and discontinued-use classifications                                              |
| Agricultural produce          | Measurement at harvest and subsequent inventory transition                                        |
| Public service assets         | Service potential and public-sector measurement                                                   |
| Financial asset references    | Links to authoritative financial instrument records, without duplicating their measurement engine |

Asset classification must be extensible through versioned definitions, not a permanently fixed enumeration of asset categories.

### 6\. Comprehensive proposed directory structure

The following is the target expanded structure, not the current repository structure. Existing public interfaces must be preserved through compatibility modules until their consumers have migrated.

```text
rust/crates/domains/assets/
├── Cargo.toml
├── README.md
├── DESIGN.md
├── CHANGELOG.md
├── src/
│   ├── lib.rs
│   │
│   ├── foundation/
│   │   ├── mod.rs
│   │   ├── identifiers.rs
│   │   ├── asset_types.rs
│   │   ├── asset_state.rs
│   │   ├── asset_scope.rs
│   │   ├── ownership.rs
│   │   ├── measurement_basis.rs
│   │   ├── effective_time.rs
│   │   ├── invariants.rs
│   │   └── errors.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── taxonomy.rs
│   │   ├── categories.rs
│   │   ├── asset_classes.rs
│   │   ├── classification_rules.rs
│   │   ├── reclassification.rs
│   │   ├── custom_attributes.rs
│   │   └── validation.rs
│   │
│   ├── register/
│   │   ├── mod.rs
│   │   ├── asset_record.rs
│   │   ├── registration.rs
│   │   ├── amendments.rs
│   │   ├── relationships.rs
│   │   ├── identifiers.rs
│   │   ├── queries.rs
│   │   ├── history.rs
│   │   ├── bulk_registration.rs
│   │   ├── duplicate_detection.rs
│   │   └── reconciliation.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── state_machine.rs
│   │   ├── transitions.rs
│   │   ├── acquisition.rs
│   │   ├── commissioning.rs
│   │   ├── activation.rs
│   │   ├── suspension.rs
│   │   ├── retirement.rs
│   │   ├── abandonment.rs
│   │   ├── replacement.rs
│   │   ├── derecognition.rs
│   │   └── lifecycle_history.rs
│   │
│   ├── acquisition/
│   │   ├── mod.rs
│   │   ├── purchase.rs
│   │   ├── construction.rs
│   │   ├── donation.rs
│   │   ├── inheritance.rs
│   │   ├── exchange.rs
│   │   ├── non_exchange.rs
│   │   ├── business_combination.rs
│   │   ├── opening_balances.rs
│   │   └── initial_measurement.rs
│   │
│   ├── capitalization/
│   │   ├── mod.rs
│   │   ├── qualifying_costs.rs
│   │   ├── directly_attributable.rs
│   │   ├── borrowing_costs.rs
│   │   ├── restoration_costs.rs
│   │   ├── subsequent_expenditure.rs
│   │   ├── capitalization_policy.rs
│   │   ├── thresholds.rs
│   │   └── expense_classification.rs
│   │
│   ├── components/
│   │   ├── mod.rs
│   │   ├── component_record.rs
│   │   ├── decomposition.rs
│   │   ├── cost_allocation.rs
│   │   ├── component_replacement.rs
│   │   ├── major_inspections.rs
│   │   ├── aggregation.rs
│   │   └── component_history.rs
│   │
│   ├── measurement/
│   │   ├── mod.rs
│   │   ├── carrying_amount.rs
│   │   ├── historical_cost.rs
│   │   ├── deemed_cost.rs
│   │   ├── current_cost.rs
│   │   ├── replacement_cost.rs
│   │   ├── fair_value.rs
│   │   ├── current_operational_value.rs
│   │   ├── recoverable_amount.rs
│   │   ├── residual_value.rs
│   │   ├── service_potential.rs
│   │   ├── measurement_history.rs
│   │   └── validation.rs
│   │
│   ├── valuation/
│   │   ├── mod.rs
│   │   ├── valuation_request.rs
│   │   ├── valuation_result.rs
│   │   ├── assumptions.rs
│   │   ├── evidence.rs
│   │   ├── hierarchy.rs
│   │   ├── uncertainty.rs
│   │   ├── sensitivity.rs
│   │   ├── independent_appraisal.rs
│   │   ├── valuation_review.rs
│   │   ├── approaches/
│   │   │   ├── mod.rs
│   │   │   ├── market.rs
│   │   │   ├── income.rs
│   │   │   └── cost.rs
│   │   └── models/
│   │       ├── mod.rs
│   │       ├── model_contract.rs
│   │       ├── model_registry.rs
│   │       ├── model_version.rs
│   │       └── model_validation.rs
│   │
│   ├── depreciation/
│   │   ├── mod.rs
│   │   ├── engine.rs
│   │   ├── depreciable_amount.rs
│   │   ├── useful_life.rs
│   │   ├── residual_value.rs
│   │   ├── commencement.rs
│   │   ├── cessation.rs
│   │   ├── accumulated.rs
│   │   ├── partial_period.rs
│   │   ├── estimate_changes.rs
│   │   ├── corrections.rs
│   │   ├── method_selection.rs
│   │   ├── rounding_reconciliation.rs
│   │   ├── methods/
│   │   │   ├── mod.rs
│   │   │   ├── straight_line.rs
│   │   │   ├── reducing_balance.rs
│   │   │   ├── double_declining.rs
│   │   │   ├── units_of_production.rs
│   │   │   ├── sum_of_years_digits.rs
│   │   │   ├── usage_based.rs
│   │   │   └── custom_method.rs
│   │   └── schedules/
│   │       ├── mod.rs
│   │       ├── generation.rs
│   │       ├── incremental.rs
│   │       ├── projection.rs
│   │       ├── recalculation.rs
│   │       └── reconciliation.rs
│   │
│   ├── amortization/
│   │   ├── mod.rs
│   │   ├── engine.rs
│   │   ├── finite_life.rs
│   │   ├── indefinite_life.rs
│   │   ├── commencement.rs
│   │   ├── cessation.rs
│   │   ├── residual_value.rs
│   │   ├── estimate_changes.rs
│   │   ├── methods/
│   │   │   ├── mod.rs
│   │   │   ├── straight_line.rs
│   │   │   ├── consumption_based.rs
│   │   │   └── custom_method.rs
│   │   └── schedules/
│   │       ├── mod.rs
│   │       ├── generation.rs
│   │       ├── incremental.rs
│   │       └── reconciliation.rs
│   │
│   ├── depletion/
│   │   ├── mod.rs
│   │   ├── resource_base.rs
│   │   ├── recoverable_reserves.rs
│   │   ├── extraction.rs
│   │   ├── units_of_production.rs
│   │   ├── reserve_revision.rs
│   │   └── depletion_schedule.rs
│   │
│   ├── impairment/
│   │   ├── mod.rs
│   │   ├── indicators.rs
│   │   ├── assessment.rs
│   │   ├── recoverable_amount.rs
│   │   ├── impairment_loss.rs
│   │   ├── reversal.rs
│   │   ├── allocation.rs
│   │   ├── testing_frequency.rs
│   │   ├── cash_generating/
│   │   │   ├── mod.rs
│   │   │   ├── unit.rs
│   │   │   ├── grouping.rs
│   │   │   ├── value_in_use.rs
│   │   │   └── fair_value_less_disposal.rs
│   │   └── non_cash_generating/
│   │       ├── mod.rs
│   │       ├── service_potential.rs
│   │       ├── recoverable_service_amount.rs
│   │       └── assessment.rs
│   │
│   ├── revaluation/
│   │   ├── mod.rs
│   │   ├── engine.rs
│   │   ├── eligibility.rs
│   │   ├── class_revaluation.rs
│   │   ├── upward.rs
│   │   ├── downward.rs
│   │   ├── accumulated_adjustment.rs
│   │   ├── subsequent_measurement.rs
│   │   └── reserve/
│   │       ├── mod.rs
│   │       ├── movements.rs
│   │       ├── utilization.rs
│   │       ├── realization.rs
│   │       └── reconciliation.rs
│   │
│   ├── fixed_assets/
│   │   ├── mod.rs
│   │   ├── property.rs
│   │   ├── land.rs
│   │   ├── buildings.rs
│   │   ├── plant.rs
│   │   ├── machinery.rs
│   │   ├── equipment.rs
│   │   ├── vehicles.rs
│   │   ├── furniture.rs
│   │   └── analysis.rs
│   │
│   ├── intangible_assets/
│   │   ├── mod.rs
│   │   ├── recognition.rs
│   │   ├── identifiable_rights.rs
│   │   ├── software.rs
│   │   ├── patents.rs
│   │   ├── licences.rs
│   │   ├── copyrights.rs
│   │   ├── research.rs
│   │   ├── development.rs
│   │   ├── useful_life.rs
│   │   └── derecognition.rs
│   │
│   ├── goodwill/
│   │   ├── mod.rs
│   │   ├── recognition.rs
│   │   ├── allocation.rs
│   │   ├── cash_generating_units.rs
│   │   ├── impairment_testing.rs
│   │   ├── restructuring.rs
│   │   └── disposal_allocation.rs
│   │
│   ├── biological_assets/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   ├── livestock.rs
│   │   ├── crops.rs
│   │   ├── bearer_plants.rs
│   │   ├── forestry.rs
│   │   ├── aquaculture.rs
│   │   ├── measurement.rs
│   │   ├── transformation.rs
│   │   ├── growth.rs
│   │   ├── reproduction.rs
│   │   ├── mortality.rs
│   │   ├── harvest.rs
│   │   ├── agricultural_produce.rs
│   │   └── disclosure.rs
│   │
│   ├── investment_property/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   ├── recognition.rs
│   │   ├── cost_model.rs
│   │   ├── fair_value_model.rs
│   │   ├── mixed_use.rs
│   │   ├── transfers.rs
│   │   ├── subsequent_measurement.rs
│   │   └── derecognition.rs
│   │
│   ├── inventory/
│   │   ├── mod.rs
│   │   ├── valuation_engine.rs
│   │   ├── cost_layers.rs
│   │   ├── opening_inventory.rs
│   │   ├── acquisition_cost.rs
│   │   ├── conversion_cost.rs
│   │   ├── overhead_allocation.rs
│   │   ├── cost_of_goods_sold.rs
│   │   ├── negative_stock_policy.rs
│   │   ├── valuation_reconciliation.rs
│   │   ├── methods/
│   │   │   ├── mod.rs
│   │   │   ├── fifo.rs
│   │   │   ├── lifo.rs
│   │   │   ├── weighted_average.rs
│   │   │   ├── moving_average.rs
│   │   │   ├── specific_identification.rs
│   │   │   ├── standard_cost.rs
│   │   │   └── retail_method.rs
│   │   └── realizable_value/
│   │       ├── mod.rs
│   │       ├── estimation.rs
│   │       ├── write_down.rs
│   │       ├── reversal.rs
│   │       └── obsolescence.rs
│   │
│   ├── leased_assets/
│   │   ├── mod.rs
│   │   ├── right_of_use.rs
│   │   ├── initial_measurement.rs
│   │   ├── subsequent_measurement.rs
│   │   ├── modifications.rs
│   │   ├── impairment.rs
│   │   └── termination/
│   │       ├── mod.rs
│   │       ├── full_termination.rs
│   │       ├── partial_termination.rs
│   │       ├── settlement_reference.rs
│   │       └── derecognition.rs
│   │
│   ├── construction_in_progress/
│   │   ├── mod.rs
│   │   ├── project_asset.rs
│   │   ├── accumulated_cost.rs
│   │   ├── qualifying_expenditure.rs
│   │   ├── stage_completion.rs
│   │   ├── partial_commissioning.rs
│   │   ├── abandoned_projects.rs
│   │   └── capitalization_transfer.rs
│   │
│   ├── natural_resources/
│   │   ├── mod.rs
│   │   ├── mineral_assets.rs
│   │   ├── exploration_assets.rs
│   │   ├── oil_and_gas.rs
│   │   ├── timber.rs
│   │   ├── resource_interests.rs
│   │   └── restoration_reference.rs
│   │
│   ├── public_sector/
│   │   ├── mod.rs
│   │   ├── infrastructure.rs
│   │   ├── heritage.rs
│   │   ├── community_assets.rs
│   │   ├── public_service_assets.rs
│   │   ├── restricted_assets.rs
│   │   ├── service_potential.rs
│   │   └── operational_measurement.rs
│   │
│   ├── personal_assets/
│   │   ├── mod.rs
│   │   ├── household_property.rs
│   │   ├── personal_vehicles.rs
│   │   ├── valuables.rs
│   │   ├── collectibles.rs
│   │   ├── personal_use.rs
│   │   └── ownership_shares.rs
│   │
│   ├── digital_assets/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   ├── digital_property.rs
│   │   ├── qualifying_tokens.rs
│   │   ├── ownership_evidence.rs
│   │   └── measurement_policy.rs
│   │
│   ├── disposal/
│   │   ├── mod.rs
│   │   ├── sale.rs
│   │   ├── donation.rs
│   │   ├── destruction.rs
│   │   ├── scrapping.rs
│   │   ├── exchange.rs
│   │   ├── partial_disposal.rs
│   │   ├── disposal_costs.rs
│   │   ├── gain_loss.rs
│   │   ├── derecognition.rs
│   │   └── held_for_sale/
│   │       ├── mod.rs
│   │       ├── classification.rs
│   │       ├── eligibility.rs
│   │       ├── disposal_group.rs
│   │       ├── measurement.rs
│   │       ├── impairment.rs
│   │       ├── reversal.rs
│   │       └── completion.rs
│   │
│   ├── transfers/
│   │   ├── mod.rs
│   │   ├── location_transfer.rs
│   │   ├── custodian_transfer.rs
│   │   ├── classification_transfer.rs
│   │   ├── department_transfer.rs
│   │   ├── book_transfer.rs
│   │   ├── organisation_transfer.rs
│   │   └── transfer_reconciliation.rs
│   │
│   ├── ownership/
│   │   ├── mod.rs
│   │   ├── legal_ownership.rs
│   │   ├── beneficial_ownership.rs
│   │   ├── joint_ownership.rs
│   │   ├── fractional_interests.rs
│   │   ├── custodianship.rs
│   │   ├── encumbrance_reference.rs
│   │   └── ownership_history.rs
│   │
│   ├── physical_management/
│   │   ├── mod.rs
│   │   ├── location.rs
│   │   ├── assignment.rs
│   │   ├── asset_tag.rs
│   │   ├── serial_number.rs
│   │   ├── condition.rs
│   │   ├── utilization.rs
│   │   ├── inspections.rs
│   │   ├── physical_verification.rs
│   │   ├── missing_assets.rs
│   │   └── verification_history.rs
│   │
│   ├── maintenance/
│   │   ├── mod.rs
│   │   ├── maintenance_reference.rs
│   │   ├── condition_assessment.rs
│   │   ├── repair_expenditure.rs
│   │   ├── major_overhaul.rs
│   │   ├── useful_life_impact.rs
│   │   └── replacement_assessment.rs
│   │
│   ├── measurement_books/
│   │   ├── mod.rs
│   │   ├── measurement_profile.rs
│   │   ├── financial_basis.rs
│   │   ├── tax_basis.rs
│   │   ├── management_basis.rs
│   │   ├── regulatory_basis.rs
│   │   ├── parallel_measurement.rs
│   │   └── basis_reconciliation.rs
│   │
│   ├── policies/
│   │   ├── mod.rs
│   │   ├── policy_reference.rs
│   │   ├── policy_resolution.rs
│   │   ├── asset_class_policy.rs
│   │   ├── measurement_policy.rs
│   │   ├── depreciation_policy.rs
│   │   ├── capitalization_policy.rs
│   │   ├── jurisdiction_profile.rs
│   │   ├── policy_version.rs
│   │   └── policy_transition.rs
│   │
│   ├── events/
│   │   ├── mod.rs
│   │   ├── asset_event.rs
│   │   ├── acquisition_event.rs
│   │   ├── measurement_event.rs
│   │   ├── depreciation_event.rs
│   │   ├── impairment_event.rs
│   │   ├── revaluation_event.rs
│   │   ├── transfer_event.rs
│   │   ├── disposal_event.rs
│   │   └── event_validation.rs
│   │
│   ├── financial_effects/
│   │   ├── mod.rs
│   │   ├── effect_proposal.rs
│   │   ├── recognition_effect.rs
│   │   ├── depreciation_effect.rs
│   │   ├── amortization_effect.rs
│   │   ├── depletion_effect.rs
│   │   ├── impairment_effect.rs
│   │   ├── revaluation_effect.rs
│   │   ├── disposal_effect.rs
│   │   ├── posting_reference.rs
│   │   └── effect_reconciliation.rs
│   │
│   ├── temporal/
│   │   ├── mod.rs
│   │   ├── effective_dates.rs
│   │   ├── recorded_dates.rs
│   │   ├── as_of_measurement.rs
│   │   ├── historical_reconstruction.rs
│   │   ├── backdated_events.rs
│   │   ├── future_events.rs
│   │   ├── restatement.rs
│   │   └── temporal_consistency.rs
│   │
│   ├── continuous_processing/
│   │   ├── mod.rs
│   │   ├── incremental_measurement.rs
│   │   ├── accrual_calculation.rs
│   │   ├── due_effects.rs
│   │   ├── catch_up.rs
│   │   ├── processing_watermark.rs
│   │   ├── recomputation.rs
│   │   └── projection_freshness.rs
│   │
│   ├── planning/
│   │   ├── mod.rs
│   │   ├── replacement_requirements.rs
│   │   ├── capital_expenditure_inputs.rs
│   │   ├── lifecycle_cost_inputs.rs
│   │   ├── remaining_useful_life.rs
│   │   ├── scenario_measurement.rs
│   │   └── forecast_inputs.rs
│   │
│   ├── queries/
│   │   ├── mod.rs
│   │   ├── asset_query.rs
│   │   ├── portfolio_query.rs
│   │   ├── historical_query.rs
│   │   ├── movement_query.rs
│   │   ├── carrying_amount_query.rs
│   │   ├── filters.rs
│   │   └── pagination.rs
│   │
│   ├── disclosures/
│   │   ├── mod.rs
│   │   ├── asset_movements.rs
│   │   ├── depreciation_disclosure.rs
│   │   ├── impairment_disclosure.rs
│   │   ├── revaluation_disclosure.rs
│   │   ├── intangible_disclosure.rs
│   │   ├── biological_disclosure.rs
│   │   ├── fair_value_disclosure.rs
│   │   ├── commitments_reference.rs
│   │   └── restricted_assets.rs
│   │
│   ├── reconciliation/
│   │   ├── mod.rs
│   │   ├── register_to_ledger.rs
│   │   ├── component_reconciliation.rs
│   │   ├── movement_reconciliation.rs
│   │   ├── reserve_reconciliation.rs
│   │   ├── schedule_reconciliation.rs
│   │   ├── physical_reconciliation.rs
│   │   ├── discrepancy.rs
│   │   └── correction_proposal.rs
│   │
│   ├── evidence/
│   │   ├── mod.rs
│   │   ├── acquisition_evidence.rs
│   │   ├── ownership_evidence.rs
│   │   ├── valuation_evidence.rs
│   │   ├── inspection_evidence.rs
│   │   ├── disposal_evidence.rs
│   │   ├── document_reference.rs
│   │   └── provenance.rs
│   │
│   ├── ports/
│   │   ├── mod.rs
│   │   ├── asset_repository.rs
│   │   ├── measurement_repository.rs
│   │   ├── policy_provider.rs
│   │   ├── valuation_provider.rs
│   │   ├── evidence_provider.rs
│   │   ├── posting_confirmation.rs
│   │   └── transaction_context.rs
│   │
│   ├── consistency/
│   │   ├── mod.rs
│   │   ├── version_preconditions.rs
│   │   ├── idempotency_context.rs
│   │   ├── conflict_detection.rs
│   │   ├── operation_identity.rs
│   │   └── invariant_validation.rs
│   │
│   ├── offline/
│   │   ├── mod.rs
│   │   ├── provisional_measurement.rs
│   │   ├── pending_operations.rs
│   │   ├── cached_policy_validation.rs
│   │   ├── stale_valuation.rs
│   │   └── conflict_resolution_rules.rs
│   │
│   ├── migration/
│   │   ├── mod.rs
│   │   ├── legacy_register.rs
│   │   ├── opening_measurement.rs
│   │   ├── historical_import.rs
│   │   ├── decimal_conversion.rs
│   │   ├── classification_mapping.rs
│   │   ├── duplicate_resolution.rs
│   │   └── migration_validation.rs
│   │
│   ├── compatibility/
│   │   ├── mod.rs
│   │   ├── legacy_exports.rs
│   │   ├── legacy_requests.rs
│   │   ├── legacy_responses.rs
│   │   ├── legacy_json.rs
│   │   └── deprecation_policy.rs
│   │
│   ├── verification/
│   │   ├── mod.rs
│   │   ├── calculation_verification.rs
│   │   ├── lifecycle_verification.rs
│   │   ├── evidence_verification.rs
│   │   ├── reconciliation_verification.rs
│   │   └── reproducibility.rs
│   │
│   └── diagnostics/
│       ├── mod.rs
│       ├── validation_report.rs
│       ├── measurement_diagnostics.rs
│       ├── processing_diagnostics.rs
│       └── consistency_report.rs
│
├── tests/
│   ├── lifecycle/
│   ├── depreciation/
│   ├── amortization/
│   ├── depletion/
│   ├── impairment/
│   ├── revaluation/
│   ├── inventory/
│   ├── biological_assets/
│   ├── investment_property/
│   ├── leased_assets/
│   ├── public_sector/
│   ├── accounting_conformance/
│   ├── ledger_integration/
│   ├── temporal/
│   ├── concurrency/
│   ├── offline/
│   ├── recovery/
│   ├── migration/
│   ├── security/
│   ├── property_tests/
│   └── regression/
│
├── benches/
│   ├── depreciation.rs
│   ├── portfolio_measurement.rs
│   ├── inventory_valuation.rs
│   ├── historical_queries.rs
│   └── reconciliation.rs
│
└── docs/
    ├── ARCHITECTURE.md
    ├── DOMAIN_BOUNDARIES.md
    ├── ASSET_LIFECYCLE.md
    ├── MEASUREMENT.md
    ├── MONETARY_PRECISION.md
    ├── ACCOUNTING_INTEGRATION.md
    ├── LEDGER_INTEGRATION.md
    ├── CONTINUOUS_PROCESSING.md
    ├── CONCURRENCY.md
    ├── OFFLINE_OPERATION.md
    ├── SECURITY.md
    ├── MIGRATION.md
    ├── VERIFICATION.md
    ├── CONFORMANCE.md
    ├── PERFORMANCE.md
    ├── IMPLEMENTATION_PLAN.md
    └── READINESS.md
```

All proposed files must have substantive responsibilities. Empty modules and placeholder implementations must not be accepted as completed work. During implementation, overlapping responsibilities in this proposed tree must be consolidated rather than implemented twice.

### 7\. Asset lifecycle architecture

An asset must have a complete, historically reconstructable lifecycle.

Illustrative lifecycle. Actual permitted transitions depend on asset class and applicable policy.

Each lifecycle transition must specify its permitted starting state, required evidence, effective date, financial implications, authorisation requirements, version preconditions and resulting state.

Historical asset records must not disappear merely because an asset has been sold, destroyed or fully depreciated.

### 8\. Universal asset record

Every registered asset should have a canonical asset identity and extensible attributes.

| Attribute group | Information                                              |
| --------------- | -------------------------------------------------------- |
| Identity        | Asset ID, external references and classification         |
| Scope           | Book, organisation and applicable ownership context      |
| Description     | Name, description and asset-specific attributes          |
| Acquisition     | Date, source, acquisition method and evidence            |
| Ownership       | Legal ownership, beneficial interest and custody         |
| Financial       | Cost, residual value and measurement references          |
| Lifecycle       | Recognition, commissioning, retirement and disposal      |
| Physical        | Location, serial number, condition and asset tag         |
| Components      | Parent asset and component relationships                 |
| Policies        | Applicable measurement and depreciation policy versions  |
| Temporal        | Effective time, recorded time and record version         |
| Evidence        | Valuation, acquisition and ownership evidence references |
| Ledger linkage  | Confirmed financial transaction references               |

An asset can have multiple measurement bases without requiring multiple independent asset identities.

For example, a vehicle may have a financial carrying amount, tax written-down value, management valuation and insurance replacement estimate.

These are different measurements of the same asset.

### 9\. Exact monetary arithmetic

All authoritative monetary calculations must use Vimbai's shared monetary primitives.

The Assets crate must not create another `Money` type.

Required arithmetic characteristics include arbitrary-precision decimal representation, checked operations, explicit rounding, currency validation, deterministic allocation and preservation of calculation precision.

The six-decimal wire boundary previously established for Vimbai must not be interpreted as a requirement to round every intermediate calculation to six decimal places.

### Depreciation example

### Illustrative straight-line depreciation

Acquisition cost ($)

Residual value ($)

Useful life

5 years

Annual depreciation

### $1,800.00

Monthly equivalent

### $150.00

Illustrative calculator only. Production calculations must use exact decimal arithmetic and applicable time conventions.

The production engine must additionally account for partial periods, component depreciation, changes in estimates, impairment, revaluation, disposal and final rounding reconciliation.

### 10\. Continuous asset processing

Vimbai must not require users to wait until the end of a month or financial year to determine asset values.

Users should be able to obtain asset measurements and financial information as of any supported effective time.

| Query time      | Expected capability                                |
| --------------- | -------------------------------------------------- |
| Any minute      | Applicable as-of carrying amount                   |
| Any hour        | Asset movement and measurement position            |
| Any day         | Depreciation, amortisation and impairment position |
| Any month       | Asset movements and reconciliation                 |
| Any year        | Historical asset position                          |
| Custom interval | Asset-specific movement and disclosure data        |
| Future date     | Clearly labelled projected measurement             |

### 10.1 Continuous measurement without excessive journal entries

Vimbai should not generate billions of unnecessary journal entries merely because users request minute-level information.

Instead, the Assets domain should calculate incremental measurement effects from authoritative events and policies. Accounting orchestration should determine when those effects become recognised ledger postings.

The system must distinguish between:

| State                | Meaning                                          |
| -------------------- | ------------------------------------------------ |
| Posted               | Confirmed by the authoritative ledger            |
| Accrued but unposted | Calculated financial effect awaiting recognition |
| Provisional          | Dependent on incomplete information              |
| Projected            | Future estimate                                  |
| Restated             | Reconstructed using an authorised correction     |

Reports must disclose their basis and freshness. They must not present unposted estimates as authoritative ledger balances.

### 11\. Depreciation and amortisation

The depreciation and amortisation engines must support configurable methods, conventions and applicable policy restrictions.

Required functionality includes component-level calculation, variable useful lives, partial-period calculations, production-based measurement, estimate changes, depreciation cessation, disposal-period calculations, schedule regeneration and reconciliation.

Useful lives must support suitable time or usage units, rather than being restricted to integer years.

### Mandatory invariants

For an ordinary cost-model depreciable asset, cumulative depreciation must not exceed the applicable depreciable amount.

Depreciation must begin when the applicable recognition policy requires it, ordinarily when an asset is available for use, rather than automatically on its purchase date.

Changes in useful life or residual value must be handled prospectively where required by the applicable accounting framework.

Indefinite-life intangible assets must not automatically receive amortisation charges. Goodwill treatment must follow the selected accounting framework.

### 12\. Impairment and revaluation

The Assets domain must support asset-level, component-level, cash-generating-unit and applicable non-cash-generating asset impairment.

For a conventional IAS 36 recoverable amount calculation:

RA=\\max(VIU,FVLCD)IL=\\max(0,CA-RA)

Where:

| Symbol | Meaning                           |
| ------ | --------------------------------- |
| RA     | Recoverable amount                |
| VIU    | Value in use                      |
| FVLCD  | Fair value less costs of disposal |
| CA     | Carrying amount                   |
| IL     | Impairment loss                   |

General discounting, probability and statistical calculations must be delegated to appropriate shared capabilities.

The Assets domain owns the application of those calculations to an asset-specific impairment assessment.

Revaluation must support class-wide consistency, previous revaluation movements, applicable surplus utilisation, downward adjustments, subsequent depreciation and derecognition.

The authoritative financial revaluation reserve balance must remain in the ledger. Asset-specific reserve attribution must reconcile with that balance.

### 13\. Inventory valuation

The existing inventory module requires substantial expansion, particularly because its inspected implementation uses floating-point monetary arithmetic and aggregate sales quantities.

The expanded valuation engine must support transaction chronology, deterministic cost layers, opening inventory, purchase returns, sales returns, conversion costs, overhead allocation, production losses, write-downs and reversals.

| Valuation method        | Required treatment                                     |
| ----------------------- | ------------------------------------------------------ |
| FIFO                    | Consume eligible oldest cost layers                    |
| LIFO                    | Available only where the selected framework permits    |
| Weighted average        | Calculate the applicable periodic weighted cost        |
| Moving average          | Recalculate according to transaction chronology        |
| Specific identification | Associate costs with individually identified items     |
| Standard cost           | Support permitted approximation and variance treatment |
| Retail method           | Support permitted approximation of inventory cost      |

Physical stock quantities and financial valuation must reconcile, but the Assets crate must not duplicate warehouse management, procurement, fulfilment or stock transport engines.

### 14\. Accounting standards and global applicability

The crate must support versioned accounting policies suitable for IFRS, IFRS for SMEs, IPSAS, national accounting frameworks, permitted tax bases and personal asset measurement.

Relevant standards include:

| Standard | Asset-specific application                     |
| -------- | ---------------------------------------------- |
| IAS 2    | Inventory measurement                          |
| IAS 16   | Property, plant and equipment                  |
| IAS 23   | Qualifying borrowing costs                     |
| IAS 36   | Impairment                                     |
| IAS 38   | Intangible assets                              |
| IAS 40   | Investment property                            |
| IAS 41   | Biological assets                              |
| IFRS 3   | Goodwill and acquired asset measurement inputs |
| IFRS 5   | Assets held for sale and disposal groups       |
| IFRS 6   | Exploration and evaluation assets              |
| IFRS 13  | Fair value measurement                         |
| IFRS 16  | Right-of-use assets                            |
| IPSAS 21 | Non-cash-generating asset impairment           |
| IPSAS 26 | Cash-generating asset impairment               |
| IPSAS 31 | Intangible assets                              |
| IPSAS 43 | Leases                                         |
| IPSAS 45 | Property, plant and equipment                  |
| IPSAS 46 | Measurement                                    |

The Accounting domain must own authoritative accounting principles and framework interpretation.

The Assets crate implements asset-specific behaviour using resolved policies. It must not create an independent accounting standards engine.

This standards list is a design coverage target, not a completed standards conformance audit.

### 15\. Integration with Actuarial

The Assets crate must not duplicate the proposed common actuarial capabilities.

Actuarial services may provide inputs for asset restoration estimates, survival probabilities, remaining service-life estimates, mortality-related biological asset models and long-duration uncertainty assessments.

| Actuarial responsibility | Assets responsibility                              |
| ------------------------ | -------------------------------------------------- |
| Probability models       | Apply relevant results to asset assessments        |
| Survival curves          | Interpret asset-specific service-life implications |
| Actuarial assumptions    | Reference approved assumption sets                 |
| Stochastic projections   | Consume relevant valuation inputs                  |
| Uncertainty measurement  | Preserve asset-specific valuation evidence         |

The Assets crate must not implement mortality tables, general actuarial mathematics, pension valuations or insurance liability models.

Similarly, an actuarially estimated restoration obligation remains an obligation managed by the appropriate domain. Assets may consume its approved measurement for qualifying asset cost recognition.

### 16\. Integration with Ledger Core

The Assets domain produces financial effect proposals. It does not own authoritative journal balances.

For example, acquisition of machinery for $10,000 may produce the following accounting result after policy resolution.

| Account         | Debit   | Credit  |
| --------------- | ------- | ------- |
| Machinery       | $10,000 |         |
| Cash or payable |         | $10,000 |

Subsequent depreciation of $150 may produce:

| Account                  | Debit | Credit |
| ------------------------ | ----- | ------ |
| Depreciation expense     | $150  |        |
| Accumulated depreciation |       | $150   |

The actual account identifiers must be resolved by accounting orchestration, not hardcoded into the Assets crate.

### Financial effect proposal contract

Each proposal must carry the asset identity, operation identity, source economic event reference, applicable measurement basis, exact monetary amounts, effective date, policy version, expected asset version and calculation evidence.

Ledger Core must retain responsibility for atomic posting, balancing, authoritative journal sequencing, durability, posting idempotency, immutable financial history and ledger-level verification.

### 17\. Concurrency and consistency

Vimbai must safely support multiple users and devices interacting with the same asset portfolio.

The Assets crate must define domain-specific consistency rules while reusing shared concurrency and persistence infrastructure.

| Concurrent operations              | Required behaviour                                      |
| ---------------------------------- | ------------------------------------------------------- |
| Two depreciation requests          | Prevent duplicate recognition                           |
| Disposal and depreciation          | Resolve according to effective time and lifecycle state |
| Simultaneous asset edits           | Detect incompatible record versions                     |
| Revaluation and impairment         | Preserve deterministic measurement ordering             |
| Concurrent inventory consumption   | Prevent inconsistent cost-layer allocation              |
| Component replacement and disposal | Validate parent and component relationships             |
| Offline asset transfer             | Detect incompatible ownership or custody changes        |

Optimistic version checks, atomic persistence, transaction isolation and durable coordination must be implemented at their appropriate infrastructure boundaries.

The Assets domain must not introduce a second database transaction manager or distributed consensus engine.

### 18\. Offline-first operation

Vimbai must remain useful without internet connectivity.

An offline device should be capable of registering assets, recording acquisitions, calculating depreciation, performing physical verification, recording maintenance-related changes, preparing disposals and producing locally available asset summaries.

Offline measurements dependent on unavailable exchange rates, valuation evidence or expired policies must be identified appropriately.

Conflicting financial operations must never be resolved through silent last-write-wins behaviour.

### 19\. End-to-end security

The Assets crate must operate within Vimbai's zero-trust architecture.

Every operation must be scoped to an authorised book and organisation, and sensitive asset operations must be evaluated using authoritative identity, RBAC, ABAC and security evidence.

Required protected operations include asset registration, ownership changes, revaluation, impairment, disposal, interorganisation transfer, historical corrections, policy changes and access to sensitive asset information.

The Assets crate defines the asset-specific operation and relevant attributes. The security infrastructure determines whether the operation is authorised.

Encryption, authentication, key management and general cryptographic mechanisms must not be independently reimplemented inside Assets.

### 20\. Scalability

The architecture must scale from one personal asset to distributed portfolios containing billions of asset records and movements, subject to available infrastructure.

Individual

Local register, household assets and offline measurement.

Small business

Inventory valuation, equipment, vehicles and depreciation.

Enterprise

Component assets, multiple measurement bases and concurrent processing.

Government

Infrastructure, heritage assets and public service potential.

International organisation

Distributed portfolios, multiple jurisdictions and federated operation.

Scalability requires cursor-based pagination, incremental calculations, bounded working memory, streaming queries, configurable batching, backpressure, cancellation, efficient indexing and partition-aware processing.

No fixed maximum number of assets, components, organisations, depreciation schedule rows or supported asset categories should be embedded in business logic.

Resource and security limits remain necessary, but they must be configurable and enforced through appropriate infrastructure.

### 21\. Historical reconstruction and auditability

Vimbai must be capable of answering what an asset was worth, which policy applied, what information was available and which financial effects were recognised at a particular historical time.

This requires both effective-time and recorded-time semantics.

For example, a machine purchased on 1 January but entered into Vimbai on 10 January has two distinct relevant dates. Historical queries must be able to distinguish the economic position from what the system knew at a given time.

Corrections must preserve original evidence, previous measurements and authoritative posting references.

Every material asset calculation must be reproducible using its recorded inputs, policy version, algorithm version and rounding convention.

### 22\. Asset intelligence without AI

The Assets domain should expose deterministic asset-specific intelligence through rules and measurements.

| Capability                 | Purpose                                               |
| -------------------------- | ----------------------------------------------------- |
| Duplicate asset detection  | Prevent accidental repeated registration              |
| Condition-based assessment | Identify potential replacement requirements           |
| Useful-life monitoring     | Identify assets requiring review                      |
| Impairment indicators      | Identify potentially impaired assets                  |
| Missing asset detection    | Identify physical verification discrepancies          |
| Valuation freshness        | Identify outdated valuation evidence                  |
| Depreciation anomalies     | Identify unexpected measurement results               |
| Reconciliation alerts      | Identify differences between asset records and ledger |
| Disposal recommendations   | Identify assets requiring authorised review           |
| Idle asset indicators      | Identify underutilised assets                         |

General reasoning, cross-domain intelligence and statistical engines should remain outside Assets.

The Assets crate provides authoritative asset facts and domain-specific rules to Vimbai Intelligence.

### 23\. Migration from existing systems

Asset migration must support imports from spreadsheets, accounting software, physical asset registers and document-derived records.

OCR and multimodal extraction should occur outside Assets. The Assets domain receives structured candidate records, validates them and prepares registration or migration operations.

Imported records must support original acquisition dates, accumulated depreciation, opening carrying amounts, existing impairment, historical revaluations, components, ownership and external references.

Migration must not automatically recreate historical ledger entries that have already been included in opening balances.

The migration process must reconcile asset totals with authorised opening ledger balances before being accepted.

### 24\. Existing file migration plan

Every existing module must be mapped into the expanded architecture.

| Existing file            | Proposed destination               |
| ------------------------ | ---------------------------------- |
| lib.rs                   | Retain as controlled public API    |
| amortization.rs          | amortization/                      |
| asset_schedule.rs        | depreciation/schedules/, queries/  |
| biological_assets.rs     | biological_assets/                 |
| depreciation.rs          | depreciation/                      |
| disposal_account.rs      | disposal/, financial_effects/      |
| disposal_groups.rs       | disposal/held_for_sale/            |
| fixed_assets.rs          | fixed_assets/, planning/           |
| fixed_assets_register.rs | register/, lifecycle/              |
| goodwill.rs              | goodwill/, shared asset impairment |
| intangible_assets.rs     | intangible_assets/                 |
| inventory.rs             | inventory/                         |
| investment_property.rs   | investment_property/               |
| lease_termination.rs     | leased_assets/termination/         |
| revaluation.rs           | revaluation/                       |
| revaluation_reserve.rs   | revaluation/reserve/               |

The migration must preserve existing behaviour where correct, correct unsafe or inaccurate behaviour, retain compatibility where necessary and avoid parallel implementations.

Rust module paths must be migrated carefully because a flat `module.rs` and a corresponding `module/mod.rs` cannot simultaneously define the same module.

### 25\. Fundamental guarantees

| Guarantee        | Assets domain requirement                                         |
| ---------------- | ----------------------------------------------------------------- |
| Atomicity        | Asset changes and financial effects cannot silently diverge       |
| Consistency      | All asset-specific invariants remain valid                        |
| Isolation        | Concurrent operations cannot corrupt asset state                  |
| Durability       | Confirmed asset operations survive failures                       |
| Immutability     | Historical evidence and confirmed financial records are preserved |
| Determinism      | Identical inputs and policies produce identical results           |
| Idempotency      | Retried operations do not duplicate effects                       |
| Traceability     | Every measurement and movement has identifiable origins           |
| Recoverability   | Interrupted processing can be safely resumed or reconciled        |
| Reproducibility  | Historical calculations can be independently reconstructed        |
| Extensibility    | New asset classes can be introduced without rewriting the core    |
| Interoperability | Canonical contracts support external systems                      |
| Sovereignty      | Self-hosted and offline operation remain supported                |

### 26\. Testing and verification

The production test suite must include unit tests, integration tests, property-based tests, regression tests, differential tests, accounting conformance tests, concurrency tests, fault-injection tests, migration tests and performance benchmarks.

Critical verification scenarios include:

### Production verification checklist

0/15

Acquisition through final disposal

Component replacement and partial derecognition

Exact depreciation and rounding reconciliation

Inventory cost-layer conservation

Goodwill impairment restrictions

Revaluation and reserve reconciliation

Historical and backdated asset reconstruction

Concurrent asset operation conflicts

Offline synchronisation and duplicate prevention

Atomic asset-to-ledger integration

Crash recovery and interrupted processing

Cross-book and cross-organisation isolation

Accounting framework conformance

Large portfolio streaming and pagination

Legacy API and data migration

Acceptance criteria tracker. No tests are marked passed because execution evidence has not been established.

### 27\. Documentation requirements

Every source file and substantive module must have an implementation contract covering its purpose, ownership, inputs, outputs, invariants, dependencies, error semantics, monetary precision, security considerations, concurrency behaviour, failure handling, performance expectations, testing requirements and readiness criteria.

Each design document must distinguish verified existing behaviour, proposed behaviour, unresolved decisions and implementation evidence.

The final repository documentation layout must be reconciled with the applicable `AGENTS.md` instructions and existing Vimbai documentation conventions before files are added.

### 28\. Implementation sequence

| Phase | Work                                                            |
| ----- | --------------------------------------------------------------- |
| 1     | Complete source and consumer inspection                         |
| 2     | Reconcile crate boundaries and existing design documents        |
| 3     | Establish canonical asset records and invariants                |
| 4     | Correct monetary precision and remove hardcoded business limits |
| 5     | Restructure existing modules with compatibility preservation    |
| 6     | Implement lifecycle and component management                    |
| 7     | Strengthen depreciation, amortisation and depletion             |
| 8     | Expand measurement, impairment and revaluation                  |
| 9     | Expand specialised asset classes                                |
| 10    | Correct inventory valuation                                     |
| 11    | Implement accounting and ledger integration                     |
| 12    | Implement continuous and historical measurement                 |
| 13    | Implement offline consistency and reconciliation                |
| 14    | Complete migration and interoperability                         |
| 15    | Verify security, resilience and concurrency                     |
| 16    | Execute conformance and scalability tests                       |
| 17    | Complete documentation and D4 readiness assessment              |

### 29\. Readiness assessment

Repository directory inspection

Complete

Manifest inspection

Complete

Complete source audit

Partial

Target architecture

Proposed

Cross-crate dependency reconciliation

Pending

Repository instruction reconciliation

Pending

Implementation

Not performed

Production verification

Not performed

D4 readiness

Not established

### 30\. Final architectural mandate

The Assets crate should become Vimbai's authoritative domain for asset lifecycle management and asset-specific financial measurement, capable of serving everything from personal possessions to national infrastructure.

It must remain independent of the internal implementations of Ledger Core, Accounting, Actuarial, Statistics, Security and other domains.

One asset identity. Multiple measurement bases. One authoritative financial ledger. Complete historical traceability. Continuous financial processing.

The proposed expansion is substantial, but it strengthens the existing `vimbai_assets` crate rather than replacing it with a separate engine.

The repository directory, manifest and selected source portions were inspected at the pinned commit. A complete source audit, cross-crate reconciliation and verification of repository documentation rules remain necessary before this design can be declared D4-ready or used as a frozen implementation specification. No repository files were modified.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 083 implementation handoff reconciliation.** Salvage or depreciation state cannot determine physical availability or retirement. See [operation contracts](../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Right-of-use asset adjustments and physical disposition must be qualified independently of liability amortization or modified lease terms. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Retain legacy salvage status in the compatibility view; new physical disposition requires independent evidence. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 114 reconciliation.** Keep procurement evidence, physical receipt, custody and commissioning separate from model calculations and posting. See [depth review](../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md).


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns cross-crate lifecycle from receipt to disposition.

# Does not own

This file does not own adjacent domain decisions or independent ledger commitment.

# Invariants

Observed pinned source `rust/crates/domains/assets/src/fixed_assets_register.rs:191` (`pub fn list_assets<G: Graph + ?Sized>(`): The fixed assets register exposes an asset listing entry point independent of later record operations.

Revision 58 source observation at 2187ba166dcc (blob e24b12584083b4209f7140c442ab1872f97010d0): The source separates the register, schedules, revaluation and disposal groups.

Proposed qualified behavior: Separate physical custody, measurement plans, recognized amounts and external proceeds with respective owner receipts; retain compatibility disposal marker without translating floor to physical disposal.

Revision 52 source observation at 2187ba166dcc (blob e24b12584083b4209f7140c442ab1872f97010d0): Assets contains compiled register, valuation, depreciation and disposal paths.

Proposed readiness behavior: Physical release and financial recognition remain separate; preserve immutable events under official Accounting interpretation.

Revision 22 source observation at 2187ba166dcc (blob e24b12584083b4209f7140c442ab1872f97010d0): The preserved design is reconciled to the register, schedule, disposal and depreciation behaviors above.

Proposed protected behavior: Assets owns identity, custody and financial-basis observations; Maintenance owns condition and work; Accounting owns financial treatment; Ledger Services verifies durable journal evidence. Accept exact and scoped inputs, distinguish projection from registered and posted state, and retain history during migration. Use separate versioned successor and policy evidence if legal scope changes.

Keep existing compatibility data and distinguish actual observations from proposed effects.

Reconciliation rule: Each asset read retains its assigned register identity and historical record edition; description and amount cannot substitute for a matching asset.

# Integration

```text
verified scope, exact values and owner evidence
   ↓
asset, maintenance or accounting owner module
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

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Protected representation: Preserve original asset/component IDs, provenance, valuation revision, custody and append-only linked financial effects.

Keep exact Money, scoped IDs and versioned receipt types.

# Testing

File-specific proposed acceptance (NotRun): Import mock list of two office chairs with identical labels and costs but distinct asset IDs; retain both individually without inferring physical retirement or revised financial effect.

Proposed acceptance IDs ASR01, ASR03, ASR09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP09, OP10, OP11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs FA01, FA04, FA05, FA06, FA17 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Preserve existing compatibility tests; new readiness cases are NotRun.


---

[Original pinned companion retained verbatim above.]
## Revision 22: operational state, carrying value and ledger effects

1. Freeze the source cut, scoped asset and component identity, exact currency
   and amount fields, effective date, custody evidence and approved basis.
   Reject unresolved ownership or conversion. Compare the register revision
   at admission, then again at the commit boundary.
2. Claims for depreciation bind (Book, component, fiscal period, method
   revision, occurrence) to one economic event identity under a durable
   uniqueness rule. A different method revision updates an unposted proposal or
   requires linked correction; it does not permit two original charges for
   the same occurrence. Persist a distinct operation key for retries. Keep
   accumulated charges and the residual constraint in exact arithmetic.
3. For monthly financial posting freeze a row manifest with stable ordering
   and individual receipts. A committed prefix remains committed after any
   later refusal. Display complete only when every eligible row has a verified
   terminal result and the total reconciles. Never move an unresolved row into
   another period without a new authorized accounting treatment.
4. For disposal freeze last verified basis and eligible consideration. Obtain
   separate physical evidence and Accounting approval; both precede a
   qualified disposal journal. Ledger Services verifies the durable receipt.
   Post any external settlement separately. In the synthetic USD25 example,
   accepting the USD25 receivable is not collecting USD25 in cash.
5. Under retry or migration, a legacy asset label, embedded journal draft or
   generated disposal identifier is not commit evidence. Compare the original
   scope and digest to owner records. Keep Unknown if the commit cannot be
   verified or disproved. Preserve legacy bytes and identities, and resume
   projection or migration work without rewriting old journals.
6. Maintenance may recommend restriction or return to service. A work order
   completing, parts being issued, and an authorized inspection passing are
   separately evidenced. Neither a repair nor its cost automatically
   capitalizes an asset, retires it, or authorizes a ledger posting.


## Revision 58: fixed-asset, maintenance and measurement qualification

Preserve all current compatibility behaviors with their original meaning. In the legacy register, arriving at salvage can store a disposed label. Protected reads do not infer a physical move, legal sale, retirement or Ledger posting from that label. Do not silently rewrite historical register or accounting entries when reading them.

### Identities and state

Use scoped AssetIdentity by tenant, Book, asset/component ID and version. Store separate custody and ownership/rights generations, fiscal/measurement versions and independent documentary evidence. AcquisitionRecord carries source acceptance, amount in exact Money with currency, recognized policy revision and both available-for-use date evidence and recorded time where known. MaintenanceReceipt links a work-order version, equipment and meter generations, qualified parts/labour events, service acceptance and constraint disposition. Never infer capitalization, continued fitness or accounting recognition from work-order status.

A MeasurementPlan freezes asset/component revision, owner accepted state, source cut, policy and method revisions, period/calendar/day count, carrying basis, salvage, rate profile, eligibility and exact approved currency. Retain an unsupported or missing input as unavailable; do not replace with numerical zero. A CalculationProjection is a pure result and cannot advance a balance. When current carrying amount is USD 600 and independently evidenced recoverable value USD 450, USD 150 is a calculation, not a recognized loss. For a policy-qualified reversal, reference the immutable permitted pre-impairment basis. A class-wide revaluation cannot publish as complete without its exact eligible-class population and cutoff.

### Commit and recovery

1. Approve fiscal measurement action under the current grant, accounting-period fence, expected asset/terms revision and typed policy; read evidence from each owner before holding a mutation lock. Set durable operation identity by tenant, Book, asset component, period, effect kind and approved revision. One issuer/owner transaction establishes the qualified intent. Ledger Services/Core preserve their financial authority and original write receipt.
2. An exact retry reads the original outcome; changed payload under same operation conflicts. A possibly committed item is Unknown until authoritative lookup. A repeated scheduler or meter reading cannot create a second intent. Source accounting no longer available does not mean an earlier effect failed or can be retried with a fresh identity.
3. Keep equipment replacement acceptance, old-component derecognition, stock issue, capital approval and posting independently evidenced. Custody move doesn't transfer title or recognized amounts. Sales proposal, physical retirement, Accounting adjustment and actual bank proceeds retain separate owner receipts. No Vimbai money movement.
4. Lease plans retain effective terms, accepted use, exact approved rate/amount, revision and closing schedule. A changed or terminated lease creates a successor effective terms revision, not an edit to closed history. An installment preview is separate from external payment and actual obligation application; only separately scoped Ledger receipt proves posting. When the USD 110 installment includes USD 100 principal and USD 10 financing cost, avoid a second expense recognition for an already accrued portion; delegate that decision to Accounting.
5. Approve changeover only after exact tag, component, custody, value basis, version and receipt mapping are reconciled, including unqualified old disposed markers. Unmapped lineage stops affected scope. Restore does not authorize writing or disclosure; recheck purpose and generation before release and include independent observed effect qualification in readiness.

Use native Safe Rust, bounded iteration and checked money/quantity math. Preserve committed history and exact date/period distinctions. The ASR cases are proposed and **NotRun**; only actual owner evidence at the specified backend/build can qualify them.


### Revision 80: Asset lifecycle and maintenance evidence separation

**Status:** planned. Preserve existing Assets public APIs and legacy histories. Introduce nested planned depreciation modules without compiling duplicate roots for flat depreciation.rs and depreciation/mod.rs; use explicit paths or one coordinated root migration retaining stable re-exports. MA80 acceptance cases remain NotRun.

1. Treat physical retirement, economic disposal/transfer, observed proceeds, recognized gain or loss and ledger commit as separate facets. A confirmed retirement without independently observed sale proof is not a sale, and absence of proceeds is not exact zero. Legacy disposed and posted labels stay readable as historical compatibility results, not as newly qualified financial evidence.
2. Map technical component replacement, authorized costs, receipt and configuration to exactly scoped Asset relationships. Keep custodian or equipment identity outside financial ownership. Run migration as staged reads and deterministic mapping then compare source and target identifiers, Book, components, exact native currency and effective cuts before activation. Suspend qualification on conflicting aliases even where amounts appear reconciled.
3. Bind proposal and operation to approved method, currency, expected revision and qualified owner receipts; resolve timeout with the same scoped operation rather than starting a second disposal. Write/apply a split only if there is one documented durability boundary or explicitly recoverable owner coordination with a typed unknown state. No emitted response alone can establish a posted journal.
4. Distinguish routine expense from candidate capitalization using authorized Accounting references and exact supporting fees and scope. A changed useful-life estimate creates a prospective schedule version; preserve historical posted amounts and exact provenance. Keep expected recoverable amount explicitly separate from confirmed proceeds and independently approved carrying amount. Test baseline compatibility first, then verify per-owner receipts and uncertain recovery on an isolated backend before accepting live qualified writes.

## Rev171: Assets file-level implementation readiness

The pinned map contains 503 Rust paths. This overlay adds 430 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](ASSETS-ACCEPTANCE-171.md) documents the qualified boundary; new acceptance is NotRun. Specialist paths remain out of this batch. No source or workflow changed.
