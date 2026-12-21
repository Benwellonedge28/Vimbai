Worked for 3m 6s

### VIMBAI — Universal Environmental and Natural Capital Infrastructure

### ENVIRONMENTAL-DESIGN.md

Comprehensive architectural and engineering specification for `rust/crates/domains/environmental/`.

The `vimbai_environmental` crate shall become Vimbai's authoritative domain for environmental resource administration, natural capital, greenhouse gas emissions, environmental obligations, carbon credits, biodiversity, resource consumption, pollution, environmental restoration, sustainability and environmental-economic information.

It shall support individuals, households, communities, businesses, farms, mining companies, manufacturers, financial institutions, governments, international organisations and environmental institutions.

Its capabilities shall extend from an individual recording household water and electricity consumption on an offline mobile device to governments maintaining national environmental-economic accounts.

Environmental shall manage environmental activities, resources, impacts, rights and obligations. It shall not duplicate Assets, Liabilities, Actuarial, Statistics, Valuation, Accounting, Risk or Ledger Core.

### 1\. Actual repository verification

I inspected the current Vimbai domain directory through the Repository Manager.

| Property                           | Specification                            |
| ---------------------------------- | ---------------------------------------- |
| Repository                         | Benwellonedge28/Vimbai                   |
| Inspected commit                   | dd02f555f4833a7bdaa0d3ec68f54573d5ffd435 |
| Domain directory entries inspected | 293                                      |
| Proposed directory                 | rust/crates/domains/environmental/       |
| Proposed package                   | vimbai_environmental                     |
| Architecture layer                 | Specialist economic domain               |
| Implementation language            | Safe Rust                                |
| Target design readiness            | D4                                       |
| Dedicated Environmental directory  | Not present at inspected commit          |

[View the verified repository snapshot](https://github.com/Benwellonedge28/Vimbai/tree/dd02f555f4833a7bdaa0d3ec68f54573d5ffd435/rust/crates/domains?utm_source=chatgpt.com).

### 1.1 Previously designed specialist domains

All eight other specialist domain design documents are now present in the repository.

| Domain        | Design document present   |
| ------------- | ------------------------- |
| Assets        | Yes                       |
| Liabilities   | Yes                       |
| Ownership     | Yes                       |
| Investment    | Yes                       |
| Treasury      | Yes                       |
| Risk          | Yes                       |
| Insurance     | Yes                       |
| Pensions      | Yes                       |
| Environmental | Proposed in this document |

Environmental is therefore the ninth and final specialist domain in the previously discussed group of nine.

This does not mean the other eight domains have been fully implemented.

### 1.2 Verified existing environmental-related components

The repository already contains environmental reporting, biological asset management, inventory valuation, provisions and compliance functionality.

```text
rust/crates/
├── common/
│   ├── actuarial/
│   │   └── ACTUARIAL-DESIGN.md
│   ├── units/
│   │   └── UNITS-DESIGN.md
│   ├── commodities/
│   ├── currency/
│   ├── financial_instruments/
│   ├── economic_events/
│   ├── contracts/
│   ├── statistics/
│   ├── valuation/
│   └── standards/
│
├── calculations/
│   ├── reporting/
│   │   └── src/
│   │       ├── esg.rs
│   │       ├── regulatory.rs
│   │       └── xbrl.rs
│   └── ifrs/
│       └── src/
│           └── provisions.rs
│
├── domains/
│   ├── accounting/
│   ├── assets/
│   │   └── src/
│   │       ├── biological_assets.rs
│   │       ├── inventory.rs
│   │       ├── fixed_assets.rs
│   │       └── intangible_assets.rs
│   ├── compliance/
│   │   └── src/
│   │       ├── regulation.rs
│   │       └── risks.rs
│   ├── costing/
│   ├── liabilities/
│   ├── ownership/
│   ├── investment/
│   ├── insurance/
│   ├── pensions/
│   ├── risk/
│   ├── treasury/
│   ├── taxation/
│   └── reporting/
│
└── kernel/
    └── ledger-core/
        └── src/
            ├── lib.rs
            ├── analytics.rs
            ├── double_entry.rs
            ├── hash_chain.rs
            └── reversal.rs
```

All fifteen previously discussed common foundation design documents are present in the inspected common directory.

### 1.3 Actual source-code findings

### A. Existing ESG reporting

Source: [calculations/reporting/src/esg.rs](https://github.com/Benwellonedge28/Vimbai/blob/dd02f555f4833a7bdaa0d3ec68f54573d5ffd435/rust/crates/calculations/reporting/src/esg.rs?utm_source=chatgpt.com).

The existing implementation evaluates environmental, social and governance metrics against targets.

The inspected code reveals several important limitations.

| Existing behaviour                                   | Required correction                                    |
| ---------------------------------------------------- | ------------------------------------------------------ |
| Every environmental metric assumes lower is better   | Direction must depend on the metric                    |
| Missing environmental target defaults to infinity    | Return an explicit unassessed status                   |
| Missing metric value defaults to zero                | Distinguish missing information from observed zero     |
| Metrics receive equal weight by count                | Use explicit, versioned scoring methodologies          |
| Quantities represented using f64                     | Introduce dimension-aware precision contracts          |
| Fixed rating-agency comparisons documented in source | Remove fabricated ratings from authoritative reporting |

For example, lower greenhouse gas emissions may be desirable, but higher renewable energy generation, forest restoration and water recycling may be desirable.

Environmental metrics cannot share one universal evaluation direction.

### B. Biological assets

Source: [domains/assets/src/biological_assets.rs](https://github.com/Benwellonedge28/Vimbai/blob/dd02f555f4833a7bdaa0d3ec68f54573d5ffd435/rust/crates/domains/assets/src/biological_assets.rs?utm_source=chatgpt.com).

The existing implementation supports biological assets, agricultural produce, biological transformation and fair value calculations.

Its source documentation identifies preserved behaviours including fixed market prices, a flat 5% cost-to-sell assumption, fixed physical transformation prices and a disclosure template assigning every asset to fair value Level 3.

These behaviours require reconciliation with Market Data, Valuation and Accounting.

Environmental shall provide ecological and physical information about biological resources. It shall not implement another biological asset accounting engine.

### C. Environmental provisions

Source: [calculations/ifrs/src/provisions.rs](https://github.com/Benwellonedge28/Vimbai/blob/dd02f555f4833a7bdaa0d3ec68f54573d5ffd435/rust/crates/calculations/ifrs/src/provisions.rs?utm_source=chatgpt.com).

The inspected implementation defaults missing probability information to `true` and missing monetary values to zero.

For environmental obligations such as mine rehabilitation, decommissioning and pollution remediation, such defaults may produce materially incorrect results.

Environmental shall supply evidence of the obligation, restoration requirements, expected timing, uncertainty and estimated physical work.

Actuarial, Statistics and Valuation may supply applicable mathematical estimates. Accounting shall determine recognition.

### D. Inventory and physical quantities

Source: [domains/assets/src/inventory.rs](https://github.com/Benwellonedge28/Vimbai/blob/dd02f555f4833a7bdaa0d3ec68f54573d5ffd435/rust/crates/domains/assets/src/inventory.rs?utm_source=chatgpt.com).

The existing inventory implementation uses floating-point quantities and monetary values.

Environmental resource accounting requires explicit measurement dimensions, units, conversion factors and measurement uncertainty.

Physical quantities must not be represented as monetary amounts simply because an exact monetary type is available.

### E. Actuarial boundary

The actual [ACTUARIAL-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/dd02f555f4833a7bdaa0d3ec68f54573d5ffd435/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md?utm_source=chatgpt.com) is present.

Its stated responsibility is actuarial mathematics, uncertain future obligations, demographic models and insurance-related mathematics.

Environmental shall consume applicable actuarial capabilities without reproducing them.

### F. Ledger Core boundary

The inspected Ledger Core public module definitions establish responsibility for double-entry validation, financial hash chains and journal reversal validation.

Environmental shall not implement a separate financial ledger, carbon-related double-entry engine or independent monetary posting mechanism.

### 2\. Fundamental architectural mandate

The Environmental crate shall be:

| Characteristic            | Requirement                                                             |
| ------------------------- | ----------------------------------------------------------------------- |
| Universal                 | Support environmental activities worldwide                              |
| Extensible                | Add resources, pollutants and methodologies without rewriting the crate |
| Offline-first             | Operate without compulsory external connectivity                        |
| Sovereign                 | Support independent self-hosting                                        |
| Deterministic             | Reproduce calculations from identical versioned inputs                  |
| Historically reproducible | Preserve previous observations and methodologies                        |
| Scientifically traceable  | Identify sources, assumptions and uncertainty                           |
| Financially correct       | Use authoritative monetary representations                              |
| Dimension-aware           | Preserve physical measurement dimensions                                |
| Secure                    | Integrate with zero-trust security                                      |
| Resilient                 | Isolate failures between organisations and workloads                    |
| Scalable                  | Support households through national environmental accounts              |
| Interoperable             | Support international data exchange                                     |
| Maintainable              | Explicit file and module responsibilities                               |
| Independently verifiable  | Reconstruct calculations and reported claims                            |
| Resource-aware            | Adapt execution to available hardware                                   |
| Safe                      | Implement using Safe Rust                                               |

There shall be no arbitrary hardcoded limits on environmental resources, facilities, emissions sources, pollutants, geographical regions, reporting periods, projects or environmental observations.

Execution limits shall instead be configurable, resource-aware and explicitly enforced.

### 3\. Universal environmental coverage

| Environmental category    | Required capabilities                                             |
| ------------------------- | ----------------------------------------------------------------- |
| Climate                   | Greenhouse gases, climate impacts and transition activities       |
| Atmosphere                | Air quality and atmospheric pollution                             |
| Water                     | Withdrawal, consumption, discharge, recycling and water resources |
| Energy                    | Generation, consumption, efficiency and renewable energy          |
| Land                      | Land use, land degradation and restoration                        |
| Soil                      | Soil condition, contamination, erosion and fertility              |
| Forests                   | Forest resources, deforestation and reforestation                 |
| Oceans                    | Marine resources, coastal ecosystems and marine pollution         |
| Biodiversity              | Species, habitats and ecosystem condition                         |
| Agriculture               | Environmental impacts of farming and livestock                    |
| Mining                    | Extraction, tailings, resource depletion and rehabilitation       |
| Minerals                  | Natural resource stocks and extraction movements                  |
| Waste                     | Generation, collection, treatment, recycling and disposal         |
| Materials                 | Material flows, resource efficiency and circular economy          |
| Carbon markets            | Carbon credits, allowances and retirement claims                  |
| Environmental rights      | Permits, quotas, licences and resource-use rights                 |
| Environmental obligations | Restoration, remediation and decommissioning                      |
| Natural capital           | Environmental stocks, flows and ecosystem services                |
| Sustainability            | Environmental targets, indicators and performance                 |
| Environmental economics   | Physical and monetary environmental-economic information          |
| Environmental projects    | Conservation, restoration and pollution reduction                 |
| Environmental incidents   | Spills, contamination and ecological damage                       |
| Supply chains             | Product and value-chain environmental impacts                     |
| Public sector             | National and regional environmental-economic accounts             |
| Custom resources          | Extensible environmental classifications and methodologies        |

Environmental shall support both commercially owned resources and environmental resources that have no identifiable private owner or market price.

An ecosystem's environmental significance must not depend on whether it has been recognised as a financial asset.

### 4\. Proposed comprehensive directory structure

All files in the following target tree are proposed unless explicitly identified earlier as existing.

### 4.1 Crate root

```text
rust/crates/domains/environmental/
├── Cargo.toml
├── README.md
├── ENVIRONMENTAL-DESIGN.md
├── CHANGELOG.md
├── SECURITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── CONFORMANCE.md
├── src/
├── schemas/
├── contracts/
├── data/
├── docs/
├── examples/
├── tests/
└── benches/
```

### 4.2 Main source directories

```text
src/
├── lib.rs
├── error.rs
├── types.rs
├── configuration.rs
├── capabilities.rs
├── version.rs
│
├── foundation/
├── boundaries/
├── geography/
├── resources/
├── observations/
├── measurement/
├── methodologies/
├── emissions/
├── emission_factors/
├── carbon/
├── carbon_markets/
├── energy/
├── water/
├── air/
├── land/
├── soil/
├── forests/
├── oceans/
├── biodiversity/
├── ecosystems/
├── agriculture/
├── mining/
├── waste/
├── materials/
├── circular_economy/
├── pollution/
├── natural_capital/
├── ecosystem_services/
├── environmental_rights/
├── environmental_obligations/
├── restoration/
├── conservation/
├── projects/
├── incidents/
├── supply_chain/
├── lifecycle_assessment/
├── climate/
├── sustainability/
├── targets/
├── environmental_economics/
├── public_sector/
├── international/
├── compliance/
├── reporting/
├── reconciliation/
├── economic_events/
├── accounting_integration/
├── actuarial_integration/
├── statistics_integration/
├── valuation_integration/
├── assets_integration/
├── liabilities_integration/
├── ownership_integration/
├── investment_integration/
├── treasury_integration/
├── insurance_integration/
├── pensions_integration/
├── risk_integration/
├── taxation_integration/
├── costing_integration/
├── evidence/
├── assurance/
├── workflows/
├── security_integration/
├── privacy/
├── persistence/
├── concurrency/
├── offline/
├── synchronisation/
├── recovery/
├── interoperability/
├── migration/
├── compatibility/
├── validation/
├── diagnostics/
└── verification/
```

### 5\. Foundation infrastructure

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── context.rs
├── scope.rs
├── classification.rs
├── effective_dates.rs
├── versioning.rs
├── quantities.rs
├── precision.rs
├── uncertainty.rs
├── provenance.rs
├── lifecycle.rs
├── invariants.rs
├── result.rs
└── extensions.rs
```

Environmental-specific identities shall include:

```rust
pub struct EnvironmentalResourceId(/* canonical ID */);
pub struct EnvironmentalObservationId(/* canonical ID */);
pub struct EmissionSourceId(/* canonical ID */);
pub struct EmissionFactorId(/* canonical ID */);
pub struct EnvironmentalProjectId(/* canonical ID */);
pub struct EnvironmentalRightId(/* canonical ID */);
pub struct EnvironmentalObligationId(/* canonical ID */);
pub struct EnvironmentalMethodologyId(/* canonical ID */);
```

The underlying identifier implementation must reuse Vimbai's authoritative common infrastructure.

The domain shall not create its own universal identifier system, decimal arithmetic library, measurement unit registry or time representation.

### 6\. Environmental boundaries

```text
src/boundaries/
├── mod.rs
├── boundary.rs
├── boundary_version.rs
├── organisational_boundary.rs
├── operational_boundary.rs
├── geographical_boundary.rs
├── reporting_boundary.rs
├── product_boundary.rs
├── value_chain_boundary.rs
├── temporal_boundary.rs
├── facility_boundary.rs
├── equity_share.rs
├── financial_control.rs
├── operational_control.rs
├── consolidation.rs
├── exclusions.rs
├── boundary_changes.rs
└── historical_reconstruction.rs
```

Environmental reporting must identify what is included and excluded.

For example, an organisation may own several factories, lease warehouses, outsource transport and hold minority interests in other businesses.

Environmental boundaries shall support different consolidation methodologies without assuming that every financial consolidation boundary is automatically an environmental reporting boundary.

Boundary changes shall be versioned and historical reports must remain reproducible.

### 7\. Geographical environmental information

```text
src/geography/
├── mod.rs
├── location_reference.rs
├── site.rs
├── facility.rs
├── region.rs
├── watershed.rs
├── ecosystem_region.rs
├── protected_area.rs
├── administrative_area.rs
├── spatial_boundary.rs
├── coordinate_reference.rs
├── spatial_observation.rs
├── spatial_aggregation.rs
├── spatial_overlap.rs
├── location_uncertainty.rs
└── geospatial_provider.rs
```

The domain shall support environmental information associated with geographical points, areas, facilities, rivers, forests, farms, mines and ecosystems.

It shall reference authoritative Jurisdiction and geospatial capabilities.

It shall not implement an entire general-purpose geographical information system or duplicate global country and territory registries.

Sensitive locations, such as endangered species habitats, may require restricted disclosure.

### 8\. Environmental resources

```text
src/resources/
├── mod.rs
├── resource.rs
├── resource_definition.rs
├── resource_classification.rs
├── resource_registry.rs
├── resource_stock.rs
├── resource_flow.rs
├── resource_condition.rs
├── resource_quality.rs
├── resource_availability.rs
├── resource_access.rs
├── resource_use.rs
├── resource_transformation.rs
├── resource_depletion.rs
├── resource_regeneration.rs
├── resource_discovery.rs
├── resource_loss.rs
│
├── types/
│   ├── mod.rs
│   ├── renewable.rs
│   ├── non_renewable.rs
│   ├── biological.rs
│   ├── mineral.rs
│   ├── water.rs
│   ├── land.rs
│   ├── atmospheric.rs
│   ├── ecosystem.rs
│   └── custom.rs
│
└── history/
    ├── mod.rs
    ├── stock_movements.rs
    ├── condition_changes.rs
    ├── snapshots.rs
    └── reconstruction.rs
```

Environmental shall maintain physical and ecological resource information.

Assets shall maintain applicable economic asset records.

Commodities shall define commodity identities and classifications.

Ownership shall manage ownership interests.

These records shall reference one another rather than create competing representations of the same underlying resource.

### 9\. Environmental observations

```text
src/observations/
├── mod.rs
├── observation.rs
├── observation_type.rs
├── observation_source.rs
├── observation_period.rs
├── observation_status.rs
├── observation_revision.rs
├── observed_value.rs
├── estimated_value.rs
├── modelled_value.rs
├── missing_value.rs
├── detection_limit.rs
├── observation_quality.rs
├── observation_uncertainty.rs
├── observation_validation.rs
│
├── sources/
│   ├── mod.rs
│   ├── manual.rs
│   ├── meter.rs
│   ├── sensor.rs
│   ├── laboratory.rs
│   ├── satellite.rs
│   ├── survey.rs
│   ├── invoice.rs
│   ├── supplier.rs
│   ├── government.rs
│   └── external_provider.rs
│
└── history/
    ├── mod.rs
    ├── revisions.rs
    ├── corrections.rs
    ├── supersession.rs
    └── reconstruction.rs
```

An environmental observation must distinguish:

| Status                | Meaning                                           |
| --------------------- | ------------------------------------------------- |
| Measured              | Directly observed through an appropriate method   |
| Estimated             | Derived from assumptions or proxy data            |
| Modelled              | Produced by a declared scientific model           |
| Reported              | Supplied by another organisation                  |
| Verified              | Independently checked under a declared procedure  |
| Missing               | Required information is unavailable               |
| Below detection limit | Measurement could not reliably quantify the value |
| Not applicable        | Metric does not apply                             |
| Disputed              | Observation is under review                       |
| Superseded            | Replaced by a later revision                      |

A missing measurement shall never silently become zero.

A measurement below a detection limit shall not automatically be interpreted as the complete absence of a pollutant.

### 10\. Environmental measurement

```text
src/measurement/
├── mod.rs
├── measurement_context.rs
├── measurement_method.rs
├── measurement_result.rs
├── measurement_unit_reference.rs
├── measurement_dimension.rs
├── instrument_reference.rs
├── calibration_reference.rs
├── sampling_reference.rs
├── detection_threshold.rs
├── measurement_quality.rs
├── measurement_uncertainty.rs
├── measurement_precision.rs
├── conversion_request.rs
├── aggregation.rs
├── normalisation.rs
├── allocation.rs
└── measurement_evidence.rs
```

Environmental shall consume the common Units infrastructure.

Examples of supported quantities include:

| Quantity            | Example units                  |
| ------------------- | ------------------------------ |
| Greenhouse gases    | kg CO₂, tonnes CH₄             |
| Climate impact      | kg CO₂e, tonnes CO₂e           |
| Water               | Litres, cubic metres           |
| Energy              | Joules, kWh, MWh               |
| Land                | Square metres, hectares        |
| Waste               | Kilograms, tonnes              |
| Air concentration   | µg/m³, ppm                     |
| Biodiversity        | Species counts, habitat extent |
| Mineral resources   | Tonnes, cubic metres           |
| Material intensity  | kg per unit of production      |
| Emissions intensity | kg CO₂e per kWh                |

CO₂-equivalent calculations require a specified global warming potential methodology. They are not ordinary unit conversions.

Money, physical quantities, probabilities and ecological indices shall remain distinct types.

### 11\. Environmental methodologies

```text
src/methodologies/
├── mod.rs
├── methodology.rs
├── methodology_id.rs
├── methodology_version.rs
├── methodology_registry.rs
├── applicability.rs
├── calculation_contract.rs
├── input_requirements.rs
├── parameter_reference.rs
├── assumption_reference.rs
├── methodology_selection.rs
├── methodology_comparison.rs
├── methodology_validation.rs
├── uncertainty_requirements.rs
├── methodology_approval.rs
├── methodology_revision.rs
└── historical_methodology.rs
```

Every environmental calculation must identify the methodology used.

A new methodology shall not silently alter previously issued environmental reports.

The domain shall support restated reports when a methodology changes, while retaining the original published result and explaining the differences.

Standards shall own general standards metadata. Environmental shall own the environmental application of those methodologies.

### 12\. Greenhouse gas emissions

```text
src/emissions/
├── mod.rs
├── emission.rs
├── emission_source.rs
├── emission_activity.rs
├── emission_inventory.rs
├── emission_boundary.rs
├── emission_calculation.rs
├── emission_aggregation.rs
├── emission_intensity.rs
├── emission_uncertainty.rs
│
├── gases/
│   ├── mod.rs
│   ├── gas_reference.rs
│   ├── carbon_dioxide.rs
│   ├── methane.rs
│   ├── nitrous_oxide.rs
│   ├── fluorinated_gases.rs
│   ├── gas_mixtures.rs
│   └── custom_gas.rs
│
├── scope_1/
│   ├── mod.rs
│   ├── stationary_combustion.rs
│   ├── mobile_combustion.rs
│   ├── process_emissions.rs
│   ├── fugitive_emissions.rs
│   └── direct_emissions.rs
│
├── scope_2/
│   ├── mod.rs
│   ├── purchased_electricity.rs
│   ├── purchased_heat.rs
│   ├── purchased_steam.rs
│   ├── purchased_cooling.rs
│   ├── location_based.rs
│   ├── market_based.rs
│   ├── residual_mix.rs
│   └── contractual_instruments.rs
│
├── scope_3/
│   ├── mod.rs
│   ├── purchased_goods_services.rs
│   ├── capital_goods.rs
│   ├── fuel_energy_activities.rs
│   ├── upstream_transport.rs
│   ├── operational_waste.rs
│   ├── business_travel.rs
│   ├── employee_commuting.rs
│   ├── upstream_leased_assets.rs
│   ├── downstream_transport.rs
│   ├── processing_sold_products.rs
│   ├── use_sold_products.rs
│   ├── end_of_life_products.rs
│   ├── downstream_leased_assets.rs
│   ├── franchises.rs
│   └── investments.rs
│
├── calculation/
│   ├── mod.rs
│   ├── activity_based.rs
│   ├── direct_measurement.rs
│   ├── spend_based.rs
│   ├── supplier_specific.rs
│   ├── hybrid.rs
│   ├── mass_balance.rs
│   ├── global_warming_potential.rs
│   ├── allocation.rs
│   └── uncertainty_propagation.rs
│
└── inventory/
    ├── mod.rs
    ├── inventory_period.rs
    ├── inventory_snapshot.rs
    ├── base_year.rs
    ├── base_year_recalculation.rs
    ├── completeness.rs
    ├── exclusions.rs
    ├── double_counting.rs
    └── reconciliation.rs
```

The scope classifications shall support the GHG Protocol and applicable alternative reporting frameworks.

They shall not become the only environmental classification system Vimbai supports.

### 12.1 Emissions calculation

A simplified activity-based calculation is:

E=A\\times EF

Where:

* is the resulting emission quantity.

* is the measured or estimated activity.

* is the applicable emission factor.

For multiple greenhouse gases:

CO_2e=\\sum_i m_i\\times GWP_i

The global warming potential values must identify their scientific source, assessment version and time horizon.

Factors shall never be silently selected solely because they are available.

### 12.2 Illustrative environmental inventory

### Example annual greenhouse gas inventory

Synthetic organisation · tonnes CO₂e

### 12,500 tCO₂e

Scope 1 — direct emissions

2,500

Scope 2 — purchased energy

2,000

Scope 3 — value chain

8,000

Gross emissions before separately reported removals or carbon credit claims.

Purchased carbon credits must not automatically reduce the organisation's reported gross physical emissions.

### 13\. Emission factor infrastructure

```text
src/emission_factors/
├── mod.rs
├── factor.rs
├── factor_id.rs
├── factor_version.rs
├── factor_registry.rs
├── factor_source.rs
├── factor_unit.rs
├── factor_geography.rs
├── factor_period.rs
├── factor_uncertainty.rs
├── factor_quality.rs
├── factor_selection.rs
├── factor_precedence.rs
├── factor_compatibility.rs
├── factor_override.rs
│
├── categories/
│   ├── mod.rs
│   ├── fuel.rs
│   ├── electricity.rs
│   ├── transportation.rs
│   ├── agriculture.rs
│   ├── industrial_process.rs
│   ├── refrigerants.rs
│   ├── waste.rs
│   ├── materials.rs
│   ├── land_use.rs
│   └── custom.rs
│
└── updates/
    ├── mod.rs
    ├── import.rs
    ├── validation.rs
    ├── reconciliation.rs
    ├── snapshot.rs
    └── activation.rs
```

An emission factor shall include its source, applicable activity, geographical coverage, measurement units, validity period, methodology and uncertainty.

Authoritative sources may include IPCC guidance, national environmental authorities, electricity grid operators and verified supplier-specific information.

Licensed datasets must be distributed only under applicable permissions.

### 14\. Carbon stocks, removals and sequestration

```text
src/carbon/
├── mod.rs
├── carbon_stock.rs
├── carbon_flow.rs
├── carbon_pool.rs
├── carbon_balance.rs
├── carbon_baseline.rs
├── carbon_removal.rs
├── carbon_release.rs
├── sequestration.rs
├── storage_duration.rs
├── permanence.rs
├── reversal.rs
├── leakage.rs
├── additionality.rs
├── avoided_emissions.rs
├── biogenic_carbon.rs
├── fossil_carbon.rs
│
├── pools/
│   ├── mod.rs
│   ├── above_ground_biomass.rs
│   ├── below_ground_biomass.rs
│   ├── dead_organic_matter.rs
│   ├── soil_carbon.rs
│   ├── harvested_wood.rs
│   ├── geological_storage.rs
│   └── custom_pool.rs
│
└── monitoring/
    ├── mod.rs
    ├── stock_measurement.rs
    ├── removal_measurement.rs
    ├── reversal_monitoring.rs
    ├── permanence_monitoring.rs
    └── verification_reference.rs
```

Carbon removals, avoided emissions and reductions are distinct concepts.

Vimbai shall not treat them as interchangeable or automatically claim that an environmental project has generated a certified carbon credit.

### 15\. Carbon markets and environmental instruments

```text
src/carbon_markets/
├── mod.rs
├── market_reference.rs
├── registry_reference.rs
├── programme_reference.rs
├── instrument_reference.rs
├── carbon_credit.rs
├── emission_allowance.rs
├── compliance_unit.rs
├── voluntary_unit.rs
├── renewable_certificate.rs
├── vintage.rs
├── serial_number.rs
├── batch.rs
├── quantity.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── issuance.rs
│   ├── acquisition.rs
│   ├── allocation.rs
│   ├── holding.rs
│   ├── transfer.rs
│   ├── surrender.rs
│   ├── retirement.rs
│   ├── cancellation.rs
│   ├── expiry.rs
│   ├── invalidation.rs
│   └── reversal.rs
│
├── integrity/
│   ├── mod.rs
│   ├── serial_uniqueness.rs
│   ├── batch_overlap.rs
│   ├── double_issuance.rs
│   ├── double_use.rs
│   ├── double_claiming.rs
│   ├── retirement_evidence.rs
│   ├── corresponding_adjustment.rs
│   └── registry_reconciliation.rs
│
└── claims/
    ├── mod.rs
    ├── claim.rs
    ├── claim_type.rs
    ├── claim_boundary.rs
    ├── claim_eligibility.rs
    ├── claim_evidence.rs
    ├── claim_validation.rs
    └── claim_withdrawal.rs
```

The domain shall distinguish:

| Instrument                   | Meaning                                                                 |
| ---------------------------- | ----------------------------------------------------------------------- |
| Carbon credit                | A unit representing a quantified reduction or removal under a programme |
| Emission allowance           | A unit permitting emissions under an applicable regulatory system       |
| Renewable energy certificate | An instrument representing specified renewable energy attributes        |
| Biodiversity credit          | A programme-defined biodiversity outcome unit                           |
| Water entitlement            | A right to access or use water under applicable conditions              |
| Environmental offset         | An instrument or activity intended to compensate for specified impacts  |

These instruments may have different legal, financial and accounting characteristics.

Financial Instruments shall provide applicable instrument definitions. Investment and Assets shall manage applicable holdings. Ownership shall manage legal interests.

Environmental shall manage environmental validity, use restrictions, claims and lifecycle semantics.

Vimbai must not claim that a credit has been externally issued, transferred or retired without authoritative registry evidence.

### 16\. Energy infrastructure

```text
src/energy/
├── mod.rs
├── energy_source.rs
├── energy_resource.rs
├── energy_carrier.rs
├── energy_generation.rs
├── energy_consumption.rs
├── energy_purchase.rs
├── energy_export.rs
├── energy_storage.rs
├── energy_losses.rs
├── energy_balance.rs
├── energy_intensity.rs
├── energy_efficiency.rs
│
├── renewable/
│   ├── mod.rs
│   ├── solar.rs
│   ├── wind.rs
│   ├── hydro.rs
│   ├── geothermal.rs
│   ├── biomass.rs
│   ├── tidal.rs
│   └── custom.rs
│
├── non_renewable/
│   ├── mod.rs
│   ├── coal.rs
│   ├── petroleum.rs
│   ├── natural_gas.rs
│   ├── nuclear.rs
│   └── custom.rs
│
└── monitoring/
    ├── mod.rs
    ├── meter_reference.rs
    ├── meter_reading.rs
    ├── generation_profile.rs
    ├── consumption_profile.rs
    ├── renewable_share.rs
    └── reconciliation.rs
```

This module shall support anything from household solar generation to national electricity consumption reporting.

Energy generation and consumption shall be recorded independently of financial cost.

Costing and Accounting shall determine the relevant financial consequences.

### 17\. Water resources

```text
src/water/
├── mod.rs
├── water_resource.rs
├── water_source.rs
├── water_stock.rs
├── water_withdrawal.rs
├── water_consumption.rs
├── water_discharge.rs
├── water_recycling.rs
├── water_reuse.rs
├── water_storage.rs
├── water_losses.rs
├── water_balance.rs
├── water_intensity.rs
├── water_quality.rs
│
├── sources/
│   ├── mod.rs
│   ├── surface_water.rs
│   ├── groundwater.rs
│   ├── rainwater.rs
│   ├── seawater.rs
│   ├── municipal_water.rs
│   └── reclaimed_water.rs
│
├── quality/
│   ├── mod.rs
│   ├── chemical_quality.rs
│   ├── biological_quality.rs
│   ├── physical_quality.rs
│   ├── contamination.rs
│   ├── salinity.rs
│   └── quality_threshold.rs
│
└── management/
    ├── mod.rs
    ├── watershed_reference.rs
    ├── water_stress.rs
    ├── withdrawal_permit.rs
    ├── discharge_permit.rs
    ├── treatment.rs
    ├── conservation.rs
    └── reconciliation.rs
```

Water withdrawal, water consumption and water discharge must remain distinct.

Water balance calculations must account for relevant changes in storage and boundary conditions.

### 18\. Air quality and atmospheric pollution

```text
src/air/
├── mod.rs
├── air_quality.rs
├── atmospheric_observation.rs
├── pollutant_reference.rs
├── emission_concentration.rs
├── ambient_concentration.rs
├── exposure_reference.rs
├── monitoring_station.rs
├── averaging_period.rs
├── threshold_reference.rs
│
├── pollutants/
│   ├── mod.rs
│   ├── particulate_matter.rs
│   ├── nitrogen_oxides.rs
│   ├── sulfur_oxides.rs
│   ├── carbon_monoxide.rs
│   ├── ozone.rs
│   ├── volatile_organic_compounds.rs
│   ├── hazardous_air_pollutants.rs
│   └── custom.rs
│
└── assessment/
    ├── mod.rs
    ├── air_quality_index.rs
    ├── exceedance.rs
    ├── trend.rs
    ├── dispersion_model_reference.rs
    └── evidence.rs
```

Air quality indices and thresholds must identify the applicable jurisdiction, methodology and averaging period.

The domain shall not assume that every country uses the same air quality index.

### 19\. Land resources

```text
src/land/
├── mod.rs
├── land_resource.rs
├── land_parcel_reference.rs
├── land_extent.rs
├── land_cover.rs
├── land_use.rs
├── land_use_change.rs
├── land_conversion.rs
├── land_degradation.rs
├── land_restoration.rs
├── land_condition.rs
├── land_productivity.rs
├── desertification.rs
├── protected_land.rs
├── land_occupation.rs
├── land_transformation.rs
└── historical_extent.rs
```

Land ownership shall remain with Ownership.

Financial land asset management shall remain with Assets.

Environmental shall manage ecological condition, land use, transformation and environmental consequences.

### 20\. Soil infrastructure

```text
src/soil/
├── mod.rs
├── soil_resource.rs
├── soil_classification.rs
├── soil_profile.rs
├── soil_condition.rs
├── soil_fertility.rs
├── soil_moisture.rs
├── soil_organic_carbon.rs
├── soil_erosion.rs
├── soil_compaction.rs
├── soil_salinity.rs
├── soil_acidity.rs
├── soil_contamination.rs
├── nutrient_balance.rs
├── soil_degradation.rs
├── soil_restoration.rs
└── monitoring.rs
```

Soil measurements shall preserve sampling depth, location, method, time and measurement uncertainty.

Measurements from incompatible soil depths must not be directly aggregated without an appropriate methodology.

### 21\. Forest resources

```text
src/forests/
├── mod.rs
├── forest_resource.rs
├── forest_classification.rs
├── forest_extent.rs
├── forest_condition.rs
├── forest_inventory.rs
├── tree_population.rs
├── biomass.rs
├── timber_resource_reference.rs
├── forest_growth.rs
├── forest_harvest.rs
├── deforestation.rs
├── degradation.rs
├── afforestation.rs
├── reforestation.rs
├── natural_regeneration.rs
├── forest_fire.rs
├── carbon_stock_reference.rs
├── protected_forest.rs
├── forest_restoration.rs
└── sustainable_management.rs
```

Environmental shall distinguish commercial timber stocks, forest ecosystems, carbon stocks and legally owned forestry assets.

These concepts may overlap physically but must not be counted as independent financial assets without applicable accounting justification.

### 22\. Oceans and marine resources

```text
src/oceans/
├── mod.rs
├── marine_resource.rs
├── marine_region.rs
├── coastal_region.rs
├── marine_ecosystem.rs
├── marine_condition.rs
├── ocean_quality.rs
├── marine_pollution.rs
├── plastic_pollution.rs
├── ocean_acidification.rs
├── coastal_erosion.rs
├── fisheries_resource.rs
├── fish_stock.rs
├── fish_harvest.rs
├── marine_biodiversity.rs
├── marine_protected_area.rs
├── blue_carbon.rs
├── mangrove.rs
├── seagrass.rs
├── coral_reef.rs
└── marine_restoration.rs
```

Marine resource observations shall support territorial waters, shared resources and international waters.

Jurisdiction shall provide applicable geographical and legal jurisdiction references.

### 23\. Biodiversity

```text
src/biodiversity/
├── mod.rs
├── biodiversity_resource.rs
├── biodiversity_observation.rs
├── biodiversity_baseline.rs
├── biodiversity_indicator.rs
├── biodiversity_condition.rs
│
├── species/
│   ├── mod.rs
│   ├── species_reference.rs
│   ├── taxonomy_reference.rs
│   ├── population.rs
│   ├── abundance.rs
│   ├── distribution.rs
│   ├── conservation_status.rs
│   ├── threatened_species.rs
│   ├── invasive_species.rs
│   └── population_trend.rs
│
├── habitats/
│   ├── mod.rs
│   ├── habitat.rs
│   ├── habitat_extent.rs
│   ├── habitat_condition.rs
│   ├── fragmentation.rs
│   ├── connectivity.rs
│   ├── habitat_loss.rs
│   └── habitat_restoration.rs
│
└── assessment/
    ├── mod.rs
    ├── species_richness.rs
    ├── diversity_index.rs
    ├── ecological_integrity.rs
    ├── impact_assessment.rs
    ├── dependency_assessment.rs
    ├── biodiversity_gain.rs
    ├── biodiversity_loss.rs
    └── methodology_reference.rs
```

Biodiversity calculations shall identify their ecological context.

An increase in the number of invasive species, for example, must not automatically be interpreted as an improvement in ecosystem health.

Statistical diversity calculations shall consume the Statistics foundation where applicable.

### 24\. Ecosystems

```text
src/ecosystems/
├── mod.rs
├── ecosystem.rs
├── ecosystem_type.rs
├── ecosystem_extent.rs
├── ecosystem_condition.rs
├── ecosystem_boundary.rs
├── ecosystem_integrity.rs
├── ecosystem_function.rs
├── ecosystem_capacity.rs
├── ecosystem_connectivity.rs
├── ecosystem_resilience.rs
├── ecosystem_degradation.rs
├── ecosystem_conversion.rs
├── ecosystem_recovery.rs
├── ecosystem_reference_condition.rs
├── ecosystem_monitoring.rs
└── historical_ecosystem.rs
```

Ecosystem condition shall remain distinguishable from ecosystem extent.

A forest may retain the same geographical area while suffering significant ecological degradation.

Environmental reporting must be capable of representing both changes independently.

### 25\. Agricultural environmental management

```text
src/agriculture/
├── mod.rs
├── agricultural_activity.rs
├── farm_reference.rs
├── crop_reference.rs
├── livestock_reference.rs
├── agricultural_land_use.rs
├── irrigation.rs
├── fertiliser_use.rs
├── pesticide_use.rs
├── nutrient_management.rs
├── manure_management.rs
├── enteric_emissions.rs
├── agricultural_soil_emissions.rs
├── agricultural_energy.rs
├── agricultural_water.rs
├── crop_residue.rs
├── sustainable_agriculture.rs
├── regenerative_agriculture.rs
└── environmental_performance.rs
```

Assets shall continue to own biological asset financial management.

Environmental shall own environmental information about agricultural activities, including soil health, water consumption, emissions and ecological impacts.

### 26\. Mining and extractive industries

```text
src/mining/
├── mod.rs
├── mining_site_reference.rs
├── mineral_resource_reference.rs
├── extraction_activity.rs
├── extraction_quantity.rs
├── resource_depletion.rs
├── overburden.rs
├── waste_rock.rs
├── tailings.rs
├── mine_water.rs
├── acid_mine_drainage.rs
├── dust_emissions.rs
├── mining_energy.rs
├── land_disturbance.rs
├── subsidence.rs
├── contamination.rs
│
├── closure/
│   ├── mod.rs
│   ├── closure_plan.rs
│   ├── closure_requirement.rs
│   ├── rehabilitation_plan.rs
│   ├── restoration_schedule.rs
│   ├── post_closure_monitoring.rs
│   ├── financial_assurance_reference.rs
│   └── closure_evidence.rs
│
└── assessment/
    ├── mod.rs
    ├── environmental_impact.rs
    ├── rehabilitation_progress.rs
    ├── residual_impact.rs
    └── compliance_reference.rs
```

The domain shall support environmental management throughout exploration, extraction, processing, closure and post-closure monitoring.

Mineral reserve classification, commodity identity, financial depletion and asset valuation shall remain with their applicable authoritative components.

### 27\. Waste management

```text
src/waste/
├── mod.rs
├── waste.rs
├── waste_classification.rs
├── waste_source.rs
├── waste_generation.rs
├── waste_collection.rs
├── waste_transport.rs
├── waste_storage.rs
├── waste_transfer.rs
├── waste_treatment.rs
├── waste_disposal.rs
├── waste_recovery.rs
├── waste_balance.rs
│
├── categories/
│   ├── mod.rs
│   ├── municipal.rs
│   ├── industrial.rs
│   ├── hazardous.rs
│   ├── medical.rs
│   ├── electronic.rs
│   ├── radioactive.rs
│   ├── construction.rs
│   ├── agricultural.rs
│   ├── food.rs
│   └── custom.rs
│
├── treatment/
│   ├── mod.rs
│   ├── recycling.rs
│   ├── composting.rs
│   ├── anaerobic_digestion.rs
│   ├── incineration.rs
│   ├── energy_recovery.rs
│   ├── landfill.rs
│   └── specialised_treatment.rs
│
└── traceability/
    ├── mod.rs
    ├── waste_manifest.rs
    ├── chain_of_custody.rs
    ├── treatment_confirmation.rs
    ├── disposal_confirmation.rs
    └── reconciliation.rs
```

Waste transferred to a third party shall not automatically be classified as recycled.

The actual treatment or disposal outcome must be supported by appropriate evidence.

### 28\. Materials and resource flows

```text
src/materials/
├── mod.rs
├── material_reference.rs
├── material_input.rs
├── material_output.rs
├── material_stock.rs
├── material_flow.rs
├── material_balance.rs
├── material_transformation.rs
├── primary_material.rs
├── secondary_material.rs
├── recycled_content.rs
├── renewable_content.rs
├── hazardous_content.rs
├── material_losses.rs
├── material_efficiency.rs
├── material_intensity.rs
└── reconciliation.rs
```

Material identities shall reference Commodities and Classification.

Inventory quantities shall reference Assets or the applicable inventory authority.

Environmental shall manage environmental material flows and resource efficiency.

### 29\. Circular economy

```text
src/circular_economy/
├── mod.rs
├── circularity_profile.rs
├── resource_reduction.rs
├── reuse.rs
├── repair.rs
├── refurbishment.rs
├── remanufacturing.rs
├── repurposing.rs
├── recycling.rs
├── material_recovery.rs
├── product_lifetime.rs
├── recycled_content.rs
├── product_take_back.rs
├── extended_producer_responsibility.rs
├── circularity_indicator.rs
└── circularity_assessment.rs
```

The domain shall support the complete material lifecycle, including product recovery, reuse and recycling.

A circularity claim shall identify its methodology, material boundaries and supporting evidence.

### 30\. Pollution and contamination

```text
src/pollution/
├── mod.rs
├── pollutant.rs
├── pollution_source.rs
├── pollution_event.rs
├── pollution_release.rs
├── pollution_transfer.rs
├── pollutant_load.rs
├── pollutant_concentration.rs
├── exposure_reference.rs
├── contamination_site.rs
├── contamination_extent.rs
├── contamination_severity.rs
├── pollution_prevention.rs
├── pollution_control.rs
├── remediation_requirement.rs
├── pollutant_threshold.rs
├── exceedance.rs
└── historical_pollution.rs
```

The domain shall support multiple pollutants, environmental media, measurement methods and regulatory thresholds.

It shall distinguish the quantity of a pollutant released from its measured environmental concentration and resulting exposure.

### 31\. Natural capital

```text
src/natural_capital/
├── mod.rs
├── natural_capital_resource.rs
├── natural_capital_classification.rs
├── natural_capital_stock.rs
├── natural_capital_flow.rs
├── natural_capital_condition.rs
├── natural_capital_dependency.rs
├── natural_capital_impact.rs
├── natural_capital_depletion.rs
├── natural_capital_regeneration.rs
│
├── accounts/
│   ├── mod.rs
│   ├── physical_stock_account.rs
│   ├── physical_flow_account.rs
│   ├── ecosystem_extent_account.rs
│   ├── ecosystem_condition_account.rs
│   ├── ecosystem_service_account.rs
│   ├── resource_depletion_account.rs
│   ├── monetary_account_inputs.rs
│   └── account_reconciliation.rs
│
├── measurement/
│   ├── mod.rs
│   ├── physical_measurement.rs
│   ├── ecological_measurement.rs
│   ├── condition_measurement.rs
│   ├── valuation_request.rs
│   └── valuation_reference.rs
│
└── history/
    ├── mod.rs
    ├── opening_position.rs
    ├── stock_changes.rs
    ├── condition_changes.rs
    ├── closing_position.rs
    └── reconstruction.rs
```

Natural capital shall encompass environmental resources and ecosystems that provide benefits to people, organisations and economies.

### 31.1 Physical and monetary distinctions

| Information                      | Authoritative responsibility |
| -------------------------------- | ---------------------------- |
| Forest extent                    | Environmental                |
| Forest ecological condition      | Environmental                |
| Timber commodity definition      | Commodities                  |
| Legal forest ownership           | Ownership                    |
| Recognised forestry asset        | Assets                       |
| Observed timber market price     | Market Data                  |
| Economic valuation model         | Valuation                    |
| Financial recognition            | Accounting                   |
| Authoritative journal validation | Ledger Core                  |

Environmental-economic accounts are statistical and analytical structures. They are not a replacement for Vimbai's financial ledger.

### 31.2 Physical resource balance

A simplified resource balance may be represented as:

S_c=S_o+A-R

Where:

* represents closing physical stock.

* represents opening physical stock.

* represents additions.

* represents reductions.

Additions and reductions may include discoveries, natural regeneration, extraction, destruction, reclassification and measurement revisions.

The applicable methodology must distinguish genuine physical changes from changes in estimates.

### 32\. Ecosystem services

```text
src/ecosystem_services/
├── mod.rs
├── ecosystem_service.rs
├── service_classification.rs
├── service_provider.rs
├── service_beneficiary.rs
├── service_capacity.rs
├── service_supply.rs
├── service_use.rs
├── service_dependency.rs
├── service_flow.rs
├── service_condition.rs
│
├── provisioning/
│   ├── mod.rs
│   ├── food_provision.rs
│   ├── water_provision.rs
│   ├── timber_provision.rs
│   ├── biomass_provision.rs
│   └── genetic_resources.rs
│
├── regulating/
│   ├── mod.rs
│   ├── climate_regulation.rs
│   ├── flood_regulation.rs
│   ├── water_purification.rs
│   ├── air_filtration.rs
│   ├── pollination.rs
│   ├── erosion_control.rs
│   └── pest_regulation.rs
│
├── cultural/
│   ├── mod.rs
│   ├── recreation.rs
│   ├── tourism.rs
│   ├── cultural_significance.rs
│   ├── educational_services.rs
│   └── heritage_services.rs
│
└── assessment/
    ├── mod.rs
    ├── physical_assessment.rs
    ├── beneficiary_assessment.rs
    ├── dependency_assessment.rs
    ├── valuation_request.rs
    └── uncertainty.rs
```

Ecosystem services may have significant economic and social importance even when no reliable monetary valuation exists.

The absence of a market price must not cause Vimbai to assign a value of zero.

Monetary valuation shall be optional where appropriate and clearly distinguish exchange values, welfare values and other measurement bases.

### 33\. Environmental rights

```text
src/environmental_rights/
├── mod.rs
├── environmental_right.rs
├── right_definition.rs
├── right_reference.rs
├── issuing_authority.rs
├── right_holder_reference.rs
├── geographical_extent.rs
├── permitted_activity.rs
├── permitted_quantity.rs
├── permitted_duration.rs
├── restrictions.rs
├── conditions.rs
│
├── types/
│   ├── mod.rs
│   ├── water_right.rs
│   ├── emission_right.rs
│   ├── extraction_right.rs
│   ├── fishing_quota.rs
│   ├── forestry_right.rs
│   ├── discharge_permit.rs
│   ├── waste_permit.rs
│   ├── conservation_right.rs
│   └── custom.rs
│
└── lifecycle/
    ├── mod.rs
    ├── application.rs
    ├── issuance.rs
    ├── activation.rs
    ├── utilisation.rs
    ├── amendment.rs
    ├── renewal.rs
    ├── transfer.rs
    ├── suspension.rs
    ├── revocation.rs
    ├── expiry.rs
    └── termination.rs
```

Environmental shall own the environmental meaning, utilisation and restrictions of resource-use rights.

Contracts shall own general contractual semantics. Ownership shall own applicable legal interests. Assets shall manage recognised assets.

A permit's existence does not automatically establish that it is transferable or qualifies as a recognised financial asset.

### 34\. Environmental obligations

```text
src/environmental_obligations/
├── mod.rs
├── environmental_obligation.rs
├── obligation_reference.rs
├── obligation_source.rs
├── obligation_trigger.rs
├── responsible_party_reference.rs
├── obligation_scope.rs
├── obligation_status.rs
├── obligation_evidence.rs
│
├── types/
│   ├── mod.rs
│   ├── decommissioning.rs
│   ├── rehabilitation.rs
│   ├── restoration.rs
│   ├── remediation.rs
│   ├── pollution_cleanup.rs
│   ├── waste_management.rs
│   ├── emission_surrender.rs
│   ├── conservation_commitment.rs
│   ├── environmental_compensation.rs
│   └── custom.rs
│
├── assessment/
│   ├── mod.rs
│   ├── physical_work_requirement.rs
│   ├── restoration_quantity.rs
│   ├── completion_schedule.rs
│   ├── cost_estimate_reference.rs
│   ├── probability_reference.rs
│   ├── uncertainty_reference.rs
│   ├── valuation_request.rs
│   └── assessment_evidence.rs
│
└── lifecycle/
    ├── mod.rs
    ├── identification.rs
    ├── assessment.rs
    ├── activation.rs
    ├── revision.rs
    ├── partial_completion.rs
    ├── settlement.rs
    ├── release.rs
    ├── dispute.rs
    └── closure.rs
```

Environmental shall distinguish legal obligations, contractual obligations, constructive obligations, voluntary commitments and potential obligations.

It shall provide environmental facts and evidence without independently determining financial recognition.

Liabilities shall manage applicable general obligation records. Accounting shall determine whether a provision, liability, expense or disclosure is required.

### 35\. Environmental restoration

```text
src/restoration/
├── mod.rs
├── restoration_project.rs
├── restoration_requirement.rs
├── restoration_baseline.rs
├── restoration_target.rs
├── restoration_plan.rs
├── restoration_activity.rs
├── restoration_schedule.rs
├── restoration_progress.rs
├── restoration_cost_reference.rs
│
├── types/
│   ├── mod.rs
│   ├── land_restoration.rs
│   ├── forest_restoration.rs
│   ├── wetland_restoration.rs
│   ├── soil_restoration.rs
│   ├── river_restoration.rs
│   ├── coastal_restoration.rs
│   ├── mine_rehabilitation.rs
│   └── habitat_restoration.rs
│
└── verification/
    ├── mod.rs
    ├── completion_evidence.rs
    ├── ecological_outcome.rs
    ├── residual_damage.rs
    ├── long_term_monitoring.rs
    └── restoration_acceptance.rs
```

Completing restoration expenditure does not necessarily mean ecological restoration has been achieved.

The domain shall track financial expenditure and ecological outcomes as separate but related information.

### 36\. Conservation

```text
src/conservation/
├── mod.rs
├── conservation_programme.rs
├── conservation_area.rs
├── conservation_objective.rs
├── conservation_baseline.rs
├── conservation_activity.rs
├── protected_area_reference.rs
├── conservation_agreement.rs
├── species_protection.rs
├── habitat_protection.rs
├── community_conservation.rs
├── indigenous_land_reference.rs
├── conservation_funding_reference.rs
├── conservation_outcome.rs
└── conservation_monitoring.rs
```

Conservation arrangements shall support public, private, community and international programmes.

The domain shall respect applicable resource rights, community agreements, access restrictions and sensitive environmental information.

### 37\. Environmental projects

```text
src/projects/
├── mod.rs
├── environmental_project.rs
├── project_definition.rs
├── project_classification.rs
├── project_boundary.rs
├── project_baseline.rs
├── project_methodology.rs
├── project_objective.rs
├── project_activity.rs
├── project_milestone.rs
├── project_status.rs
├── project_budget_reference.rs
├── project_funding_reference.rs
│
├── monitoring/
│   ├── mod.rs
│   ├── monitoring_plan.rs
│   ├── monitoring_period.rs
│   ├── monitoring_indicator.rs
│   ├── monitoring_result.rs
│   ├── monitoring_evidence.rs
│   └── corrective_action.rs
│
├── outcomes/
│   ├── mod.rs
│   ├── emission_reduction.rs
│   ├── carbon_removal.rs
│   ├── resource_conservation.rs
│   ├── biodiversity_outcome.rs
│   ├── restoration_outcome.rs
│   ├── pollution_reduction.rs
│   └── outcome_verification.rs
│
└── lifecycle/
    ├── mod.rs
    ├── proposal.rs
    ├── registration.rs
    ├── approval.rs
    ├── implementation.rs
    ├── monitoring.rs
    ├── verification.rs
    ├── completion.rs
    └── post_completion.rs
```

Environmental shall own environmental project outcomes and methodologies.

General project budgets, procurement, expenditure, workflow and accounting shall remain with the applicable Vimbai components.

### 38\. Environmental incidents

```text
src/incidents/
├── mod.rs
├── incident.rs
├── incident_classification.rs
├── incident_location.rs
├── incident_time.rs
├── incident_severity.rs
├── incident_source.rs
├── affected_resource.rs
├── affected_population_reference.rs
├── environmental_damage.rs
├── incident_evidence.rs
│
├── types/
│   ├── mod.rs
│   ├── chemical_spill.rs
│   ├── oil_spill.rs
│   ├── water_contamination.rs
│   ├── air_pollution.rs
│   ├── waste_release.rs
│   ├── tailings_failure.rs
│   ├── habitat_damage.rs
│   └── custom.rs
│
└── response/
    ├── mod.rs
    ├── response_plan_reference.rs
    ├── containment_status.rs
    ├── cleanup_status.rs
    ├── remediation_requirement.rs
    ├── regulatory_notification.rs
    ├── insurance_claim_reference.rs
    ├── obligation_reference.rs
    └── closure_evidence.rs
```

The domain shall preserve the history of environmental incidents, investigations, resulting obligations and corrective activities.

It shall integrate with Risk, Insurance, Liabilities and Compliance without becoming another emergency management or insurance claims engine.

### 39\. Environmental supply-chain management

```text
src/supply_chain/
├── mod.rs
├── supplier_reference.rs
├── customer_reference.rs
├── product_reference.rs
├── supply_chain_boundary.rs
├── environmental_attribute.rs
├── supplier_observation.rs
├── supplier_emission.rs
├── supplier_water_use.rs
├── supplier_material_use.rs
├── supplier_waste.rs
├── supplier_biodiversity_impact.rs
├── transport_impact.rs
├── procurement_impact.rs
├── chain_of_custody.rs
├── certification_reference.rs
├── traceability.rs
├── allocation_method.rs
├── data_quality.rs
└── reconciliation.rs
```

Supplier-specific environmental information shall be traceable to the reporting supplier, product, period and methodology.

Vimbai must distinguish supplier-reported data from independently verified data.

Scope 3 aggregation must prevent duplicate counting within the same reporting inventory while recognising that emissions may legitimately appear in different organisations' inventories.

### 40\. Product lifecycle assessment

```text
src/lifecycle_assessment/
├── mod.rs
├── assessment.rs
├── assessment_goal.rs
├── assessment_scope.rs
├── functional_unit.rs
├── reference_flow.rs
├── system_boundary.rs
├── cut_off_criteria.rs
│
├── inventory/
│   ├── mod.rs
│   ├── lifecycle_inventory.rs
│   ├── process_reference.rs
│   ├── material_input.rs
│   ├── energy_input.rs
│   ├── resource_input.rs
│   ├── emission_output.rs
│   ├── waste_output.rs
│   └── inventory_balance.rs
│
├── stages/
│   ├── mod.rs
│   ├── raw_material_extraction.rs
│   ├── production.rs
│   ├── transportation.rs
│   ├── distribution.rs
│   ├── product_use.rs
│   ├── maintenance.rs
│   ├── reuse.rs
│   ├── recycling.rs
│   └── end_of_life.rs
│
├── impact/
│   ├── mod.rs
│   ├── impact_category.rs
│   ├── climate_change.rs
│   ├── acidification.rs
│   ├── eutrophication.rs
│   ├── ozone_depletion.rs
│   ├── resource_depletion.rs
│   ├── water_impact.rs
│   ├── land_impact.rs
│   ├── ecotoxicity.rs
│   ├── characterisation.rs
│   ├── normalisation.rs
│   └── weighting.rs
│
└── interpretation/
    ├── mod.rs
    ├── significant_issues.rs
    ├── completeness.rs
    ├── consistency.rs
    ├── sensitivity.rs
    ├── uncertainty.rs
    ├── comparison.rs
    └── review_evidence.rs
```

Lifecycle assessments shall support cradle-to-gate, gate-to-gate, cradle-to-grave and applicable circular lifecycle boundaries.

Comparisons between products must identify compatible functional units, system boundaries and methodologies.

The domain shall not claim that one product is environmentally superior solely because a single environmental indicator is lower.

### 41\. Climate infrastructure

```text
src/climate/
├── mod.rs
├── climate_observation.rs
├── climate_indicator.rs
├── climate_baseline.rs
├── climate_scenario_reference.rs
├── climate_model_reference.rs
├── climate_projection_reference.rs
│
├── mitigation/
│   ├── mod.rs
│   ├── mitigation_plan.rs
│   ├── decarbonisation.rs
│   ├── energy_transition.rs
│   ├── emission_reduction.rs
│   ├── carbon_removal.rs
│   └── mitigation_progress.rs
│
├── adaptation/
│   ├── mod.rs
│   ├── adaptation_plan.rs
│   ├── climate_resilience.rs
│   ├── water_adaptation.rs
│   ├── agricultural_adaptation.rs
│   ├── infrastructure_adaptation.rs
│   └── adaptation_progress.rs
│
├── hazards/
│   ├── mod.rs
│   ├── flood.rs
│   ├── drought.rs
│   ├── wildfire.rs
│   ├── extreme_heat.rs
│   ├── storm.rs
│   ├── sea_level_rise.rs
│   └── chronic_climate_change.rs
│
└── transition/
    ├── mod.rs
    ├── transition_plan.rs
    ├── transition_activity.rs
    ├── transition_milestone.rs
    ├── transition_dependency.rs
    ├── transition_cost_reference.rs
    └── transition_progress.rs
```

Environmental shall consume climate observations and scientific model outputs.

It shall not attempt to become a global atmospheric simulation engine.

Climate financial risk measurement shall remain with Risk, supported by Statistics, Actuarial, Valuation and applicable scientific providers.

### 42\. Sustainability performance

```text
src/sustainability/
├── mod.rs
├── sustainability_profile.rs
├── environmental_indicator.rs
├── indicator_definition.rs
├── indicator_methodology.rs
├── indicator_value.rs
├── indicator_direction.rs
├── indicator_threshold.rs
├── indicator_weight.rs
├── indicator_comparison.rs
├── materiality_input.rs
├── impact_materiality.rs
├── financial_materiality_reference.rs
├── sustainability_objective.rs
├── sustainability_performance.rs
├── sustainability_claim.rs
└── sustainability_evidence.rs
```

The existing ESG implementation must be reconciled with this module.

Environmental indicators shall support different evaluation directions.

```rust
pub enum IndicatorDirection {
    HigherIsBetter,
    LowerIsBetter,
    TargetRange,
    ExactTarget,
    Informational,
}
```

Target assessment shall distinguish:

```rust
pub enum TargetAssessment {
    Achieved,
    NotAchieved,
    NotAssessed,
    InsufficientEvidence,
    NotApplicable,
}
```

This prevents missing targets from automatically producing successful environmental assessments.

### 42.1 ESG responsibility boundaries

Environmental shall provide the environmental pillar of ESG.

It shall not absorb all social and governance responsibilities.

| ESG pillar               | Responsibility                                                   |
| ------------------------ | ---------------------------------------------------------------- |
| Environmental            | Environmental domain                                             |
| Social                   | Relevant workforce, community, safety and social components      |
| Governance               | Applicable governance, compliance, audit and security components |
| Consolidated ESG reports | Reporting and application orchestration                          |

Third-party ESG ratings shall only be displayed when supplied by an identified and appropriately licensed rating source.

### 43\. Environmental targets

```text
src/targets/
├── mod.rs
├── target.rs
├── target_type.rs
├── target_baseline.rs
├── target_boundary.rs
├── target_period.rs
├── target_metric.rs
├── target_direction.rs
├── target_value.rs
├── target_range.rs
├── target_milestone.rs
├── target_revision.rs
│
├── types/
│   ├── mod.rs
│   ├── absolute_emission.rs
│   ├── emission_intensity.rs
│   ├── renewable_energy.rs
│   ├── energy_efficiency.rs
│   ├── water_reduction.rs
│   ├── waste_reduction.rs
│   ├── recycling.rs
│   ├── biodiversity.rs
│   ├── restoration.rs
│   └── custom.rs
│
└── monitoring/
    ├── mod.rs
    ├── progress.rs
    ├── variance.rs
    ├── trajectory.rs
    ├── projected_outcome.rs
    ├── corrective_action.rs
    └── assessment_evidence.rs
```

Targets must identify their baseline, measurement boundary, methodology and applicable period.

An organisation shall not be permitted to silently change its baseline to make its environmental performance appear better.

### 44\. Environmental economics

```text
src/environmental_economics/
├── mod.rs
├── environmental_economic_context.rs
├── environmental_cost.rs
├── environmental_benefit.rs
├── resource_cost.rs
├── pollution_cost.rs
├── restoration_cost.rs
├── environmental_externality.rs
├── environmental_expenditure.rs
├── environmental_investment.rs
├── resource_rent_reference.rs
├── environmental_tax_reference.rs
├── environmental_subsidy_reference.rs
├── environmental_transfer.rs
│
├── analysis/
│   ├── mod.rs
│   ├── cost_benefit_inputs.rs
│   ├── cost_effectiveness_inputs.rs
│   ├── resource_efficiency.rs
│   ├── environmental_productivity.rs
│   ├── marginal_abatement_cost.rs
│   ├── environmental_dependency.rs
│   ├── externality_assessment.rs
│   └── valuation_reference.rs
│
└── accounts/
    ├── mod.rs
    ├── physical_supply_use.rs
    ├── monetary_supply_use_inputs.rs
    ├── environmental_expenditure_accounts.rs
    ├── environmental_goods_services.rs
    ├── environmental_taxes_transfers.rs
    └── reconciliation.rs
```

Environmental economics shall connect environmental observations with economic activities.

It shall distinguish financial costs incurred by an organisation from broader social and environmental costs.

For example, an estimated societal cost of pollution is not automatically an accounting liability of the polluting organisation.

### 45\. Public-sector environmental accounts

```text
src/public_sector/
├── mod.rs
├── national_environmental_account.rs
├── regional_environmental_account.rs
├── government_environmental_programme.rs
├── public_resource_reference.rs
├── environmental_policy_reference.rs
├── national_inventory.rs
│
├── accounts/
│   ├── mod.rs
│   ├── water_accounts.rs
│   ├── energy_accounts.rs
│   ├── land_accounts.rs
│   ├── forest_accounts.rs
│   ├── mineral_accounts.rs
│   ├── material_flow_accounts.rs
│   ├── emission_accounts.rs
│   ├── ecosystem_accounts.rs
│   ├── environmental_expenditure.rs
│   └── environmental_tax_accounts.rs
│
├── programmes/
│   ├── mod.rs
│   ├── conservation_programme.rs
│   ├── restoration_programme.rs
│   ├── renewable_energy_programme.rs
│   ├── pollution_control_programme.rs
│   ├── water_management_programme.rs
│   └── climate_programme.rs
│
└── consolidation/
    ├── mod.rs
    ├── institutional_boundary.rs
    ├── economic_sector_reference.rs
    ├── regional_aggregation.rs
    ├── national_aggregation.rs
    ├── interregional_flows.rs
    ├── statistical_adjustments.rs
    └── reconciliation.rs
```

The crate shall support environmental-economic accounts aligned with applicable national statistical methodologies, including the System of Environmental-Economic Accounting.

Government environmental accounts shall be distinguishable from government financial statements.

National aggregation must not require every participating organisation to surrender unrestricted access to its private records.

### 46\. International environmental arrangements

```text
src/international/
├── mod.rs
├── international_agreement_reference.rs
├── participating_jurisdiction.rs
├── transboundary_resource.rs
├── transboundary_pollution.rs
├── shared_watershed.rs
├── shared_ecosystem.rs
├── international_carbon_transfer.rs
├── international_reporting.rs
├── national_commitment_reference.rs
├── corresponding_adjustment.rs
├── international_financing_reference.rs
├── jurisdictional_mapping.rs
└── international_reconciliation.rs
```

Environmental shall support multinational organisations, international environmental programmes and transboundary natural resources.

International commitments, domestic legal requirements and voluntary corporate targets must remain distinguishable.

### 47\. Environmental compliance

```text
src/compliance/
├── mod.rs
├── environmental_compliance_profile.rs
├── jurisdiction_requirements.rs
├── regulation_reference.rs
├── permit_requirement.rs
├── permit_condition.rs
├── emission_limit.rs
├── discharge_limit.rs
├── resource_extraction_limit.rs
├── waste_requirement.rs
├── restoration_requirement.rs
├── monitoring_requirement.rs
├── reporting_requirement.rs
├── inspection_reference.rs
├── compliance_deadline.rs
├── exceedance.rs
├── violation_reference.rs
├── corrective_action.rs
├── penalty_reference.rs
└── compliance_evidence.rs
```

Environmental shall supply environmental compliance facts and evaluations.

General regulatory compliance, legal interpretation, approval and enforcement infrastructure shall remain with Compliance and other applicable components.

No country's environmental legislation shall become a universal Vimbai default.

### 48\. International standards and frameworks

The crate shall support versioned application of relevant environmental and sustainability standards.

| Standard or framework            | Application                                                   |
| -------------------------------- | ------------------------------------------------------------- |
| GHG Protocol Corporate Standard  | Corporate greenhouse gas inventories                          |
| GHG Protocol Scope 2 Guidance    | Purchased energy emissions                                    |
| GHG Protocol Scope 3 Standard    | Value-chain emissions                                         |
| IPCC Guidelines                  | Greenhouse gas inventory methodologies                        |
| ISO 14001                        | Environmental management systems                              |
| ISO 14031                        | Environmental performance evaluation                          |
| ISO 14040                        | Lifecycle assessment principles                               |
| ISO 14044                        | Lifecycle assessment requirements                             |
| ISO 14046                        | Water footprint                                               |
| ISO 14064                        | Greenhouse gas quantification and verification                |
| ISO 14067                        | Product carbon footprints                                     |
| ISO 14068-1                      | Carbon neutrality                                             |
| ISO 50001                        | Energy management                                             |
| IFRS S1                          | Sustainability-related financial disclosures                  |
| IFRS S2                          | Climate-related disclosures                                   |
| GRI Standards                    | Sustainability impact reporting                               |
| ESRS                             | Applicable European sustainability reporting                  |
| TNFD                             | Nature-related dependencies, impacts, risks and opportunities |
| PCAF                             | Applicable financed emissions methodologies                   |
| SEEA Central Framework           | Environmental-economic accounting                             |
| SEEA Ecosystem Accounting        | Ecosystem extent, condition and services                      |
| UN SDG indicators                | Sustainable development monitoring                            |
| Paris Agreement Article 6        | Applicable international carbon transfers                     |
| ISAE 3000                        | Applicable assurance engagements                              |
| ISSA 5000                        | Sustainability assurance                                      |
| National environmental standards | Jurisdiction-specific requirements                            |

The common Standards crate shall own standard identities, editions, amendments, applicability metadata and provenance.

Environmental shall implement environmental-specific application contracts.

Registration of a standard does not establish implementation, certification or legal compliance.

### 49\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── accounting_context.rs
├── accounting_fact.rs
├── accounting_request.rs
├── accounting_result_reference.rs
├── recognition_evidence.rs
├── measurement_evidence.rs
│
├── facts/
│   ├── mod.rs
│   ├── environmental_expenditure.rs
│   ├── environmental_asset.rs
│   ├── environmental_obligation.rs
│   ├── restoration_obligation.rs
│   ├── decommissioning_obligation.rs
│   ├── remediation_expenditure.rs
│   ├── carbon_credit_acquisition.rs
│   ├── carbon_credit_disposal.rs
│   ├── carbon_credit_retirement.rs
│   ├── emission_allowance.rs
│   ├── environmental_grant.rs
│   ├── environmental_tax.rs
│   ├── environmental_penalty.rs
│   ├── resource_depletion.rs
│   └── environmental_impairment.rs
│
├── disclosures/
│   ├── mod.rs
│   ├── environmental_provision_inputs.rs
│   ├── environmental_asset_inputs.rs
│   ├── environmental_commitment_inputs.rs
│   ├── climate_financial_inputs.rs
│   ├── uncertainty_inputs.rs
│   └── sustainability_disclosure_inputs.rs
│
└── reconciliation/
    ├── mod.rs
    ├── financial_position.rs
    ├── environmental_position.rs
    ├── journal_reference.rs
    ├── provision_reference.rs
    ├── asset_reference.rs
    └── discrepancies.rs
```

### 49.1 Relevant financial accounting standards

| Standard       | Relevant environmental application                              |
| -------------- | --------------------------------------------------------------- |
| IAS 2          | Applicable environmental inventories                            |
| IAS 16         | Environmental equipment and decommissioning-related asset costs |
| IAS 20         | Government grants                                               |
| IAS 36         | Impairment arising from environmental circumstances             |
| IAS 37         | Environmental provisions and contingencies                      |
| IAS 38         | Applicable intangible assets                                    |
| IAS 41         | Biological assets                                               |
| IFRIC 1        | Changes in existing decommissioning and restoration liabilities |
| IFRS 6         | Exploration and evaluation of mineral resources                 |
| IFRS 9         | Applicable financial instruments                                |
| IFRS 13        | Applicable fair value measurement                               |
| IFRS S1 and S2 | Sustainability-related financial disclosures                    |
| IPSAS 19       | Public-sector provisions and contingencies                      |
| IPSAS 45       | Applicable public-sector property, plant and equipment          |
| National GAAP  | Jurisdiction-specific accounting                                |

There is no single universal IFRS accounting treatment for every carbon credit or emission allowance arrangement. Accounting shall determine the appropriate treatment based on applicable requirements and the characteristics of the arrangement.

### 49.2 Environmental events versus financial events

| Event                             | Possible financial consequence                     |
| --------------------------------- | -------------------------------------------------- |
| Recording electricity consumption | May provide evidence for an expense or accrual     |
| Measuring forest area             | Does not automatically create a journal entry      |
| Discovering contamination         | May require an obligation or impairment assessment |
| Purchasing carbon credits         | May require asset or expense recognition           |
| Retiring carbon credits           | May require derecognition or expense recognition   |
| Completing mine rehabilitation    | May affect an existing provision                   |
| Measuring species abundance       | Normally environmental information                 |
| Receiving an environmental grant  | May require grant accounting                       |

Environmental shall emit facts. Accounting shall determine the financial consequences.

### 50\. Actuarial integration

The Environmental crate must respect the previously designed `common/actuarial/` foundation.

```text
src/actuarial_integration/
├── mod.rs
├── actuarial_provider.rs
├── actuarial_request.rs
├── actuarial_result_reference.rs
├── actuarial_model_reference.rs
├── assumption_set_reference.rs
│
├── obligations/
│   ├── mod.rs
│   ├── uncertain_restoration_cost.rs
│   ├── uncertain_remediation_cost.rs
│   ├── environmental_claim_exposure.rs
│   ├── long_term_obligation.rs
│   ├── probability_weighted_cash_flow.rs
│   └── obligation_uncertainty.rs
│
├── catastrophe/
│   ├── mod.rs
│   ├── catastrophe_exposure.rs
│   ├── event_frequency_reference.rs
│   ├── event_severity_reference.rs
│   ├── aggregate_loss_reference.rs
│   └── scenario_result_reference.rs
│
└── results/
    ├── mod.rs
    ├── expected_loss_reference.rs
    ├── cash_flow_reference.rs
    ├── sensitivity_reference.rs
    ├── uncertainty_reference.rs
    └── calculation_evidence.rs
```

### 50.1 Responsibility separation

| Capability                             | Authoritative component |
| -------------------------------------- | ----------------------- |
| Environmental incident observations    | Environmental           |
| Environmental restoration requirements | Environmental           |
| Catastrophe exposure information       | Environmental and Risk  |
| General probability distributions      | Statistics              |
| Frequency-severity loss mathematics    | Actuarial               |
| Aggregate loss distributions           | Actuarial               |
| Financial discounting                  | Financial Mathematics   |
| Economic valuation                     | Valuation               |
| Insurance coverage                     | Insurance               |
| General risk assessment                | Risk                    |
| Financial recognition                  | Accounting              |

### 50.2 Illustrative uncertain restoration obligation

Suppose an organisation faces three possible environmental restoration costs.

| Scenario              | Probability | Estimated cost |
| --------------------- | ----------- | -------------- |
| Limited restoration   | 20%         | $500,000       |
| Moderate restoration  | 50%         | $1,000,000     |
| Extensive restoration | 30%         | $2,000,000     |

The illustrative expected undiscounted cost is:

E\[C\]=\\sum_i p_iC_iE\[C\]=\\$1,200,000

Illustrative probability-weighted restoration cost

### $1,200,000

Limited restoration

$500,000

20%

Moderate restoration

$1,000,000

50%

Extensive restoration

$2,000,000

30%

Synthetic example. The expected cost is not automatically the amount of an accounting provision.

Environmental shall supply the restoration scenarios and supporting environmental evidence.

Actuarial or Statistics shall provide applicable uncertainty mathematics. Financial Mathematics shall provide discounting. Valuation shall coordinate measurement, and Accounting shall determine recognition.

The Environmental crate shall not duplicate those engines.

### 51\. Statistics integration

```text
src/statistics_integration/
├── mod.rs
├── statistical_request.rs
├── statistical_result_reference.rs
├── sampling_request.rs
├── population_reference.rs
├── sample_reference.rs
├── aggregation_request.rs
├── trend_request.rs
├── regression_request.rs
├── uncertainty_request.rs
├── confidence_interval_reference.rs
├── outlier_reference.rs
├── spatial_statistics_reference.rs
├── time_series_reference.rs
└── statistical_evidence.rs
```

Environmental monitoring frequently involves incomplete observations, sampling, uncertainty and measurement errors.

The domain shall consume reusable statistical capabilities for estimation, regression, sampling, uncertainty propagation, trend analysis and confidence intervals.

It shall not implement another general statistical library.

### 52\. Valuation integration

```text
src/valuation_integration/
├── mod.rs
├── valuation_request.rs
├── valuation_reference.rs
├── valuation_purpose.rs
├── measurement_basis.rs
├── natural_resource_valuation.rs
├── ecosystem_service_valuation.rs
├── environmental_right_valuation.rs
├── carbon_credit_valuation.rs
├── restoration_valuation.rs
├── remediation_valuation.rs
├── resource_depletion_valuation.rs
├── environmental_damage_valuation.rs
├── market_price_reference.rs
├── valuation_uncertainty.rs
└── valuation_reconciliation.rs
```

Environmental valuation may involve:

* Observed market prices.

* Resource rents.

* Replacement costs.

* Restoration costs.

* Avoided damage costs.

* Discounted cash flows.

* Ecosystem service exchange values.

* Welfare-based valuation.

* Scenario-based estimates.

These measurement bases must remain distinguishable.

A welfare-based ecosystem valuation shall not automatically become a financial asset carrying amount.

### 53\. Integration with the other specialist domains

### 53.1 Assets

```text
src/assets_integration/
├── mod.rs
├── asset_reference.rs
├── natural_resource_reference.rs
├── biological_asset_reference.rs
├── environmental_equipment.rs
├── renewable_energy_asset.rs
├── pollution_control_asset.rs
├── resource_condition.rs
├── depletion_evidence.rs
├── impairment_indicator.rs
└── reconciliation.rs
```

Assets shall own general asset lifecycle management. Environmental shall provide environmental condition, resource and impact information.

### 53.2 Liabilities

```text
src/liabilities_integration/
├── mod.rs
├── liability_reference.rs
├── restoration_obligation.rs
├── remediation_obligation.rs
├── decommissioning_obligation.rs
├── environmental_penalty.rs
├── emission_obligation.rs
├── contingent_obligation.rs
├── settlement_reference.rs
└── reconciliation.rs
```

The same environmental obligation must not be recognised independently by both Environmental and Liabilities.

### 53.3 Ownership

```text
src/ownership_integration/
├── mod.rs
├── resource_owner_reference.rs
├── beneficial_interest.rs
├── resource_access_right.rs
├── collective_ownership.rs
├── community_right.rs
├── public_resource_reference.rs
├── custody_reference.rs
└── reconciliation.rs
```

Environmental shall distinguish legal ownership, resource access, operational control and environmental stewardship.

### 53.4 Investment

```text
src/investment_integration/
├── mod.rs
├── portfolio_reference.rs
├── investment_reference.rs
├── green_bond_reference.rs
├── sustainability_linked_instrument.rs
├── environmental_project_investment.rs
├── financed_emissions.rs
├── environmental_exposure.rs
├── portfolio_environmental_metrics.rs
├── taxonomy_alignment_inputs.rs
└── reconciliation.rs
```

Investment shall own portfolio management and investment transactions.

Environmental shall supply environmental impact information, financed emissions methodologies and environmental project attributes.

### 53.5 Treasury

```text
src/treasury_integration/
├── mod.rs
├── environmental_funding_request.rs
├── restoration_funding.rs
├── remediation_funding.rs
├── environmental_cash_flow.rs
├── carbon_market_settlement.rs
├── environmental_guarantee_reference.rs
├── rehabilitation_fund_reference.rs
└── reconciliation.rs
```

Treasury shall manage liquidity and funding. Environmental shall provide relevant obligations and funding requirements.

### 53.6 Insurance

```text
src/insurance_integration/
├── mod.rs
├── environmental_policy_reference.rs
├── pollution_liability_cover.rs
├── catastrophe_cover.rs
├── agricultural_cover.rs
├── environmental_damage_evidence.rs
├── incident_claim_reference.rs
├── remediation_claim_reference.rs
└── reconciliation.rs
```

Insurance shall own underwriting, insurance contracts and claims.

Environmental shall provide environmental incident and exposure evidence.

### 53.7 Pensions

```text
src/pensions_integration/
├── mod.rs
├── pension_fund_reference.rs
├── pension_investment_reference.rs
├── financed_emission_inputs.rs
├── environmental_exposure_inputs.rs
├── sustainability_disclosure_inputs.rs
└── reconciliation.rs
```

Pensions shall own pension administration. Environmental shall supply applicable environmental information relating to pension fund activities and investments.

### 53.8 Risk

```text
src/risk_integration/
├── mod.rs
├── environmental_risk_context.rs
├── physical_risk_exposure.rs
├── transition_risk_exposure.rs
├── pollution_risk_exposure.rs
├── biodiversity_risk_exposure.rs
├── water_risk_exposure.rs
├── resource_scarcity_exposure.rs
├── regulatory_risk_exposure.rs
├── liability_risk_exposure.rs
├── reputational_risk_inputs.rs
├── stress_scenario_reference.rs
├── risk_assessment_reference.rs
└── risk_evidence.rs
```

Environmental shall identify environmental exposures and dependencies.

Risk shall own general risk measurement, aggregation, stress testing and risk governance.

### 54\. Taxation integration

```text
src/taxation_integration/
├── mod.rs
├── environmental_tax_context.rs
├── carbon_tax_inputs.rs
├── emission_levy_inputs.rs
├── resource_extraction_tax_inputs.rs
├── pollution_levy_inputs.rs
├── waste_tax_inputs.rs
├── water_levy_inputs.rs
├── environmental_incentive_inputs.rs
├── renewable_energy_credit_inputs.rs
├── environmental_subsidy_reference.rs
├── tax_result_reference.rs
└── reconciliation.rs
```

Taxation shall determine tax obligations, exemptions, credits, rates and thresholds.

Environmental shall supply the relevant environmental facts.

No universal carbon tax rate or environmental levy shall be hardcoded.

### 55\. Costing integration

```text
src/costing_integration/
├── mod.rs
├── environmental_cost_context.rs
├── energy_cost_inputs.rs
├── water_cost_inputs.rs
├── material_cost_inputs.rs
├── waste_cost_inputs.rs
├── pollution_control_cost.rs
├── restoration_cost_inputs.rs
├── environmental_overhead.rs
├── environmental_cost_driver.rs
├── lifecycle_cost_inputs.rs
├── material_flow_cost_inputs.rs
└── reconciliation.rs
```

Costing shall own cost allocation and product costing.

Environmental shall provide physical resource quantities, environmental activities and environmental cost drivers.

This shall support material flow cost accounting and environmental management accounting without duplicating the Costing crate.

### 56\. Economic events

```text
src/economic_events/
├── mod.rs
├── environmental_event_context.rs
├── event_mapping.rs
├── resource_discovery.rs
├── resource_extraction.rs
├── resource_consumption.rs
├── resource_regeneration.rs
├── resource_depletion.rs
├── environmental_transformation.rs
├── pollution_release.rs
├── emission_event.rs
├── carbon_removal.rs
├── environmental_right_event.rs
├── environmental_obligation_event.rs
├── restoration_event.rs
├── carbon_credit_event.rs
├── environmental_incident_event.rs
├── measurement_revision.rs
├── environmental_correction.rs
└── event_evidence.rs
```

These shall be environmental-specific adapters to `common/economic_events/`.

Environmental must not create another universal event registry, event bus or replication protocol.

### 57\. Environmental reporting

```text
src/reporting/
├── mod.rs
├── report_request.rs
├── reporting_context.rs
├── reporting_boundary.rs
├── reporting_period.rs
├── report_snapshot.rs
├── report_freshness.rs
├── report_completeness.rs
│
├── operational/
│   ├── mod.rs
│   ├── energy_report.rs
│   ├── water_report.rs
│   ├── waste_report.rs
│   ├── material_flow_report.rs
│   ├── pollution_report.rs
│   └── resource_efficiency_report.rs
│
├── climate/
│   ├── mod.rs
│   ├── greenhouse_gas_inventory.rs
│   ├── scope_1_report.rs
│   ├── scope_2_report.rs
│   ├── scope_3_report.rs
│   ├── carbon_removal_report.rs
│   ├── carbon_credit_report.rs
│   ├── emission_intensity_report.rs
│   └── climate_target_report.rs
│
├── nature/
│   ├── mod.rs
│   ├── biodiversity_report.rs
│   ├── ecosystem_condition_report.rs
│   ├── natural_capital_report.rs
│   ├── forest_report.rs
│   ├── land_report.rs
│   └── restoration_report.rs
│
├── financial/
│   ├── mod.rs
│   ├── environmental_expenditure.rs
│   ├── environmental_obligations.rs
│   ├── environmental_investment.rs
│   ├── environmental_tax_inputs.rs
│   └── financial_disclosure_inputs.rs
│
└── regulatory/
    ├── mod.rs
    ├── permit_compliance.rs
    ├── emission_compliance.rs
    ├── discharge_compliance.rs
    ├── environmental_return_inputs.rs
    ├── sustainability_disclosure_inputs.rs
    └── submission_reference.rs
```

### 57.1 Continuous reporting

Users shall be able to access environmental information for any supported date or reporting interval without waiting for monthly or annual closing.

| Reporting interval        | Support                                  |
| ------------------------- | ---------------------------------------- |
| Individual observation    | Required                                 |
| Any supported instant     | Required                                 |
| Minute                    | Required where source resolution permits |
| Hour                      | Required where source resolution permits |
| Day                       | Required                                 |
| Week                      | Required                                 |
| Month                     | Required                                 |
| Quarter                   | Required                                 |
| Year                      | Required                                 |
| Custom interval           | Required                                 |
| Historical effective date | Required                                 |

A report requested for the current minute shall not imply that every environmental observation was measured during that minute.

Every report must identify measurement dates, calculation dates, data freshness, missing information and verification status.

### 57.2 Illustrative environmental dashboard

### Environmental performance overview

Illustrative organisation · annual reporting period

Gross emissions

### 12,500 tCO₂e

↓ 10.7% year over year

Renewable energy share

### 68%

↑ 12 percentage points

Water withdrawal

### 84,000 m³

↓ 6.2% year over year

Waste recycled

### 74%

↑ 8 percentage points

Land restored

### 320 ha

Environmental obligations

### $1.2M

Illustrative estimate

Gross greenhouse gas emissions

Synthetic demonstration, not actual Vimbai or organisational environmental data.

The UI and general dashboard rendering shall remain outside the Environmental domain.

### 58\. Environmental reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_request.rs
├── reconciliation_result.rs
├── physical_stock_reconciliation.rs
├── resource_flow_reconciliation.rs
├── energy_balance_reconciliation.rs
├── water_balance_reconciliation.rs
├── material_balance_reconciliation.rs
├── waste_reconciliation.rs
├── emission_inventory_reconciliation.rs
├── carbon_stock_reconciliation.rs
├── carbon_registry_reconciliation.rs
├── environmental_right_reconciliation.rs
├── environmental_obligation_reconciliation.rs
├── financial_reconciliation.rs
├── unmatched_observations.rs
├── discrepancies.rs
└── reconciliation_evidence.rs
```

Environmental balances shall be reconciled within compatible physical dimensions and defined boundaries.

For example, tonnes of material cannot be directly added to litres of water without an applicable conversion relationship.

Reconciliation shall preserve unresolved differences rather than forcing balances to agree through undocumented adjustments.

### 59\. Evidence and assurance

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── measurement_evidence.rs
├── laboratory_evidence.rs
├── sensor_evidence.rs
├── satellite_evidence.rs
├── supplier_evidence.rs
├── invoice_evidence.rs
├── registry_evidence.rs
├── project_evidence.rs
├── methodology_evidence.rs
├── calculation_evidence.rs
├── evidence_completeness.rs
└── provenance.rs

src/assurance/
├── mod.rs
├── assurance_engagement_reference.rs
├── assurance_scope.rs
├── assurance_level.rs
├── verification_requirement.rs
├── verification_result_reference.rs
├── verification_exception.rs
├── material_misstatement.rs
├── corrective_action.rs
├── assurance_statement_reference.rs
└── assurance_history.rs
```

Environmental shall provide traceable evidence for independent verification.

Audit and assurance components shall own general assurance engagement procedures.

A Vimbai-generated environmental report shall not automatically be described as independently assured or certified.

### 60\. Workflows and approvals

```text
src/workflows/
├── mod.rs
├── workflow_reference.rs
├── observation_review.rs
├── methodology_approval.rs
├── emission_inventory_approval.rs
├── environmental_project_approval.rs
├── carbon_credit_retirement.rs
├── permit_renewal.rs
├── obligation_assessment.rs
├── restoration_completion.rs
├── report_approval.rs
├── correction_approval.rs
└── exception_resolution.rs
```

Environmental shall define environmental-specific approval requirements and state transitions.

Workflow and Security shall provide the general execution and authorisation mechanisms.

### 61\. Security and privacy

```text
src/security_integration/
├── mod.rs
├── security_context.rs
├── resource_descriptor.rs
├── permission_requirements.rs
├── observation_access.rs
├── facility_access.rs
├── project_access.rs
├── regulatory_access.rs
├── assurance_access.rs
├── sensitive_operation.rs
├── authorisation_reference.rs
└── enforcement_result.rs

src/privacy/
├── mod.rs
├── data_classification.rs
├── data_minimisation.rs
├── sensitive_location.rs
├── endangered_species_location.rs
├── community_resource_information.rs
├── commercial_confidentiality.rs
├── supplier_confidentiality.rs
├── restricted_disclosure.rs
├── retention_requirement.rs
└── redaction.rs
```

Environmental shall integrate with Vimbai's zero-trust security architecture.

Required protections include:

| Threat                                   | Required protection                              |
| ---------------------------------------- | ------------------------------------------------ |
| Fabricated environmental observations    | Evidence and source validation                   |
| Unauthorised methodology changes         | Versioned rules and approvals                    |
| Manipulated emissions factors            | Authenticated reference-data updates             |
| Double retirement of carbon credits      | Serial uniqueness and authoritative confirmation |
| Cross-Book information leakage           | Scope enforcement                                |
| Environmental report manipulation        | Historical revisions and verification            |
| Exposure of endangered species locations | Restricted geographical disclosure               |
| Supplier confidentiality breaches        | Purpose-based access control                     |
| Unauthorised obligation removal          | Approval and historical preservation             |
| Fraudulent environmental claims          | Evidence and independent verification            |

Environmental must not implement its own authentication, RBAC, ABAC, encryption or general cryptographic infrastructure.

### 62\. Persistence and storage

```text
src/persistence/
├── mod.rs
├── repository_contract.rs
├── resource_repository.rs
├── observation_repository.rs
├── methodology_repository.rs
├── emission_factor_repository.rs
├── emission_inventory_repository.rs
├── carbon_instrument_repository.rs
├── environmental_right_repository.rs
├── environmental_obligation_repository.rs
├── project_repository.rs
├── snapshot_repository.rs
├── history_repository.rs
├── spatial_query_contract.rs
├── time_series_query_contract.rs
├── pagination.rs
├── streaming.rs
├── transaction_context.rs
└── persistence_error.rs
```

The domain shall define environmental persistence requirements.

Storage infrastructure shall provide database implementations, durability, transactions, isolation and recovery.

Environmental shall remain database-neutral.

High-frequency environmental observations may require specialised time-series storage, spatial indexing and partitioning. These shall be implemented through approved storage adapters rather than embedded database engines.

### 63\. Concurrency

```text
src/concurrency/
├── mod.rs
├── concurrency_context.rs
├── expected_revision.rs
├── observation_conflict.rs
├── methodology_conflict.rs
├── duplicate_observation.rs
├── duplicate_credit.rs
├── concurrent_credit_transfer.rs
├── concurrent_credit_retirement.rs
├── concurrent_permit_utilisation.rs
├── concurrent_obligation_revision.rs
├── idempotency_contract.rs
├── operation_ordering.rs
└── retry_classification.rs
```

Environmental concurrency guarantees shall prevent duplicate observations, inconsistent methodology activation, repeated carbon credit utilisation and conflicting environmental obligation changes.

Actual transaction isolation and locking shall remain with the storage infrastructure.

Where external registries are authoritative, local concurrency controls alone cannot guarantee global uniqueness. External confirmation and reconciliation remain necessary.

### 64\. Offline-first environmental operations

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── offline_capabilities.rs
├── local_resource_snapshot.rs
├── local_methodology_snapshot.rs
├── local_factor_snapshot.rs
├── offline_observation_capture.rs
├── offline_meter_capture.rs
├── offline_environmental_survey.rs
├── offline_emission_calculation.rs
├── offline_project_monitoring.rs
├── provisional_operation.rs
├── deferred_verification.rs
├── deferred_authorisation.rs
└── offline_reconciliation.rs
```

Users shall be able to record environmental information and perform supported calculations without an internet connection.

Examples include recording household electricity consumption, collecting agricultural soil observations, recording mine rehabilitation progress and calculating emissions from locally available factors.

Externally dependent operations, such as confirmed carbon credit retirement, shall remain provisional until authoritative confirmation is available.

### 65\. Synchronisation and federation

```text
src/synchronisation/
├── mod.rs
├── synchronisation_contract.rs
├── environmental_change.rs
├── observation_revision.rs
├── change_dependencies.rs
├── conflict_classification.rs
├── observation_merge.rs
├── methodology_conflict.rs
├── factor_version_conflict.rs
├── carbon_registry_conflict.rs
├── environmental_right_conflict.rs
├── obligation_conflict.rs
├── reconciliation_request.rs
└── federation_reference.rs
```

Environmental shall define domain-specific merge and conflict semantics.

General synchronisation infrastructure shall manage transport, replication and delivery.

Financially or environmentally significant records must not be merged using unrestricted last-write-wins behaviour.

### 66\. Recovery and resilience

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_import.rs
├── interrupted_calculation.rs
├── incomplete_observation.rs
├── incomplete_registry_operation.rs
├── incomplete_environmental_event.rs
├── snapshot_recovery.rs
├── projection_rebuild.rs
├── reconciliation_recovery.rs
├── integrity_verification.rs
├── quarantine.rs
└── recovery_report.rs
```

Environmental shall support recovery from interrupted observations, failed imports, corrupted projections, device loss, power failures and incomplete synchronisation.

A failure affecting one environmental project, organisation, facility or national reporting workload must not bring down unrelated Vimbai operations.

### 67\. Interoperability

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── schema_reference.rs
├── field_mapping.rs
├── unit_mapping.rs
├── classification_mapping.rs
├── methodology_mapping.rs
│
├── imports/
│   ├── mod.rs
│   ├── observation_import.rs
│   ├── meter_import.rs
│   ├── sensor_import.rs
│   ├── laboratory_import.rs
│   ├── geospatial_import.rs
│   ├── emission_factor_import.rs
│   ├── supplier_import.rs
│   ├── carbon_registry_import.rs
│   └── historical_report_import.rs
│
└── exports/
    ├── mod.rs
    ├── observation_export.rs
    ├── environmental_inventory_export.rs
    ├── greenhouse_gas_export.rs
    ├── natural_capital_export.rs
    ├── regulatory_data_export.rs
    ├── sustainability_data_export.rs
    ├── statistical_account_export.rs
    └── assurance_evidence_export.rs
```

Environmental shall support appropriate exchange formats and standards, including CSV, JSON, applicable XML formats, GeoJSON, applicable geospatial datasets, SDMX and XBRL disclosure data.

General parsing, networking and format serialization shall remain with the appropriate shared infrastructure.

### 67.1 Multimodal and OCR+ integration

Environmental information may originate from paper-based records, electricity invoices, water bills, fuel receipts, laboratory certificates, environmental permits, photographs and historical reports.

Vimbai's Multimodal and OCR+ infrastructure shall extract candidate information.

Environmental shall validate the extracted quantities, units, dates, resource identities and methodologies before accepting them as authoritative observations.

### 68\. Migration and compatibility

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── source_inventory.rs
├── legacy_esg_metrics.rs
├── legacy_biological_resource_data.rs
├── legacy_environmental_provisions.rs
├── legacy_quantity_conversion.rs
├── legacy_environmental_reports.rs
├── identifier_mapping.rs
├── methodology_mapping.rs
├── historical_factor_mapping.rs
├── duplicate_resolution.rs
├── opening_positions.rs
├── reconciliation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs

src/compatibility/
├── mod.rs
├── legacy_esg_request.rs
├── legacy_esg_response.rs
├── legacy_metric_adapter.rs
├── schema_compatibility.rs
├── version_negotiation.rs
├── deprecation.rs
└── compatibility_report.rs
```

### 68.1 Existing source reconciliation

| Existing component                      | Required treatment                                                                      |
| --------------------------------------- | --------------------------------------------------------------------------------------- |
| calculations/reporting/src/esg.rs       | Extract appropriate environmental metric semantics and preserve compatible interfaces   |
| domains/assets/src/biological_assets.rs | Retain asset ownership and consume environmental resource information                   |
| domains/assets/src/inventory.rs         | Retain inventory responsibilities and adopt appropriate shared quantity contracts       |
| calculations/ifrs/src/provisions.rs     | Correct accounting recognition semantics in the authoritative accounting implementation |
| domains/compliance/                     | Integrate environmental compliance evidence                                             |
| domains/reporting/                      | Consume environmental reporting datasets                                                |
| common/actuarial/                       | Consume applicable uncertainty and loss mathematics                                     |
| kernel/ledger-core/                     | Preserve existing financial integrity boundaries                                        |

Migration must not silently convert missing observations into zero or preserve fabricated ESG ratings as verified historical ratings.

Historical outputs may be retained as legacy results, with their limitations explicitly identified.

### 69\. Validation

```text
src/validation/
├── mod.rs
├── resource_validation.rs
├── observation_validation.rs
├── quantity_validation.rs
├── dimension_validation.rs
├── temporal_validation.rs
├── geographical_validation.rs
├── methodology_validation.rs
├── emission_factor_validation.rs
├── emission_inventory_validation.rs
├── carbon_credit_validation.rs
├── environmental_right_validation.rs
├── obligation_validation.rs
├── project_validation.rs
├── target_validation.rs
├── claim_validation.rs
├── evidence_validation.rs
├── consistency_validation.rs
├── completeness_validation.rs
└── validation_report.rs
```

Validation shall distinguish invalid, unavailable, unsupported, incomplete, disputed, estimated and unauthorised information.

The domain shall fail explicitly when incompatible units, unavailable methodologies or unresolved environmental boundaries prevent a valid calculation.

### 70\. Diagnostics and independent verification

```text
src/diagnostics/
├── mod.rs
├── diagnostic.rs
├── diagnostic_code.rs
├── calculation_trace.rs
├── methodology_trace.rs
├── data_quality.rs
├── completeness.rs
├── performance.rs
├── reconciliation_status.rs
├── operational_health.rs
└── redaction.rs

src/verification/
├── mod.rs
├── invariant_verification.rs
├── observation_verification.rs
├── resource_balance_verification.rs
├── emission_inventory_verification.rs
├── carbon_claim_verification.rs
├── environmental_right_verification.rs
├── obligation_verification.rs
├── historical_verification.rs
├── reproducibility.rs
└── conformance_report.rs
```

An independent verifier shall be able to reconstruct an environmental calculation using its original observations, emission factors, boundaries, methodologies and assumptions.

Diagnostics shall not expose confidential environmental or organisational information.

### 71\. Vimbai Intelligence integration

Environmental shall provide deterministic domain knowledge to Vimbai Intelligence.

This capability shall not require artificial intelligence for fundamental operation.

Vimbai Intelligence should be able to identify:

| Detection                         | Example                                                                   |
| --------------------------------- | ------------------------------------------------------------------------- |
| Missing observations              | Electricity consumption recorded without applicable emissions information |
| Invalid quantities                | Incompatible measurement units                                            |
| Abnormal consumption              | Unexpected increase in water usage                                        |
| Duplicate environmental records   | Repeated import of the same meter reading                                 |
| Invalid environmental claims      | Carbon credit reported as retired without confirmation                    |
| Missing environmental obligations | Recorded contamination requiring obligation assessment                    |
| Expiring permits                  | Environmental licence approaching expiry                                  |
| Inconsistent methodology          | Different global warming potential versions combined improperly           |
| Unreconciled material flows       | Material inputs and outputs fail reconciliation                           |
| Stale environmental valuations    | Old resource valuations presented as current                              |
| Unverified restoration claims     | Project marked complete without ecological outcome evidence               |
| Potential greenwashing            | Unsupported claims of carbon neutrality                                   |
| Unusual environmental costs       | Restoration costs materially exceeding documented expectations            |

Intelligence shall explain the rules and evidence behind its findings.

It shall not automatically change financial records, retire credits or declare regulatory violations without appropriate authorisation and evidence.

### 72\. Machine-readable schemas

```text
schemas/
├── environmental-resource.schema.json
├── environmental-observation.schema.json
├── measurement.schema.json
├── methodology.schema.json
├── emission-factor.schema.json
├── emission-source.schema.json
├── emission-inventory.schema.json
├── carbon-stock.schema.json
├── carbon-credit-reference.schema.json
├── carbon-claim.schema.json
├── energy-balance.schema.json
├── water-balance.schema.json
├── material-flow.schema.json
├── biodiversity-observation.schema.json
├── ecosystem-condition.schema.json
├── environmental-right.schema.json
├── environmental-obligation.schema.json
├── environmental-project.schema.json
├── environmental-incident.schema.json
├── lifecycle-assessment.schema.json
├── sustainability-indicator.schema.json
├── environmental-target.schema.json
├── environmental-economic-account.schema.json
├── environmental-event.schema.json
├── accounting-fact.schema.json
├── reconciliation.schema.json
├── report.schema.json
└── verification-evidence.schema.json
```

Schemas shall use canonical Vimbai serialization contracts.

They shall preserve units, precision, currency identity, effective dates, methodology versions and observation status.

### 73\. Environmental reference data

```text
data/
├── classifications/
│   ├── environmental-resources/
│   ├── pollutants/
│   ├── waste/
│   ├── ecosystems/
│   ├── land-use/
│   ├── environmental-activities/
│   └── environmental-indicators/
│
├── emission-factors/
│   ├── international/
│   ├── national/
│   ├── regional/
│   ├── electricity/
│   ├── fuel/
│   ├── transportation/
│   ├── agriculture/
│   ├── industry/
│   ├── waste/
│   └── historical/
│
├── climate/
│   ├── global-warming-potentials/
│   ├── scenario-references/
│   └── methodology-references/
│
├── jurisdictions/
│   ├── africa/
│   ├── asia/
│   ├── europe/
│   ├── north-america/
│   ├── south-america/
│   └── oceania/
│
├── methodologies/
│   ├── emissions/
│   ├── water/
│   ├── energy/
│   ├── biodiversity/
│   ├── natural-capital/
│   ├── lifecycle-assessment/
│   └── environmental-economics/
│
├── templates/
│   ├── household/
│   ├── agriculture/
│   ├── mining/
│   ├── manufacturing/
│   ├── transportation/
│   ├── energy/
│   ├── financial-institutions/
│   └── government/
│
├── reference-calculations/
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

Reference data shall be versioned, authenticated and available offline where licensing permits.

Vimbai shall support all jurisdictions through extensible profiles. It must not claim complete global regulatory or scientific dataset coverage before those datasets have actually been collected and verified.

### 74\. Machine-readable component contracts

```text
contracts/
├── crate-contract.toml
├── capabilities.toml
├── dependencies.toml
├── invariants.toml
├── measurement.toml
├── precision.toml
├── methodologies.toml
├── reference-data.toml
├── persistence.toml
├── concurrency.toml
├── security.toml
├── privacy.toml
├── economic-events.toml
├── accounting-integration.toml
├── actuarial-integration.toml
├── statistics-integration.toml
├── valuation-integration.toml
├── interoperability.toml
├── synchronisation.toml
├── compatibility.toml
└── resource-budgets.toml
```

The exact formats must follow repository-wide contract conventions after reconciliation with applicable architecture documents and `AGENTS.md`.

### 75\. Complete architectural dependency boundaries

### Vimbai Environmental architecture

Common foundations

Currency

Units

Commodities

Calendar

Jurisdiction

Classification

Standards

Financial Instruments

Contracts

Economic Events

Market Data

Financial Mathematics

Statistics

Actuarial

Valuation

Environmental domain

Natural capital

Emissions

Carbon markets

Energy and water

Biodiversity

Resource management

Environmental rights

Environmental obligations

Environmental projects

Sustainability

Application orchestration

Assets

Liabilities

Ownership

Investment

Treasury

Risk

Insurance

Pensions

Taxation

Accounting

Recognition, measurement and financial reporting

Ledger Core

Trusted financial recording invariants

The arrows represent conceptual processing relationships rather than mandatory direct Cargo dependencies.

The Environmental crate may consume approved common foundations directly. Domain-to-domain operations shall be coordinated through application orchestration and approved shared contracts.

Integration directories in this design represent domain-specific ports, input mappings and evidence contracts, not independent implementations of the referenced domains.

### 76\. End-to-end environmental processing

### Example: A mining company incurs a rehabilitation obligation

1\. Record environmental disturbance

Environmental records land area, contamination and resource damage.

2\. Identify restoration requirements

Applicable environmental rules and permit conditions are evaluated.

3\. Determine physical restoration work

Required land treatment, waste removal and ecological restoration are documented.

4\. Estimate uncertain future costs

Costing, Statistics and Actuarial supply applicable estimates.

5\. Measure the obligation

Valuation and Financial Mathematics supply appropriate measurement capabilities.

6\. Determine accounting treatment

Accounting evaluates recognition and applicable financial measurement.

7\. Record financial consequences

Application orchestration coordinates storage and Ledger Core validation.

8\. Monitor restoration

Environmental records actual work and ecological outcomes.

9\. Reconcile and report

Environmental and financial positions remain linked and independently verifiable.

Each financially relevant event shall be processed when it occurs.

Users must not wait until the end of a reporting period for an authorised environmental expenditure or obligation to be reflected in the applicable financial records.

### 77\. Fundamental environmental invariants

| Invariant             | Requirement                                                                  |
| --------------------- | ---------------------------------------------------------------------------- |
| Identity              | Every environmental resource and observation is uniquely identifiable        |
| Scope                 | Records remain within authorised Book and organisational boundaries          |
| Measurement integrity | Quantities preserve their physical dimensions                                |
| Precision             | Monetary and physical precision remain distinct                              |
| Temporal integrity    | Observations retain measurement and effective dates                          |
| Methodology integrity | Calculations retain applicable methodology versions                          |
| Factor integrity      | Emission factors retain source and validity information                      |
| Historical integrity  | Previous reports remain reproducible                                         |
| Resource conservation | Physical balances reconcile within declared boundaries and tolerances        |
| Carbon integrity      | Credits cannot be knowingly counted or used twice within prohibited contexts |
| Claim integrity       | Environmental claims require appropriate evidence                            |
| Obligation integrity  | Environmental obligations cannot disappear through undocumented changes      |
| Accounting integrity  | Financial consequences reconcile with authoritative accounting records       |
| Idempotency           | Repeated requests cannot create duplicate effects                            |
| Security              | Unauthorised environmental operations are prevented                          |
| Privacy               | Sensitive environmental and organisational information is protected          |
| Recoverability        | Interrupted operations remain recoverable                                    |
| Explainability        | Material results can be independently examined                               |

### 78\. Universal deployment and scalability

The Environmental crate shall support every applicable Vimbai Book type.

| User or organisation       | Environmental capabilities                                       |
| -------------------------- | ---------------------------------------------------------------- |
| Personal                   | Energy use, water use, household-related environmental footprint |
| Household                  | Shared utilities, waste and resource efficiency                  |
| Community                  | Water resources, conservation and community projects             |
| Sole trader                | Fuel, materials, waste and environmental expenditure             |
| Farm                       | Soil, livestock, water and agricultural emissions                |
| Company                    | Environmental inventories, obligations and sustainability        |
| Mining organisation        | Extraction, contamination and rehabilitation                     |
| Manufacturer               | Material flows, energy and product lifecycle assessment          |
| Financial institution      | Financed emissions and environmental exposure                    |
| Pension fund               | Portfolio environmental information                              |
| Government                 | Environmental regulation and national resource accounts          |
| International organisation | Cross-border environmental programmes                            |

### 78.1 Resource management

The implementation shall support streaming observations, incremental aggregation, spatial partitioning, time-series partitioning, resumable calculations, configurable execution budgets, bounded memory usage, backpressure, workload isolation and deterministic parallel reductions where applicable.

A small offline device must not be required to load an entire national environmental dataset to calculate a household's electricity-related emissions.

Likewise, national-scale workloads must not be restricted by limits designed for household usage.

### 79\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── MEASUREMENT-MODEL.md
├── PRECISION-MODEL.md
├── TEMPORAL-MODEL.md
├── SPATIAL-MODEL.md
├── METHODOLOGY-MODEL.md
├── EMISSION-FACTORS.md
├── GREENHOUSE-GAS-INVENTORIES.md
├── CARBON-MARKETS.md
├── NATURAL-CAPITAL.md
├── ECOSYSTEM-ACCOUNTING.md
├── BIODIVERSITY.md
├── RESOURCE-MANAGEMENT.md
├── ENVIRONMENTAL-OBLIGATIONS.md
├── ENVIRONMENTAL-ECONOMICS.md
├── LIFECYCLE-ASSESSMENT.md
├── SUSTAINABILITY-REPORTING.md
├── REGULATORY-COMPLIANCE.md
├── ACTUARIAL-INTEGRATION.md
├── STATISTICS-INTEGRATION.md
├── VALUATION-INTEGRATION.md
├── ACCOUNTING-INTEGRATION.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
├── CONCURRENCY-MODEL.md
├── OFFLINE-MODEL.md
├── SYNCHRONISATION-MODEL.md
├── RECOVERY-MODEL.md
├── INTEROPERABILITY.md
├── MIGRATION.md
├── PERFORMANCE.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

### 79.1 Individual file design requirements

Every source file shall have an implementation contract covering its purpose, status, ownership, responsibilities, prohibited responsibilities, inputs, outputs, dependencies, algorithms, invariants, error semantics, precision, security, privacy, concurrency, resource behaviour, compatibility, testing and freeze criteria.

The comprehensive crate-level design shall not replace individual file-level design contracts.

### 80\. Testing architecture

```text
tests/
├── unit/
│   ├── resources.rs
│   ├── observations.rs
│   ├── measurements.rs
│   ├── methodologies.rs
│   ├── emissions.rs
│   ├── emission_factors.rs
│   ├── carbon.rs
│   ├── energy.rs
│   ├── water.rs
│   ├── biodiversity.rs
│   ├── waste.rs
│   ├── natural_capital.rs
│   ├── environmental_rights.rs
│   └── environmental_obligations.rs
│
├── conformance/
│   ├── greenhouse_gas_inventory.rs
│   ├── scope_2_methods.rs
│   ├── scope_3_categories.rs
│   ├── lifecycle_assessment.rs
│   ├── environmental_economic_accounts.rs
│   ├── measurement_dimensions.rs
│   ├── monetary_precision.rs
│   └── historical_methodologies.rs
│
├── integration/
│   ├── units.rs
│   ├── actuarial.rs
│   ├── statistics.rs
│   ├── valuation.rs
│   ├── assets.rs
│   ├── liabilities.rs
│   ├── ownership.rs
│   ├── investment.rs
│   ├── treasury.rs
│   ├── insurance.rs
│   ├── pensions.rs
│   ├── risk.rs
│   ├── taxation.rs
│   ├── accounting.rs
│   ├── ledger.rs
│   └── storage.rs
│
├── property/
│   ├── physical_conservation.rs
│   ├── resource_balance.rs
│   ├── dimensional_consistency.rs
│   ├── aggregation_consistency.rs
│   ├── carbon_serial_uniqueness.rs
│   ├── historical_reproducibility.rs
│   └── idempotency.rs
│
├── concurrency/
│   ├── concurrent_observations.rs
│   ├── duplicate_import.rs
│   ├── concurrent_credit_retirement.rs
│   ├── concurrent_permit_utilisation.rs
│   └── concurrent_obligation_revision.rs
│
├── security/
│   ├── cross_book_access.rs
│   ├── unauthorised_methodology_change.rs
│   ├── fabricated_emission_factor.rs
│   ├── fraudulent_carbon_claim.rs
│   └── sensitive_location_exposure.rs
│
├── offline/
│   ├── observation_capture.rs
│   ├── local_emission_calculation.rs
│   ├── factor_snapshot.rs
│   └── deferred_verification.rs
│
├── recovery/
│   ├── interrupted_import.rs
│   ├── interrupted_calculation.rs
│   ├── incomplete_registry_operation.rs
│   └── projection_rebuild.rs
│
├── migration/
│   ├── legacy_esg.rs
│   ├── missing_metric.rs
│   ├── missing_target.rs
│   ├── fabricated_rating.rs
│   └── historical_reconciliation.rs
│
├── end_to_end/
│   ├── household_environmental_book.rs
│   ├── agricultural_environmental_management.rs
│   ├── manufacturing_lifecycle.rs
│   ├── mining_rehabilitation.rs
│   ├── carbon_credit_lifecycle.rs
│   ├── corporate_emission_inventory.rs
│   ├── pension_fund_environmental_reporting.rs
│   ├── national_water_accounts.rs
│   └── national_natural_capital_accounts.rs
│
└── fixtures/
    ├── synthetic_observations/
    ├── emission_factors/
    ├── resource_balances/
    ├── environmental_projects/
    ├── carbon_registries/
    ├── methodologies/
    └── migration/
```

Cross-domain integration tests shall be hosted at the appropriate workspace or application integration layer where placing them inside Environmental would violate dependency boundaries.

### 81\. Performance benchmarks

```text
benches/
├── observation_ingestion.rs
├── observation_queries.rs
├── emission_calculation.rs
├── emission_aggregation.rs
├── factor_lookup.rs
├── resource_balance.rs
├── material_flow.rs
├── spatial_aggregation.rs
├── lifecycle_assessment.rs
├── carbon_registry_reconciliation.rs
├── historical_reconstruction.rs
├── environmental_reporting.rs
├── synchronisation.rs
└── national_environmental_accounts.rs
```

Benchmarks shall establish actual resource requirements and scalability.

Production readiness must be supported by measured evidence rather than architectural ambition alone.

### 82\. Implementation sequence

| Phase | Implementation scope                                       |
| ----- | ---------------------------------------------------------- |
| 1     | Complete repository source and dependency reconciliation   |
| 2     | Foundation contracts and environmental identifiers         |
| 3     | Measurement and observation infrastructure                 |
| 4     | Environmental boundaries and methodologies                 |
| 5     | Environmental resources and physical balances              |
| 6     | Emission factors and greenhouse gas inventories            |
| 7     | Energy and water                                           |
| 8     | Air, land, soil and pollution                              |
| 9     | Forests, oceans and biodiversity                           |
| 10    | Agriculture and mining                                     |
| 11    | Waste, materials and circular economy                      |
| 12    | Carbon stocks and removals                                 |
| 13    | Carbon markets and environmental claims                    |
| 14    | Natural capital and ecosystem services                     |
| 15    | Environmental rights and obligations                       |
| 16    | Environmental restoration and conservation                 |
| 17    | Environmental projects and incidents                       |
| 18    | Supply-chain environmental information                     |
| 19    | Product lifecycle assessment                               |
| 20    | Climate mitigation and adaptation                          |
| 21    | Sustainability indicators and targets                      |
| 22    | Environmental economics                                    |
| 23    | Public-sector and international environmental accounts     |
| 24    | Actuarial, Statistics and Valuation integration            |
| 25    | Specialist domain integrations                             |
| 26    | Accounting and economic event integration                  |
| 27    | Continuous reporting and reconciliation                    |
| 28    | Security, privacy and concurrency                          |
| 29    | Offline operation, synchronisation and recovery            |
| 30    | Legacy migration and compatibility                         |
| 31    | Conformance and end-to-end testing                         |
| 32    | Performance validation and production readiness assessment |

Each implementation phase must deliver complete working behaviour rather than empty modules, fabricated results or placeholder functions.

### 83\. D4 design readiness criteria

### D4 design review checklist

0/19

Complete existing environmental source and consumer audit

Reconcile existing ESG reporting implementation

Reconcile biological asset and inventory responsibilities

Review environmental provision accounting semantics

Verify applicable AGENTS.md and architecture requirements

Approve dependency graph and domain ownership boundaries

Specify individual source file implementation contracts

Approve measurement and precision contracts

Approve environmental methodology and factor contracts

Approve carbon instrument and claim integrity contracts

Approve Actuarial and Statistics integration

Approve Accounting and Ledger Core integration

Specify storage, concurrency and idempotency requirements

Complete security and privacy threat models

Specify offline and synchronisation behaviour

Approve migration and backward compatibility

Establish conformance fixtures and acceptance criteria

Establish performance and resource budgets

Resolve outstanding architectural decisions

Review checklist only. Checking these items does not independently establish D4 certification.

### 84\. What must never be duplicated inside Environmental

| Prohibited duplication                  | Authoritative component    |
| --------------------------------------- | -------------------------- |
| Financial ledger                        | Ledger Core and Accounting |
| Double-entry validation                 | Ledger Core                |
| Financial hash chains                   | Ledger Core                |
| Journal reversals                       | Ledger Core                |
| Monetary arithmetic                     | Common Money               |
| Currency registry                       | Currency                   |
| Measurement unit registry               | Units                      |
| Commodity definitions                   | Commodities                |
| General financial instruments           | Financial Instruments      |
| Calendar mathematics                    | Calendar                   |
| Global jurisdiction registry            | Jurisdiction               |
| General standards registry              | Standards                  |
| Statistical mathematics                 | Statistics                 |
| Actuarial mathematics                   | Actuarial                  |
| General valuation models                | Valuation                  |
| Market price infrastructure             | Market Data                |
| Interest and discount mathematics       | Financial Mathematics      |
| General contractual semantics           | Contracts                  |
| Universal economic event infrastructure | Economic Events            |
| General asset register                  | Assets                     |
| General liability register              | Liabilities                |
| General ownership registry              | Ownership                  |
| Investment portfolio engine             | Investment                 |
| Cash and funding engine                 | Treasury                   |
| Insurance underwriting and claims       | Insurance                  |
| Pension administration                  | Pensions                   |
| General risk management                 | Risk                       |
| Taxation engine                         | Taxation                   |
| Product costing engine                  | Costing                    |
| Financial accounting engine             | Accounting                 |
| General reporting engine                | Reporting                  |
| General audit engine                    | Audit                      |
| General workflow engine                 | Workflow                   |
| Authentication and authorisation        | Identity and Security      |
| Database engines                        | Storage                    |
| Replication and synchronisation engine  | Synchronisation            |
| OCR and document recognition            | Multimodal and OCR+        |

Environmental shall consume these capabilities without absorbing their authoritative responsibilities.

### 85\. Final architectural objective

Vimbai Environmental shall enable the recording, measurement, analysis, administration and verification of environmental activities throughout the global economy.

It shall make Vimbai capable of representing not only money, financial instruments, assets and liabilities, but also the physical resources and environmental systems upon which economic activity depends.

The architecture shall preserve the following distinctions:

Environmental manages environmental resources, activities, impacts and obligations.

Units defines physical measurement.

Statistics provides statistical mathematics.

Actuarial evaluates applicable uncertain future financial consequences.

Valuation provides economic measurement models.

Assets and Liabilities manage applicable economic positions.

Accounting determines financial recognition.

Ledger Core protects authoritative financial recording invariants.

Together, these capabilities shall allow Vimbai to support financial, economic and environmental administration without becoming a carbon exchange, environmental certification authority, financial custodian or compulsory centralised environmental database.

### 86\. Completion of the 24-component expansion design

With this Environmental design, all previously discussed fifteen common foundations and nine specialist domains have received crate-level design proposals.

### Vimbai economic infrastructure expansion

### 24 / 24

Crate-level design proposals drafted

Common foundations

### 15 / 15

Specialist domains

### 9 / 9

Design documents verified in repository

23 / 24

Environmental design drafted here

Design coverage is not equivalent to implementation or D4 readiness.

### Common foundations

| No. | Crate                         | Design present in repository |
| --- | ----------------------------- | ---------------------------- |
| 1   | common/currency/              | Yes                          |
| 2   | common/financial_instruments/ | Yes                          |
| 3   | common/units/                 | Yes                          |
| 4   | common/commodities/           | Yes                          |
| 5   | common/jurisdiction/          | Yes                          |
| 6   | common/calendar/              | Yes                          |
| 7   | common/classification/        | Yes                          |
| 8   | common/standards/             | Yes                          |
| 9   | common/market_data/           | Yes                          |
| 10  | common/valuation/             | Yes                          |
| 11  | common/financial_math/        | Yes                          |
| 12  | common/actuarial/             | Yes                          |
| 13  | common/economic_events/       | Yes                          |
| 14  | common/contracts/             | Yes                          |
| 15  | common/statistics/            | Yes                          |

### Specialist domains

| No. | Crate                  | Design status |
| --- | ---------------------- | ------------- |
| 16  | domains/assets/        | Present       |
| 17  | domains/liabilities/   | Present       |
| 18  | domains/ownership/     | Present       |
| 19  | domains/investment/    | Present       |
| 20  | domains/treasury/      | Present       |
| 21  | domains/risk/          | Present       |
| 22  | domains/insurance/     | Present       |
| 23  | domains/pensions/      | Present       |
| 24  | domains/environmental/ | Drafted above |

### 87\. Current verification and readiness status

| Assessment                                | Status                                       |
| ----------------------------------------- | -------------------------------------------- |
| Complete domain directory inventory       | Verified                                     |
| Complete calculations directory inventory | Verified                                     |
| Common foundation design inventory        | Verified                                     |
| Existing Environmental directory          | Absent at inspected commit                   |
| Existing ESG implementation               | Partially inspected                          |
| Existing biological asset implementation  | Partially inspected                          |
| Existing provisions implementation        | Partially inspected                          |
| Existing inventory implementation         | Partially inspected                          |
| Actuarial design document                 | Verified present; opening sections inspected |
| Units design document                     | Verified present; opening sections inspected |
| Assets design document                    | Verified present; opening sections inspected |
| Ledger Core public module definitions     | Inspected                                    |
| Proposed Environmental architecture       | Specified                                    |
| Complete source and consumer audit        | Outstanding                                  |
| Individual file design contracts          | Outstanding                                  |
| D4 certification                          | Not yet achieved                             |
| Rust implementation                       | Not performed                                |
| Repository modifications                  | None                                         |

Final design decision: Introduce `rust/crates/domains/environmental/` as an independent specialist domain, expand and reconcile existing environmental functionality, and preserve the authoritative responsibilities of the other 23 proposed components and existing Vimbai infrastructure.



## Candidate 117: archive-exact Environmental requirements and historical NotRun acceptance

The pinned predecessor remains byte-exact above. The following is design provenance only. No source implementation, live financial acts or qualified acceptance runs are supplied. Historical fixtures are proposed NotRun.

### Ownership

This file owns environmental metric and process evidence.

### Does not own

This file does not own Book permission, journal approval or settlement.

### Invariants

Revision 69 source evidence: Pinned source rust/crates/domains/environmental/ENVIRONMENTAL-DESIGN.md (blob e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39): The pinned Environmental tree has a master design but no compiled crate. It explicitly distinguishes measured, below detection limit and missing observations.

Required behavior: Keep method, observation kind, coverage and assurance independent and reproducible across revisions.

Revision 54 source observation at 2187ba166dcc (blob e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39): This pinned directory contains a design but no Rust implementation.

Proposed protected behavior: Use observation IDs, versioned boundary/unit/factor references and cut completeness; distinguish declared, estimated, verified and missing quantities, never authorize a ledger effect.

Revision 52 source observation at 2187ba166dcc (blob e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39): Environmental directory contains design only.
Proposed readiness behavior: Observe measured waste/material use and qualified conversion factors; modeled savings are not audited emission proof.

### Integration

```text
authorized operational facts and source evidence
   ↓
environmental metric and process evidence
   ↓
qualified operation, costing and accounting owners
```

### Scalability

No semantic limit is imposed on eligible lots, equipment, jobs or measured outputs. Enforce scoped resource budgets.

### Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

### Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

### Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

### Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

### Testing

Proposed acceptance IDs ASX10, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP02, OP04, OP11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

EC69-01 (NotRun): A site records exact zero, missing data and a result below its detection limit for distinct periods. Expected: Keep all three distinct in storage and reports; missing scope remains unverified and censored data preserves threshold. EC69-02 (NotRun): A factor is corrected in March for an activity observed in January, after original report issue. Expected: Original report remains reproducible; restatement references new version and both recorded and effective dates. EC69-06 (NotRun): A report covers two facilities; one has unresolved gaps despite a valid report checksum. Expected: Completeness records missing facility, and no independent assurance claim is emitted from valid checksums alone.


---



### Revision 69: Recovery evidence

Pinned source rust/crates/domains/environmental/ENVIRONMENTAL-DESIGN.md (blob e6bbc5f2d4d874449991cffec3e4f2b1b2afaf39): The pinned Environmental tree has a master design but no compiled crate. It explicitly distinguishes measured, below detection limit and missing observations.

Proposed: Keep method, observation kind, coverage and assurance independent and reproducible across revisions.

Acceptance: EC69-01 (NotRun): A site records exact zero, missing data and a result below its detection limit for distinct periods. Expected: Keep all three distinct in storage and reports; missing scope remains unverified and censored data preserves threshold. EC69-02 (NotRun): A factor is corrected in March for an activity observed in January, after original report issue. Expected: Original report remains reproducible; restatement references new version and both recorded and effective dates. EC69-06 (NotRun): A report covers two facilities; one has unresolved gaps despite a valid report checksum. Expected: Completeness records missing facility, and no independent assurance claim is emitted from valid checksums alone.

### Revision 69: Observations, factor selection and inventory editions

**Observation contract.** A measurement binds `(tenant, book, facility, reporting_boundary_revision, source_id, observed_interval, recorded_cut, observation_revision, dimension, unit, observation_kind, evidence_ref)`. Represent measured exact zero, Missing, BelowDetectionLimit(threshold and method), Estimated and Disputed explicitly. A verified source digest is evidence of integrity only. Coverage is tested separately against the complete boundary inventory. For a partly covered date range, either produce a labeled partial result with gaps or reject qualification.

**Factor resolution and exact reporting.** Select by pinned activity type, geography, methodology, period, unit and qualified source. Reject material ambiguity at equal priority, missing scope or incompatible dimensions. Respect effective and recorded cuts; publish later corrections as linked editions. For a synthetic 100 kWh sample with 0.40 kg/kWh original and 0.35 kg/kWh revised factors, preserve 40 kg and 35 kg and the exact input identities. A warming-equivalent result additionally needs the gas and independently identified conversion method and horizon. Do not add location and market totals together. Deduplicate within the scoped inventory, not globally across organizations.

**Evidence and owner boundaries.** Preserve observation, factor, calculation receipt, report generation, publication and independent assurance as separate records. Accounting owns financial recognition, shared Units owns unit arithmetic, and Audit/qualified external roles own assurance. Use scoped evidence references where protected customer, facility or supplier material is needed. During migration, prove record and facility identities, scope mappings and receipt/link correctness, not just matching counts. This owner tree is design-only at the pin.
