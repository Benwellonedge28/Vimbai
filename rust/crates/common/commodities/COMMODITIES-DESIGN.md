**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Commodities Infrastructure

### Comprehensive design document for `common/commodities/`

The proposed `vimbai_commodities` crate shall become Vimbai's authoritative common foundation for commodity identities, classifications, specifications, grades, qualities, origins, physical characteristics, commercial definitions, historical reference data and international commodity standards.

Vimbai shall support commodities from every country, territory, industry and economic system, including internationally traded commodities, locally traded agricultural products, natural resources, industrial materials, energy resources, recycled materials and traditionally recognised commodities.

The architecture must accommodate everyone from an individual farmer selling maize to multinational mining companies, commodity exchanges, governments and international organisations.

The Commodities crate must accomplish this without duplicating Currency, Money, Units, Financial Instruments, Assets, Inventory, Costing, Accounting, Ledger Core or other existing components.

### 1\. Repository verification

I accessed the actual Vimbai repository and inspected the current common directory.

| Property                | Repository information                   |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Inspected commit        | f54657152668fa897240979147a642a45b78ade8 |
| Proposed directory      | rust/crates/common/commodities/          |
| Proposed package        | vimbai_commodities                       |
| Architecture layer      | Common foundation                        |
| Language                | Safe Rust                                |
| Target design readiness | D4                                       |
| Proposed document       | COMMODITIES-DESIGN.md                    |

### 1.1 Verified existing common directory

```text
rust/crates/common/
├── Cargo.toml
├── currency/
│   └── CURRENCY-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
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

The Currency, Financial Instruments and Units design documents are present in the inspected repository.

However, there is currently no `commodities/` directory under `common/`. The three preceding specialist foundations also currently contain design documents rather than independent Rust implementations at these paths.

The Commodities crate must therefore be introduced as a new foundation, with its dependencies reconciled against both existing source code and the preceding architectural designs.

[Inspect the verified common directory](https://github.com/Benwellonedge28/Vimbai/tree/f54657152668fa897240979147a642a45b78ade8/rust/crates/common).

### 1.2 Verified existing implementation

The source inspection establishes the following boundaries.

| Existing component                                    | Verified finding                                                                      | Commodities integration                                                                  |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| common/Cargo.toml                                     | Existing vimbai_common package uses Serde, Serde JSON and BigDecimal                  | Reconcile shared primitives without introducing incompatible numeric types               |
| domains/assets/src/inventory.rs                       | Purchases, sales, quantities, prices and inventory valuation currently use f64        | Introduce commodity references and typed quantities while preserving inventory ownership |
| domains/accounting/src/measures.rs                    | Data-driven book-specific financial measures                                          | Consume commodity-related measurements without duplicating reporting                     |
| kernel/ledger-core/src/lib.rs                         | Exposes double-entry validation, hash-chain integrity, reversal and analytics modules | Preserve the existing ledger kernel                                                      |
| common/units/UNITS-DESIGN.md                          | Defines the proposed universal measurement foundation                                 | Reuse quantity, dimension and conversion contracts                                       |
| common/financial_instruments/FINANCIAL-INSTRUMENTS.md | Defines the proposed financial instrument foundation                                  | Separate physical commodities from financial claims and contracts                        |
| common/currency/CURRENCY-DESIGN.md                    | Defines the proposed universal currency foundation                                    | Separate commodities from monetary denominations                                         |
| AGENTS.md                                             | Establishes repository-wide engineering and governance requirements                   | Reconcile all normative specifications before implementation                             |

### 1.3 Existing inventory representation

The inspected inventory source contains:

```rust
pub struct Purchase {
    pub date: String,
    pub quantity: f64,
    pub unit_cost: f64,
}

pub struct Sale {
    pub quantity: f64,
    pub unit_price: f64,
}
```

These structures do not independently identify the commodity, grade, quality specification or measurement unit associated with a purchase or sale.

The proposed Commodities crate shall provide commodity identity and specification contracts. The Units crate shall provide typed quantities, while Money shall provide exact monetary representation.

The existing inventory valuation algorithms shall remain outside the Commodities crate.

### 1.4 Verified repository sources

* [Inventory implementation](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/domains/assets/src/inventory.rs)

* [Accounting measures](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/domains/accounting/src/measures.rs)

* [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/kernel/ledger-core/src/lib.rs)

* [Units design](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/rust/crates/common/units/UNITS-DESIGN.md)

* [Repository governance](https://github.com/Benwellonedge28/Vimbai/blob/f54657152668fa897240979147a642a45b78ade8/AGENTS.md)

The source excerpts and directory inspection support the proposed architecture. Complete repository-wide consumer discovery and full reconciliation of the preceding design documents remain outstanding. This specification is not yet a certified D4 design.

### 2\. Institutional purpose

The Commodities crate shall provide a universal, extensible and independently verifiable representation of commodities throughout Vimbai.

Introducing a new commodity, commodity grade, commercial specification or national classification must not require rewriting Accounting, Inventory, Ledger Core or the entire Vimbai system.

### 2.1 Fundamental objectives

| Objective            | Requirement                                                        |
| -------------------- | ------------------------------------------------------------------ |
| Universal coverage   | Support commodities worldwide                                      |
| Extensibility        | Register new commodities through validated data                    |
| Neutrality           | No geographical or economic exclusion from the reference catalogue |
| Correctness          | Preserve commodity identity and characteristics                    |
| Interoperability     | Support international classification systems                       |
| Historical integrity | Preserve previous definitions and classifications                  |
| Offline-first        | Operate without internet connectivity                              |
| Sovereignty          | Support independently managed registries                           |
| Scalability          | No arbitrary hardcoded commodity-count limits                      |
| Determinism          | Reproducible identification and validation                         |
| Security             | Authenticated reference-data updates                               |
| Modularity           | No duplication of other crates                                     |
| Localisation         | Support regional names and languages                               |
| Traceability         | Preserve definition provenance                                     |
| Accessibility        | Commodity recognition independent of subscriptions                 |
| Longevity            | Support future commodities and classification systems              |

### 3\. Architectural boundaries

The Commodities crate shall answer questions such as:

* What commodity is this?

* How is it classified?

* What grade and specification does it represent?

* What physical characteristics define it?

* Which measurement units are applicable?

* Are two commodity specifications commercially equivalent?

* What historical definition was applicable?

* Which authoritative source established its classification?

It shall not determine how much inventory an organisation owns, how much a commodity is worth or how its purchase should be accounted for.

### 3.1 Responsibility ownership

| Responsibility                   | Owning component                      |
| -------------------------------- | ------------------------------------- |
| Commodity identity               | Commodities                           |
| Commodity classification         | Commodities                           |
| Commodity specifications         | Commodities                           |
| Commodity grades                 | Commodities                           |
| Quality reference definitions    | Commodities                           |
| Physical characteristics         | Commodities                           |
| Commodity equivalence rules      | Commodities                           |
| Historical commodity definitions | Commodities                           |
| Physical quantities              | Units                                 |
| Unit conversions                 | Units                                 |
| Currency identity                | Currency                              |
| Exact monetary arithmetic        | Money                                 |
| Exchange rates                   | FX                                    |
| Commodity futures and options    | Financial Instruments                 |
| Commodity-backed securities      | Financial Instruments                 |
| Market prices                    | Market-data infrastructure            |
| Commodity valuation              | Applicable valuation components       |
| Product catalogues               | Product-owning domain                 |
| Actual inventory holdings        | Assets / Inventory                    |
| Stock movements                  | Inventory                             |
| Warehouse operations             | Warehouse-owning domain               |
| Production and processing        | Manufacturing-owning domain           |
| Production costs                 | Costing                               |
| Tax calculations                 | Tax                                   |
| Customs duties                   | Applicable customs and tax components |
| Financial recognition            | Accounting                            |
| Journal integrity                | Ledger Core                           |
| Authentication and authorisation | Security, Identity, RBAC and ABAC     |
| Persistent storage               | Storage infrastructure                |
| Registry distribution            | Synchronisation infrastructure        |

Components whose existence has not been verified are responsibility boundaries, not assertions that corresponding crates already exist.

### 3.2 Conceptual architecture

Proposed dependency architecture. Final Cargo dependencies require workspace reconciliation.

### 3.3 Prohibited responsibilities

The Commodities crate must not implement commodity exchanges, brokerage, trading execution, payment processing, inventory balances, accounting journals, warehouse management, price forecasting, production scheduling, insurance, customs clearance or physical delivery operations.

It provides the foundational definitions required by those activities.

### 4\. Universal commodity coverage

Vimbai must not restrict commodity support to internationally traded resources such as gold, crude oil, wheat and maize.

It must accommodate documented commodities traded within local communities, informal markets, agricultural economies, industrial supply chains and international markets.

### 4.1 Commodity classification families

Agriculture

Grains, crops, fibres, oilseeds and agricultural materials

Livestock and animal products

Live animals, meat, milk, eggs, hides and wool

Mining and minerals

Ores, precious metals, industrial minerals and gemstones

Energy

Petroleum, natural gas, coal, electricity and biofuels

Forestry

Timber, pulp, wood products and natural resins

Marine resources

Fish, seafood, seaweed and aquaculture commodities

Industrial materials

Metals, chemicals, plastics, cement and industrial feedstocks

Recycled materials

Scrap metals, recovered paper, plastics and reclaimed materials

Water resources

Bulk water and defined water-quality categories

Environmental reference commodities

Physical environmental resources and references to environmental instruments

Custom commodities

Local, regional, traditional and organisation-specific definitions

These categories must be data-driven and extensible rather than an exhaustive hardcoded Rust enumeration.

### 5\. Agricultural commodities

### 5.1 Grains and cereals

| Commodity family | Examples                                  |
| ---------------- | ----------------------------------------- |
| Maize            | White maize, yellow maize, popcorn maize  |
| Wheat            | Durum, hard wheat, soft wheat             |
| Rice             | Paddy, brown, milled and specialty rice   |
| Barley           | Feed and malting barley                   |
| Sorghum          | Grain and industrial sorghum              |
| Millet           | Pearl, finger and other millet varieties  |
| Oats             | Feed and food-grade oats                  |
| Rye              | Food and industrial rye                   |
| Other cereals    | Teff, fonio and locally recognised grains |

### 5.2 Oilseeds and vegetable oils

Soybeans, sunflower seeds, groundnuts, sesame, rapeseed, cottonseed, palm products, coconut products, linseed, castor seeds and other documented oil-bearing crops.

### 5.3 Pulses and legumes

Beans, peas, lentils, chickpeas, cowpeas, pigeon peas, bambara groundnuts and other internationally or locally recognised legumes.

### 5.4 Commercial crops

Coffee, tea, cocoa, tobacco, sugarcane, sugar beet, cotton, rubber, sisal, hemp fibre, flax and other commercial agricultural materials.

### 5.5 Roots, tubers and horticulture

Potatoes, sweet potatoes, cassava, yams, taro, vegetables, fruits, nuts, spices, herbs and other agricultural products traded as commodities.

### 5.6 Agricultural inputs

Fertilisers, agricultural lime, seeds, animal feed, feed ingredients, soil amendments and other standardised agricultural materials.

The Commodities crate identifies and defines these materials. Agricultural production, crop management, input application and regulatory enforcement remain outside its scope.

### 6\. Livestock and animal commodities

| Category           | Examples                                              |
| ------------------ | ----------------------------------------------------- |
| Livestock          | Cattle, goats, sheep, pigs, poultry                   |
| Other livestock    | Camels, buffalo, alpacas and regional livestock       |
| Meat               | Beef, pork, lamb, goat meat and poultry meat          |
| Dairy              | Raw milk, milk powder, butter and bulk dairy products |
| Eggs               | Commercial egg grades                                 |
| Animal fibres      | Wool, mohair and other fibres                         |
| Hides and skins    | Raw and processed hides                               |
| Animal by-products | Tallow, rendered fats and bone-derived materials      |
| Apiculture         | Honey, beeswax and related materials                  |

Actual animals, herds, ownership, veterinary records and biological-asset valuations must remain in the appropriate business domains.

### 7\. Metals, mining and mineral commodities

### 7.1 Precious metals

Gold, silver, platinum, palladium, rhodium, iridium, ruthenium and osmium.

### 7.2 Industrial and base metals

Copper, aluminium, iron, zinc, lead, nickel, tin, manganese, chromium, cobalt, titanium, magnesium and other documented metals.

### 7.3 Battery and technology materials

Lithium-bearing materials, graphite, nickel compounds, cobalt compounds, manganese compounds, silicon materials and rare-earth elements.

### 7.4 Ores and concentrates

Iron ore, copper ore, copper concentrate, gold ore, chrome ore, nickel ore, bauxite, lithium concentrate, phosphate rock and other mineral-bearing materials.

### 7.5 Industrial minerals

Limestone, gypsum, silica, salt, kaolin, bentonite, talc, mica, feldspar, barite, fluorite and other industrial minerals.

### 7.6 Gemstones

Diamonds, emeralds, rubies, sapphires, garnets, opals, amethysts and other documented gemstones.

Gemstone identity must support variety, treatment, origin, quality classification and applicable certification references.

Individual gemstone ownership and appraisal must remain outside the crate.

### 7.7 Specialised mineral materials

The reference architecture shall accommodate documented nuclear materials, strategic minerals and other regulated materials.

Recognition in the catalogue does not constitute permission to possess, purchase, transport or trade them. Applicable restrictions must be enforced by the responsible security, regulatory and business components.

### 8\. Energy commodities

| Category           | Examples                                              |
| ------------------ | ----------------------------------------------------- |
| Crude petroleum    | Light, heavy, sweet and sour crude                    |
| Refined fuels      | Petrol, diesel, kerosene, jet fuel                    |
| Petroleum products | Fuel oil, bitumen, lubricating feedstocks             |
| Natural gas        | Pipeline gas, LNG, CNG                                |
| Petroleum gases    | Propane, butane, LPG                                  |
| Coal               | Lignite, sub-bituminous, bituminous, anthracite       |
| Solid fuels        | Coke, charcoal, biomass pellets                       |
| Biofuels           | Ethanol, biodiesel, biogas                            |
| Hydrogen           | Hydrogen with documented production attributes        |
| Electricity        | Electrical energy with delivery and origin attributes |
| Thermal energy     | Commercial heat and steam supplies                    |

Energy commodity definitions must distinguish physical characteristics, production methods, delivery conditions and applicable quality specifications.

Electricity delivery contracts, renewable energy certificates and energy derivatives are separate contractual or financial instruments.

### 9\. Forestry and marine commodities

### 9.1 Forestry

Logs, sawn timber, hardwood, softwood, wood chips, pulpwood, paper pulp, cork, bamboo, natural resins, fuelwood and other forestry materials.

Relevant specifications include species, moisture content, dimensions, treatment, strength grade and documented origin.

### 9.2 Fisheries and marine resources

Fresh fish, frozen fish, shellfish, crustaceans, molluscs, fishmeal, fish oil, seaweed, algae and aquaculture products.

Relevant specifications include species, processing state, size classification, preservation method, catch or production origin and quality attributes.

### 10\. Industrial and manufacturing commodities

| Family                   | Examples                                                     |
| ------------------------ | ------------------------------------------------------------ |
| Construction materials   | Cement, sand, aggregates, gravel, lime                       |
| Ferrous materials        | Steel billets, slabs, coils and standard steel grades        |
| Nonferrous materials     | Aluminium ingots, copper cathodes and alloys                 |
| Chemicals                | Industrial acids, alkalis, solvents and feedstocks           |
| Polymers                 | Polyethylene, polypropylene, PVC and other resins            |
| Textiles                 | Cotton fibre, wool, polyester and standardised yarn          |
| Paper materials          | Pulp, recovered paper and bulk paper grades                  |
| Glass materials          | Silica, cullet and bulk glass                                |
| Rubber                   | Natural and synthetic rubber                                 |
| Pharmaceutical materials | Standardised bulk ingredients and excipients                 |
| Electronic materials     | Semiconductor feedstocks and industrial electronic materials |
| Packaging materials      | Standardised paper, plastic, metal and glass materials       |

The crate shall distinguish commodity-grade industrial materials from individual manufactured products, branded retail products and unique assets.

### 11\. Recycled and circular-economy commodities

Vimbai shall support:

* Ferrous and nonferrous scrap.

* Recovered plastics and polymers.

* Recovered paper and cardboard.

* Recycled glass.

* Reclaimed construction materials.

* Recovered textiles.

* Recovered battery materials.

* Reprocessed industrial feedstocks.

* Organic waste and compost materials.

* Other secondary raw materials.

The commodity definition shall support contamination limits, recovered-material content, processing state, grade and quality specifications.

Waste collection, recycling operations, environmental reporting and waste-treatment costs remain outside this crate.

### 12\. Water and environmental commodities

The architecture shall support physical water resources, including potable water, industrial water, irrigation water, reclaimed water and bulk water supplies.

Water quality specifications may reference mineral content, salinity, purity and applicable standards.

Environmental assets and instruments require careful separation.

| Representation                | Owning component                               |
| ----------------------------- | ---------------------------------------------- |
| Physical water                | Commodities                                    |
| Physical biomass              | Commodities                                    |
| Physical greenhouse gas       | Commodities, where applicable                  |
| Mass of CO₂ equivalent        | Units                                          |
| Emissions calculations        | Environmental calculation infrastructure       |
| Carbon credit identity        | Applicable environmental instrument foundation |
| Emissions allowance           | Applicable instrument foundation               |
| Renewable energy certificate  | Applicable instrument foundation               |
| Carbon credit ownership       | Relevant business domain                       |
| Environmental asset valuation | Accounting and valuation components            |

A tonne of physical carbon dioxide is not the same thing as a carbon credit representing one tonne of CO₂ equivalent.

### 13\. Comprehensive proposed directory structure

The following structure expands the verified common foundation with a dedicated Commodities crate.

All files below are proposed implementation targets, not existing source files.

```text
rust/crates/common/commodities/
│
├── Cargo.toml
├── README.md
├── COMMODITIES-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── commodity_id.rs
│   │   ├── definition_id.rs
│   │   ├── classification_id.rs
│   │   ├── specification_id.rs
│   │   ├── grade_id.rs
│   │   ├── variety_id.rs
│   │   ├── namespace.rs
│   │   ├── external_identifier.rs
│   │   ├── canonical_identity.rs
│   │   ├── identity_resolution.rs
│   │   └── collision.rs
│   │
│   ├── definition/
│   │   ├── mod.rs
│   │   ├── commodity.rs
│   │   ├── commodity_kind.rs
│   │   ├── commodity_definition.rs
│   │   ├── commodity_name.rs
│   │   ├── commodity_alias.rs
│   │   ├── commodity_description.rs
│   │   ├── definition_version.rs
│   │   ├── definition_status.rs
│   │   ├── effective_period.rs
│   │   ├── relationship.rs
│   │   └── extensions.rs
│   │
│   ├── classification/
│   │   ├── mod.rs
│   │   ├── classification.rs
│   │   ├── classification_system.rs
│   │   ├── classification_node.rs
│   │   ├── classification_graph.rs
│   │   ├── hierarchy.rs
│   │   ├── membership.rs
│   │   ├── cross_reference.rs
│   │   ├── classification_mapping.rs
│   │   ├── classification_version.rs
│   │   └── validation.rs
│   │
│   ├── categories/
│   │   ├── mod.rs
│   │   │
│   │   ├── agriculture/
│   │   │   ├── mod.rs
│   │   │   ├── crop_definition.rs
│   │   │   ├── crop_variety.rs
│   │   │   ├── crop_grade.rs
│   │   │   ├── harvest_attributes.rs
│   │   │   ├── cereals/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── specification.rs
│   │   │   │   └── quality_profile.rs
│   │   │   ├── oilseeds/
│   │   │   │   ├── mod.rs
│   │   │   │   └── specification.rs
│   │   │   ├── pulses/
│   │   │   │   ├── mod.rs
│   │   │   │   └── specification.rs
│   │   │   ├── commercial_crops/
│   │   │   ├── roots_and_tubers/
│   │   │   ├── horticulture/
│   │   │   ├── spices_and_herbs/
│   │   │   ├── agricultural_inputs/
│   │   │   └── processed_agricultural/
│   │   │
│   │   ├── livestock/
│   │   │   ├── mod.rs
│   │   │   ├── species_reference.rs
│   │   │   ├── livestock_class.rs
│   │   │   ├── livestock_grade.rs
│   │   │   ├── live_animals/
│   │   │   ├── meat/
│   │   │   ├── dairy/
│   │   │   ├── eggs/
│   │   │   ├── animal_fibres/
│   │   │   ├── hides_and_skins/
│   │   │   └── animal_byproducts/
│   │   │
│   │   ├── metals/
│   │   │   ├── mod.rs
│   │   │   ├── metal_definition.rs
│   │   │   ├── metal_grade.rs
│   │   │   ├── metal_form.rs
│   │   │   ├── precious/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── purity_specification.rs
│   │   │   │   └── fineness.rs
│   │   │   ├── base_metals/
│   │   │   ├── ferrous/
│   │   │   ├── nonferrous/
│   │   │   ├── rare_earth/
│   │   │   ├── alloys/
│   │   │   └── technology_materials/
│   │   │
│   │   ├── minerals/
│   │   │   ├── mod.rs
│   │   │   ├── mineral_definition.rs
│   │   │   ├── mineral_composition.rs
│   │   │   ├── mineral_grade.rs
│   │   │   ├── ores/
│   │   │   ├── concentrates/
│   │   │   ├── industrial_minerals/
│   │   │   ├── battery_minerals/
│   │   │   ├── gemstones/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── gemstone_kind.rs
│   │   │   │   ├── quality_attributes.rs
│   │   │   │   └── treatment_reference.rs
│   │   │   └── specialised_materials/
│   │   │
│   │   ├── energy/
│   │   │   ├── mod.rs
│   │   │   ├── energy_commodity.rs
│   │   │   ├── energy_content.rs
│   │   │   ├── delivery_attributes.rs
│   │   │   ├── petroleum/
│   │   │   │   ├── mod.rs
│   │   │   │   ├── crude_grade.rs
│   │   │   │   ├── api_gravity_reference.rs
│   │   │   │   └── sulfur_specification.rs
│   │   │   ├── refined_fuels/
│   │   │   ├── natural_gas/
│   │   │   ├── petroleum_gases/
│   │   │   ├── coal/
│   │   │   ├── biomass/
│   │   │   ├── biofuels/
│   │   │   ├── hydrogen/
│   │   │   ├── electricity/
│   │   │   └── thermal_energy/
│   │   │
│   │   ├── forestry/
│   │   │   ├── mod.rs
│   │   │   ├── species_reference.rs
│   │   │   ├── timber_grade.rs
│   │   │   ├── timber_form.rs
│   │   │   ├── timber/
│   │   │   ├── pulp/
│   │   │   ├── bamboo/
│   │   │   └── natural_resins/
│   │   │
│   │   ├── marine/
│   │   │   ├── mod.rs
│   │   │   ├── species_reference.rs
│   │   │   ├── marine_grade.rs
│   │   │   ├── fish/
│   │   │   ├── seafood/
│   │   │   ├── aquaculture/
│   │   │   └── marine_materials/
│   │   │
│   │   ├── industrial/
│   │   │   ├── mod.rs
│   │   │   ├── material_specification.rs
│   │   │   ├── construction/
│   │   │   ├── chemicals/
│   │   │   ├── polymers/
│   │   │   ├── textiles/
│   │   │   ├── rubber/
│   │   │   ├── paper/
│   │   │   ├── glass/
│   │   │   ├── pharmaceutical_materials/
│   │   │   └── electronic_materials/
│   │   │
│   │   ├── recycled/
│   │   │   ├── mod.rs
│   │   │   ├── recovered_material.rs
│   │   │   ├── recycled_grade.rs
│   │   │   ├── recycled_content.rs
│   │   │   ├── contamination.rs
│   │   │   ├── scrap_metals/
│   │   │   ├── recovered_plastics/
│   │   │   ├── recovered_paper/
│   │   │   ├── recovered_glass/
│   │   │   └── recovered_construction/
│   │   │
│   │   ├── water/
│   │   │   ├── mod.rs
│   │   │   ├── water_kind.rs
│   │   │   ├── water_quality.rs
│   │   │   └── water_specification.rs
│   │   │
│   │   ├── environmental/
│   │   │   ├── mod.rs
│   │   │   ├── physical_resource.rs
│   │   │   ├── sustainability_attributes.rs
│   │   │   └── environmental_reference.rs
│   │   │
│   │   └── custom/
│   │       ├── mod.rs
│   │       ├── category_definition.rs
│   │       └── category_registration.rs
│   │
│   ├── characteristics/
│   │   ├── mod.rs
│   │   ├── characteristic.rs
│   │   ├── characteristic_id.rs
│   │   ├── characteristic_schema.rs
│   │   ├── characteristic_value.rs
│   │   ├── characteristic_constraint.rs
│   │   ├── physical/
│   │   │   ├── mod.rs
│   │   │   ├── physical_state.rs
│   │   │   ├── density.rs
│   │   │   ├── particle_size.rs
│   │   │   ├── dimensions.rs
│   │   │   ├── hardness.rs
│   │   │   ├── viscosity.rs
│   │   │   └── colour.rs
│   │   ├── chemical/
│   │   │   ├── mod.rs
│   │   │   ├── composition.rs
│   │   │   ├── concentration.rs
│   │   │   ├── purity.rs
│   │   │   ├── impurity.rs
│   │   │   ├── acidity.rs
│   │   │   └── contaminant.rs
│   │   ├── biological/
│   │   │   ├── mod.rs
│   │   │   ├── species_reference.rs
│   │   │   ├── variety_reference.rs
│   │   │   ├── maturity.rs
│   │   │   └── biological_condition.rs
│   │   ├── thermal/
│   │   │   ├── mod.rs
│   │   │   ├── calorific_value.rs
│   │   │   ├── melting_point.rs
│   │   │   ├── boiling_point.rs
│   │   │   └── temperature_condition.rs
│   │   └── commercial/
│   │       ├── mod.rs
│   │       ├── processing_state.rs
│   │       ├── commodity_form.rs
│   │       ├── marketable_form.rs
│   │       └── shelf_life_reference.rs
│   │
│   ├── specifications/
│   │   ├── mod.rs
│   │   ├── specification.rs
│   │   ├── specification_schema.rs
│   │   ├── specification_version.rs
│   │   ├── specification_profile.rs
│   │   ├── required_characteristic.rs
│   │   ├── optional_characteristic.rs
│   │   ├── minimum_requirement.rs
│   │   ├── maximum_requirement.rs
│   │   ├── permitted_range.rs
│   │   ├── permitted_variation.rs
│   │   ├── conditional_requirement.rs
│   │   ├── specification_match.rs
│   │   └── validation.rs
│   │
│   ├── grades/
│   │   ├── mod.rs
│   │   ├── grade.rs
│   │   ├── grade_definition.rs
│   │   ├── grade_system.rs
│   │   ├── grade_hierarchy.rs
│   │   ├── grade_threshold.rs
│   │   ├── grade_requirement.rs
│   │   ├── grade_assignment.rs
│   │   ├── grade_comparison.rs
│   │   ├── grade_equivalence.rs
│   │   ├── grade_mapping.rs
│   │   └── validation.rs
│   │
│   ├── quality/
│   │   ├── mod.rs
│   │   ├── quality_profile.rs
│   │   ├── quality_requirement.rs
│   │   ├── quality_attribute.rs
│   │   ├── quality_status.rs
│   │   ├── quality_observation.rs
│   │   ├── quality_evaluation.rs
│   │   ├── quality_evidence.rs
│   │   ├── moisture_content.rs
│   │   ├── dry_matter.rs
│   │   ├── foreign_matter.rs
│   │   ├── defect_reference.rs
│   │   ├── contamination_reference.rs
│   │   ├── sampling_reference.rs
│   │   ├── laboratory_reference.rs
│   │   └── conformity_result.rs
│   │
│   ├── composition/
│   │   ├── mod.rs
│   │   ├── composition.rs
│   │   ├── constituent.rs
│   │   ├── constituent_fraction.rs
│   │   ├── mixture.rs
│   │   ├── blend.rs
│   │   ├── alloy.rs
│   │   ├── concentration_basis.rs
│   │   ├── composition_balance.rs
│   │   └── validation.rs
│   │
│   ├── varieties/
│   │   ├── mod.rs
│   │   ├── variety.rs
│   │   ├── variety_definition.rs
│   │   ├── cultivar_reference.rs
│   │   ├── subtype.rs
│   │   ├── regional_variety.rs
│   │   └── variety_mapping.rs
│   │
│   ├── forms/
│   │   ├── mod.rs
│   │   ├── physical_form.rs
│   │   ├── raw_form.rs
│   │   ├── refined_form.rs
│   │   ├── processed_form.rs
│   │   ├── concentrate_form.rs
│   │   ├── bulk_form.rs
│   │   ├── packaged_form.rs
│   │   └── form_relationship.rs
│   │
│   ├── origin/
│   │   ├── mod.rs
│   │   ├── origin_reference.rs
│   │   ├── country_reference.rs
│   │   ├── territory_reference.rs
│   │   ├── regional_origin.rs
│   │   ├── production_origin.rs
│   │   ├── extraction_origin.rs
│   │   ├── processing_origin.rs
│   │   ├── mixed_origin.rs
│   │   ├── unknown_origin.rs
│   │   ├── geographical_indication.rs
│   │   └── origin_evidence.rs
│   │
│   ├── measurement/
│   │   ├── mod.rs
│   │   ├── quantity_reference.rs
│   │   ├── applicable_units.rs
│   │   ├── preferred_unit.rs
│   │   ├── measurement_basis.rs
│   │   ├── gross_basis.rs
│   │   ├── net_basis.rs
│   │   ├── dry_basis.rs
│   │   ├── wet_basis.rs
│   │   ├── contained_material.rs
│   │   ├── standard_conditions.rs
│   │   ├── density_context.rs
│   │   ├── energy_content_context.rs
│   │   ├── purity_context.rs
│   │   ├── moisture_context.rs
│   │   └── unit_integration.rs
│   │
│   ├── equivalence/
│   │   ├── mod.rs
│   │   ├── equivalence_rule.rs
│   │   ├── identity_equivalence.rs
│   │   ├── specification_equivalence.rs
│   │   ├── grade_equivalence.rs
│   │   ├── functional_equivalence.rs
│   │   ├── commercial_equivalence.rs
│   │   ├── substitution_rule.rs
│   │   ├── compatibility.rs
│   │   ├── comparison.rs
│   │   └── equivalence_evidence.rs
│   │
│   ├── relationships/
│   │   ├── mod.rs
│   │   ├── parent_commodity.rs
│   │   ├── derived_commodity.rs
│   │   ├── feedstock_reference.rs
│   │   ├── byproduct_reference.rs
│   │   ├── coproduct_reference.rs
│   │   ├── recovered_material_reference.rs
│   │   ├── processing_relationship.rs
│   │   └── relationship_graph.rs
│   │
│   ├── commercial/
│   │   ├── mod.rs
│   │   ├── commercial_definition.rs
│   │   ├── trade_name.rs
│   │   ├── market_grade_reference.rs
│   │   ├── benchmark_reference.rs
│   │   ├── deliverable_specification.rs
│   │   ├── delivery_location_reference.rs
│   │   ├── commercial_quantity_basis.rs
│   │   └── contract_specification_reference.rs
│   │
│   ├── certification/
│   │   ├── mod.rs
│   │   ├── certification_scheme.rs
│   │   ├── certification_reference.rs
│   │   ├── certificate_evidence.rs
│   │   ├── issuer_reference.rs
│   │   ├── assay_reference.rs
│   │   ├── inspection_reference.rs
│   │   ├── conformity_reference.rs
│   │   ├── certification_scope.rs
│   │   └── validity_reference.rs
│   │
│   ├── sustainability/
│   │   ├── mod.rs
│   │   ├── sustainability_attribute.rs
│   │   ├── production_method.rs
│   │   ├── organic_reference.rs
│   │   ├── recycled_content.rs
│   │   ├── renewable_origin.rs
│   │   ├── responsible_sourcing.rs
│   │   ├── environmental_claim.rs
│   │   └── claim_evidence.rs
│   │
│   ├── regulatory/
│   │   ├── mod.rs
│   │   ├── regulatory_classification.rs
│   │   ├── jurisdiction_reference.rs
│   │   ├── restriction_reference.rs
│   │   ├── hazardous_material_reference.rs
│   │   ├── controlled_material_reference.rs
│   │   ├── customs_classification.rs
│   │   ├── regulatory_status.rs
│   │   └── effective_period.rs
│   │
│   ├── standards/
│   │   ├── mod.rs
│   │   ├── standard_reference.rs
│   │   ├── standard_version.rs
│   │   ├── mapping.rs
│   │   ├── hs/
│   │   │   ├── mod.rs
│   │   │   ├── code.rs
│   │   │   ├── hierarchy.rs
│   │   │   ├── edition.rs
│   │   │   ├── mapping.rs
│   │   │   └── validation.rs
│   │   ├── sitc/
│   │   ├── cpc/
│   │   ├── unspsc/
│   │   ├── gs1_gpc/
│   │   ├── faostat/
│   │   ├── codex/
│   │   ├── iso/
│   │   ├── astm/
│   │   ├── unece/
│   │   ├── national/
│   │   ├── industry/
│   │   ├── exchange_specifications/
│   │   └── cross_reference/
│   │
│   ├── registry/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── registry_reader.rs
│   │   ├── registry_builder.rs
│   │   ├── registration.rs
│   │   ├── catalogue.rs
│   │   ├── lookup.rs
│   │   ├── query.rs
│   │   ├── pagination.rs
│   │   ├── indexes/
│   │   │   ├── mod.rs
│   │   │   ├── identity.rs
│   │   │   ├── name.rs
│   │   │   ├── classification.rs
│   │   │   ├── grade.rs
│   │   │   ├── origin.rs
│   │   │   ├── characteristic.rs
│   │   │   ├── external_code.rs
│   │   │   └── temporal.rs
│   │   ├── snapshots/
│   │   │   ├── mod.rs
│   │   │   ├── snapshot.rs
│   │   │   ├── snapshot_id.rs
│   │   │   ├── manifest.rs
│   │   │   ├── comparison.rs
│   │   │   └── retention.rs
│   │   ├── federation/
│   │   │   ├── mod.rs
│   │   │   ├── registry_identity.rs
│   │   │   ├── namespace_authority.rs
│   │   │   ├── conflict.rs
│   │   │   └── reconciliation.rs
│   │   └── overlay/
│   │       ├── mod.rs
│   │       ├── local.rs
│   │       ├── organisation.rs
│   │       ├── private.rs
│   │       └── resolution.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_commodity.rs
│   │   ├── historical_definition.rs
│   │   ├── historical_classification.rs
│   │   ├── historical_grade.rs
│   │   ├── predecessor.rs
│   │   ├── successor.rs
│   │   ├── timeline.rs
│   │   └── historical_lookup.rs
│   │
│   ├── lifecycle/
│   │   ├── mod.rs
│   │   ├── introduction.rs
│   │   ├── activation.rs
│   │   ├── amendment.rs
│   │   ├── deprecation.rs
│   │   ├── withdrawal.rs
│   │   ├── replacement.rs
│   │   ├── split.rs
│   │   ├── merge.rs
│   │   └── lifecycle_event.rs
│   │
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_commodity.rs
│   │   ├── custom_category.rs
│   │   ├── custom_grade.rs
│   │   ├── custom_specification.rs
│   │   ├── custom_characteristic.rs
│   │   ├── custom_schema.rs
│   │   ├── registration.rs
│   │   └── validation.rs
│   │
│   ├── localisation/
│   │   ├── mod.rs
│   │   ├── locale_reference.rs
│   │   ├── localised_name.rs
│   │   ├── localised_description.rs
│   │   ├── regional_alias.rs
│   │   ├── traditional_name.rs
│   │   ├── transliteration.rs
│   │   └── display_metadata.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── search.rs
│   │   ├── filter.rs
│   │   ├── classification_search.rs
│   │   ├── specification_search.rs
│   │   ├── grade_search.rs
│   │   ├── alias_search.rs
│   │   ├── similarity_candidates.rs
│   │   └── ambiguity.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── identity.rs
│   │   ├── definition.rs
│   │   ├── classification.rs
│   │   ├── characteristic.rs
│   │   ├── specification.rs
│   │   ├── grade.rs
│   │   ├── quality.rs
│   │   ├── composition.rs
│   │   ├── origin.rs
│   │   ├── measurement.rs
│   │   ├── relationship.rs
│   │   ├── certification.rs
│   │   ├── registry.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── publication.rs
│   │   ├── authority_reference.rs
│   │   ├── definition_evidence.rs
│   │   ├── classification_evidence.rs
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
│   │   ├── legacy_commodity_name.rs
│   │   ├── legacy_inventory_reference.rs
│   │   ├── legacy_product_reference.rs
│   │   ├── legacy_classification.rs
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
│       ├── classification_consistency.rs
│       ├── specification_consistency.rs
│       ├── integrity_status.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── commodities/
│   │   ├── agriculture/
│   │   │   ├── cereals/
│   │   │   ├── oilseeds/
│   │   │   ├── pulses/
│   │   │   ├── commercial_crops/
│   │   │   ├── roots_and_tubers/
│   │   │   └── horticulture/
│   │   ├── livestock/
│   │   ├── metals/
│   │   │   ├── precious/
│   │   │   ├── industrial/
│   │   │   └── rare_earth/
│   │   ├── minerals/
│   │   ├── energy/
│   │   ├── forestry/
│   │   ├── marine/
│   │   ├── industrial/
│   │   ├── recycled/
│   │   ├── water/
│   │   └── environmental/
│   │
│   ├── geographical/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   ├── oceania/
│   │   └── transnational/
│   │
│   ├── standards/
│   │   ├── hs/
│   │   ├── sitc/
│   │   ├── cpc/
│   │   ├── unspsc/
│   │   ├── gs1_gpc/
│   │   ├── faostat/
│   │   ├── codex/
│   │   ├── national/
│   │   └── industry/
│   │
│   ├── classifications/
│   ├── specifications/
│   ├── grades/
│   ├── characteristics/
│   ├── varieties/
│   ├── composition/
│   ├── equivalence/
│   ├── relationships/
│   ├── certification_schemes/
│   ├── historical/
│   ├── localisation/
│   ├── schemas/
│   ├── snapshots/
│   ├── manifests/
│   └── licenses/
│
├── docs/
│   ├── architecture/
│   ├── contracts/
│   ├── decisions/
│   ├── classifications/
│   ├── specifications/
│   ├── grades/
│   ├── measurement_integration/
│   ├── standards/
│   ├── data_governance/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── classification/
│   ├── categories/
│   ├── characteristics/
│   ├── specifications/
│   ├── grades/
│   ├── quality/
│   ├── composition/
│   ├── origin/
│   ├── measurement/
│   ├── equivalence/
│   ├── relationships/
│   ├── certification/
│   ├── sustainability/
│   ├── regulatory/
│   ├── standards/
│   ├── completeness/
│   ├── registry/
│   ├── historical/
│   ├── custom/
│   ├── localisation/
│   ├── provenance/
│   ├── integrity/
│   ├── updates/
│   ├── recovery/
│   ├── interoperability/
│   ├── compatibility/
│   ├── concurrency/
│   ├── property/
│   ├── fuzz/
│   ├── offline/
│   ├── scale/
│   ├── integration/
│   └── fixtures/
│
└── benches/
    ├── commodity_lookup.rs
    ├── classification_search.rs
    ├── specification_matching.rs
    ├── grade_evaluation.rs
    ├── registry_loading.rs
    └── concurrent_readers.rs
```

### 13.1 Data-driven implementation requirement

Individual commodities should normally be represented as validated reference-data records rather than individual Rust files.

Adding a new variety of maize, a new steel grade or a newly recognised mineral must not require creating a new Rust module unless genuinely new computational semantics are necessary.

Category-specific source modules shall exist only where they provide distinct, reusable validation or specification behaviour.

Similarly, all proposed module boundaries must be reconciled before implementation to prevent overlapping grade, quality and characteristic logic.

### 14\. International commodity standards

The crate shall support multiple classification systems simultaneously.

| Standard or authority          | Intended responsibility                                   |
| ------------------------------ | --------------------------------------------------------- |
| Harmonized System (HS)         | International classification of traded goods              |
| SITC                           | International trade statistics classification             |
| CPC                            | Central Product Classification                            |
| UNSPSC                         | Products and services classification                      |
| GS1 GPC                        | Global Product Classification                             |
| FAOSTAT                        | Agricultural and food reference classifications           |
| Codex Alimentarius             | Applicable food commodity standards                       |
| ISO                            | Applicable international material and commodity standards |
| ASTM International             | Applicable material specifications and test references    |
| UNECE                          | Agricultural quality and commercial standards             |
| OIML                           | Applicable measurement and metrology references           |
| National standards authorities | National commodity specifications                         |
| Commodity exchanges            | Published deliverable-grade specifications                |
| Industry associations          | Documented industry-specific definitions                  |

These standards are not interchangeable.

An HS code may identify a broad category of traded goods without identifying the precise commodity variety, quality or commercial grade.

Every mapping must retain its source, edition, jurisdiction, effective period and mapping confidence or relationship type.

Reference data must be redistributed only where its licensing permits redistribution.

### 15\. Canonical commodity identity

Commodity identities must remain independent of names, languages, external classification codes and prices.

### 15.1 Identity contracts

| Identity                 | Responsibility                |
| ------------------------ | ----------------------------- |
| CommodityId              | Permanent commodity identity  |
| CommodityDefinitionId    | Immutable definition revision |
| CommodityCategoryId      | Classification identity       |
| CommodityGradeId         | Grade identity                |
| CommoditySpecificationId | Specification identity        |
| CommodityVarietyId       | Variety identity              |
| CharacteristicId         | Characteristic identity       |
| RegistrySnapshotId       | Immutable registry snapshot   |
| ClassificationMappingId  | Versioned external mapping    |

### 15.2 Namespaces

Illustrative namespaces:

```text
global/
international/
national/
regional/
traditional/
industry/
organisation/
private/
custom/
historical/
```

Namespaces must be extensible and governed by explicit authorities.

Private organisations must not be permitted to overwrite globally authoritative commodity definitions.

### 16\. Canonical commodity definition

Illustrative proposed Rust contract:

```rust
pub struct CommodityDefinition {
    pub commodity_id: CommodityId,
    pub definition_id: CommodityDefinitionId,

    pub names: CommodityNames,
    pub description: CommodityDescription,

    pub classifications: Vec<ClassificationReference>,
    pub external_identifiers: Vec<ExternalIdentifier>,

    pub characteristics: CharacteristicSchema,
    pub specifications: Vec<SpecificationReference>,
    pub grades: Vec<GradeReference>,
    pub varieties: Vec<VarietyReference>,

    pub applicable_units: UnitCompatibility,
    pub relationships: Vec<CommodityRelationship>,

    pub origin_attributes: OriginSchema,
    pub certification_schemes: Vec<CertificationReference>,

    pub effective_period: EffectivePeriod,
    pub status: DefinitionStatus,
    pub provenance: DefinitionProvenance,

    pub extensions: CommodityExtensions,
}
```

The definition must not contain:

* Current market prices.

* Organisation inventory balances.

* Actual ownership.

* Purchase costs.

* Journal entries.

* Warehouse quantities.

* Financial valuation results.

Those attributes describe economic events or holdings rather than the commodity itself.

### 17\. Commodity identity versus physical holdings

The crate must distinguish a commodity definition from an actual physical lot.

Canonical commodity definition

### White maize

Commodity identity, applicable grades, characteristics and measurement units.

Inventory lot A

### 5,000 kg

Grade A · Farm AActual holding

Inventory lot B

### 12,000 kg

Grade B · Farm BActual holding

Both lots reference the same commodity family. Their ownership, measured quality and inventory balances remain with Inventory.

Actual lot identifiers, batch numbers, warehouse locations, serial numbers, production dates and stock histories belong to their owning domains.

The Commodities crate provides the reference contracts those records consume.

### 18\. Commodity classification architecture

A commodity may belong to multiple classifications simultaneously.

For example, maize may be classified as an agricultural commodity, cereal, food commodity, feed commodity and industrial feedstock.

A rigid single-parent tree is insufficient.

The classification architecture must support a directed graph of approved classification relationships, with cycle prevention for relationships that require acyclic hierarchies.

Illustrative multi-classification relationships for a single commodity identity.

External classification systems must preserve their own independent hierarchies.

Mappings may be exact, broader, narrower, overlapping or unresolved.

### 19\. Commodity characteristics

Commodity characteristics shall be defined using typed, versioned schemas.

| Characteristic        | Example                             |
| --------------------- | ----------------------------------- |
| Physical state        | Solid, liquid, gas                  |
| Physical form         | Powder, ingot, granule, concentrate |
| Density               | Applicable mass per volume          |
| Purity                | 99.99%                              |
| Moisture              | 12.5%                               |
| Composition           | Constituent fractions               |
| Particle size         | 0.5 mm                              |
| Calorific value       | 25 MJ/kg                            |
| Sulfur content        | 0.5%                                |
| Protein content       | 13%                                 |
| Mineral concentration | 5 g/t                               |
| Viscosity             | Applicable viscosity measurement    |
| Hardness              | Applicable hardness scale           |
| Colour                | Defined colour classification       |
| Species               | Biological reference                |
| Variety               | Crop or material subtype            |
| Processing state      | Raw, refined, processed             |

Numeric characteristics shall consume Units and shared exact numeric contracts.

A commodity definition may declare a characteristic as required, optional, conditional, unavailable or not applicable.

Unknown values must never be silently represented as zero.

### 20\. Commodity grades and quality

A commodity's grade describes conformity with a defined quality or commercial classification.

The crate must support multiple independent grading systems for the same commodity.

### 20.1 Grade definition

```rust
pub struct GradeDefinition {
    pub grade_id: CommodityGradeId,
    pub commodity_id: CommodityId,

    pub grading_system: GradingSystemId,
    pub specification: SpecificationReference,

    pub requirements: Vec<GradeRequirement>,
    pub effective_period: EffectivePeriod,

    pub provenance: DefinitionProvenance,
}
```

A grade must be identified by its grading system and definition revision, not simply by a label such as Grade A.

Grade A in one jurisdiction may not be equivalent to Grade A in another jurisdiction.

### 20.2 Illustrative agricultural grading

The following thresholds are hypothetical examples, not actual national or international grading standards.

| Characteristic         | Example Grade A | Example Grade B |
| ---------------------- | --------------- | --------------- |
| Maximum moisture       | 13%             | 15%             |
| Maximum foreign matter | 1%              | 2%              |
| Maximum damaged grain  | 2%              | 5%              |

The crate shall evaluate supplied quality observations against the applicable grade specification.

It shall not fabricate laboratory results or issue certificates.

### 20.3 Conformity outcomes

| Outcome              | Meaning                                      |
| -------------------- | -------------------------------------------- |
| Conforms             | All applicable requirements satisfied        |
| Does not conform     | At least one applicable requirement violated |
| Indeterminate        | Evidence insufficient                        |
| Not applicable       | Specification does not apply                 |
| Conflicting evidence | Supplied observations contradict one another |

### 21\. Commodity specification engine

Specifications shall support typed constraints.

Examples include minimum purity, maximum moisture, permitted constituent ranges, required physical form, permitted processing methods and mandatory certification references.

```rust
pub struct CommoditySpecification {
    pub specification_id: CommoditySpecificationId,
    pub commodity: CommodityId,

    pub constraints: Vec<CharacteristicConstraint>,
    pub evidence_requirements: Vec<EvidenceRequirement>,

    pub effective_period: EffectivePeriod,
    pub provenance: DefinitionProvenance,
}
```

The specification engine must use a restricted declarative constraint model.

Imported specifications must not contain arbitrary executable code.

Where a requirement depends on a specialised test method, the crate shall reference that method and validate supplied evidence rather than implement the laboratory procedure itself.

### 22\. Composition, mixtures and alloys

The crate shall support:

* Pure materials.

* Alloys.

* Chemical mixtures.

* Blended commodities.

* Mineral concentrates.

* Composite feedstocks.

* Materials with known or unknown constituent fractions.

For example, an alloy may specify a range of copper and zinc content.

Composition validation must distinguish mass fractions, volume fractions, mole fractions and other applicable measurement bases.

Fractions measured on different bases must not be added without an authorised conversion context.

The crate shall validate composition definitions. Actual blending, refining, manufacturing and production-yield calculations remain outside its scope.

### 23\. Integration with Units

The Commodities crate shall use the previously designed Units infrastructure for all applicable measurements.

| Commodity   | Applicable measurements                 |
| ----------- | --------------------------------------- |
| Gold        | Gram, kilogram, troy ounce              |
| Maize       | Kilogram, tonne, contextual bag         |
| Crude oil   | Barrel, litre, cubic metre              |
| Natural gas | Cubic metre, energy units               |
| Electricity | Kilowatt-hour, megawatt-hour            |
| Diamonds    | Carat                                   |
| Timber      | Cubic metre, applicable mass and length |
| Milk        | Litre, kilogram                         |
| Coal        | Tonne, energy-content measurements      |
| Iron ore    | Tonne, contained-metal concentration    |
| Water       | Litre, cubic metre                      |

The commodity definition may declare preferred and compatible measurement units.

It must not implement another general-purpose unit conversion engine.

### 23.1 Commodity-dependent conversion context

Some conversions require commodity-specific characteristics.

| Conversion                               | Required commodity information         |
| ---------------------------------------- | -------------------------------------- |
| Volume to mass                           | Density and applicable conditions      |
| Mass to energy                           | Applicable calorific value             |
| Wet mass to dry mass                     | Moisture content and measurement basis |
| Gross metal mass to contained pure metal | Purity                                 |
| Ore mass to contained mineral            | Mineral concentration                  |
| Gas volume to standard-condition volume  | Composition and applicable conditions  |

The Commodities crate supplies validated characteristic references. Units or the appropriate calculation component performs the applicable calculation.

### 24\. Precious-metal purity example

A gold commodity must distinguish gross physical mass from contained pure gold.

### Contained pure gold calculator

Gross gold mass (grams)

Gold purity

99.50%

Contained pure gold

### 995 g

Pure gold

995 g

Other constituents

5 g

Illustrative calculation using a supplied purity value. Production calculations require exact numeric contracts and appropriate assay evidence.

The Commodities crate supplies the gold identity, purity characteristic and applicable specification.

It does not determine the gold's market price or the value of an organisation's holdings.

### 25\. Agricultural moisture and dry-matter example

Agricultural commodities may have different commercial quantities depending on moisture content.

For wet-basis moisture:

M_{\\text{dry}}=M_{\\text{wet}}(1-w)

Where is the moisture mass fraction on a wet basis.

### Agricultural dry-matter illustration

Measured wet mass (kg)

Wet-basis moisture

14%

Dry matter

### 8,600 kg

Water content

### 1,400 kg

Dry matter

Water

Commercial settlement quantities may use additional contractual adjustments. Those rules belong to the relevant commercial domain.

### 26\. Commodity equivalence and fungibility

Two commodities must not be treated as interchangeable merely because they share a name.

| Commodity comparison                                         | Automatically equivalent?                 |
| ------------------------------------------------------------ | ----------------------------------------- |
| White maize and yellow maize                                 | No                                        |
| Gold at 99.99% and gold at 90% purity                        | No                                        |
| Two gold lots meeting the same deliverable specification     | Potentially, subject to context           |
| Diesel meeting different fuel standards                      | No                                        |
| Wheat of different protein grades                            | No                                        |
| Identical commodity specifications under different languages | Yes, if canonical identity is established |
| Recycled aluminium and primary aluminium                     | Not automatically                         |
| Different coal grades                                        | No                                        |

The crate shall distinguish:

| Equivalence type           | Meaning                                           |
| -------------------------- | ------------------------------------------------- |
| Identity equivalence       | Same canonical commodity                          |
| Specification equivalence  | Same applicable specification                     |
| Grade equivalence          | Demonstrably equivalent grade requirements        |
| Functional equivalence     | Suitable for a defined purpose                    |
| Commercial equivalence     | Interchangeable under applicable commercial rules |
| Contractual deliverability | Accepted under a particular contract              |

Actual commercial substitution must remain subject to the consuming domain's contractual and business rules.

### 27\. Commodity origin

Origin must support countries, territories, geographical regions, production areas, extraction locations, processing locations and mixed origins.

The architecture shall distinguish:

* Where a commodity was produced.

* Where it was extracted.

* Where it was processed.

* Where it was packaged.

* Where it was traded.

* Its legally determined customs origin.

These are not necessarily the same location.

The crate shall provide origin definitions and evidence references.

It must not infer legal customs origin solely from the location of the last processing operation.

### 28\. Commodity forms and processing relationships

A commodity may exist in several commercially distinct forms.

Illustrative commodity relationships. Each stage may have its own identity and specification.

The relationship graph may represent raw materials, processed materials, feedstocks, concentrates, refined materials, coproducts, by-products and recovered materials.

It shall not execute physical transformations or production recipes.

### 29\. Certification and evidence

Commodity quality and origin may depend on externally supplied evidence.

| Evidence type                | Example                                 |
| ---------------------------- | --------------------------------------- |
| Assay reference              | Precious-metal purity report            |
| Laboratory reference         | Agricultural moisture test              |
| Inspection reference         | Commercial grade inspection             |
| Origin certificate           | Documented origin                       |
| Organic certification        | Applicable agricultural certification   |
| Sustainability certification | Responsible sourcing evidence           |
| Material certificate         | Industrial material conformity          |
| Recycled-content evidence    | Verified recovered-material fraction    |
| Veterinary evidence          | Applicable animal-product documentation |

The crate shall preserve the reference, issuer, scope, effective dates and verification status.

Certificate issuance, digital signature infrastructure, document storage and actual inspection workflows must remain with their responsible components.

A claimed certification must never be presented as independently verified merely because its identifier exists.

### 30\. Regulatory classification

The Commodities crate shall represent applicable regulatory classifications and reference information, including hazardous-material categories, controlled materials, food classifications, customs codes and documented trade restrictions.

However, reference-data recognition must remain separate from legal authorisation.

The crate shall not determine whether a particular user is permitted to purchase, sell, transport, import or export a commodity.

Those decisions require jurisdiction-specific policies, authoritative evidence and enforcement through the appropriate application, compliance and security infrastructure.

### 31\. Commercial commodity definitions

The crate shall support commercial definitions used by markets, producers and commodity exchanges.

Examples include Brent crude specifications, WTI crude specifications, deliverable gold specifications, standardised copper cathode specifications and documented grain delivery grades.

A commercial commodity definition may reference:

| Attribute              | Purpose                       |
| ---------------------- | ----------------------------- |
| Deliverable grade      | Required quality              |
| Physical form          | Required commodity form       |
| Measurement basis      | Applicable quantity basis     |
| Delivery location      | Commercial location reference |
| Standard specification | Authoritative requirements    |
| Benchmark reference    | Associated benchmark identity |
| Effective period       | Applicable definition version |

The crate must not store or calculate current benchmark prices.

Commodity prices and price histories belong to the market-data infrastructure.

### 32\. Integration with Financial Instruments

Physical commodities and financial instruments must remain distinct.

| Item                   | Authoritative foundation                              |
| ---------------------- | ----------------------------------------------------- |
| Physical gold          | Commodities                                           |
| Gold futures contract  | Financial Instruments                                 |
| Gold option            | Financial Instruments                                 |
| Gold-backed security   | Financial Instruments                                 |
| Physical crude oil     | Commodities                                           |
| Crude oil futures      | Financial Instruments                                 |
| Physical maize         | Commodities                                           |
| Maize forward contract | Financial Instruments                                 |
| Commodity ETF          | Financial Instruments                                 |
| Commodity-linked bond  | Financial Instruments                                 |
| Commodity-backed token | Applicable digital or financial instrument foundation |

The Financial Instruments crate may reference a commodity identity as an underlying asset.

The Commodities crate must not depend on the complete Financial Instruments crate merely to define a physical commodity.

This dependency direction helps prevent circular dependencies.

### 33\. Integration with Currency and Money

Precious metals and other commodities may also have monetary or financial representations.

For example, the ISO 4217 code XAU represents a monetary reference unit associated with one troy ounce of gold.

The architecture must distinguish:

Gold

Commodity identity

Troy ounce

Measurement unit

XAU

Monetary reference code

USD

Currency denomination

Gold futures

Financial instrument

Gold inventory

Actual economic holding

Physical gold must not automatically be treated as money.

A gold holding's accounting classification depends on its economic purpose, applicable accounting framework and relevant facts.

The Accounting domain owns that determination.

### 34\. Integration with Inventory

The existing Inventory implementation should eventually consume canonical commodity references.

Illustrative target consumer contract:

```rust
pub struct CommodityInventoryLot {
    pub lot_id: InventoryLotId,

    pub commodity: CommodityDefinitionId,
    pub specification: SpecificationReference,

    pub quantity: Quantity,
    pub quality: QualityObservationReference,

    pub origin: OriginReference,
}
```

This is an Inventory-owned structure, not a Commodities-owned stock record.

The Commodities crate shall validate the referenced commodity and specification.

Inventory shall maintain stock movements, quantities, ownership, storage locations, availability and applicable valuation layers.

FIFO, weighted-average valuation and other permitted valuation methods remain with the appropriate existing components.

### 35\. Integration with Costing

Costing shall consume commodity references for raw materials, direct materials, production inputs, work-in-progress, by-products and finished materials.

For example, a manufacturing organisation may use copper cathodes, zinc, electricity and industrial chemicals.

The Commodities crate identifies those materials.

Units measures the quantities.

Costing determines production costs and allocations.

The crate must not calculate:

* Standard material costs.

* Material usage variances.

* Material price variances.

* Joint production costs.

* Equivalent production units.

* Production overhead absorption.

* Cost of goods manufactured.

### 36\. Integration with Accounting

Commodity-related accounting may involve inventories, biological assets, agricultural produce, investment holdings, commodity broker-trader inventories, financial instruments and other asset categories.

Relevant frameworks may include IAS 2, IAS 41, IFRS 9, IFRS 13 and applicable IPSAS or national standards.

The Commodities crate must not encode accounting recognition decisions.

For example, maize may represent:

| Situation                           | Possible accounting consideration                       |
| ----------------------------------- | ------------------------------------------------------- |
| Purchased for resale                | Inventory                                               |
| Held for manufacturing              | Raw materials                                           |
| Harvested by a farming business     | Agricultural produce and subsequent inventory treatment |
| Underlying a futures contract       | Financial instrument considerations                     |
| Held by a commodity broker-trader   | Applicable specialised inventory measurement            |
| Purchased for household consumption | Personal expenditure treatment                          |

The applicable accounting framework and facts determine the final treatment.

### 37\. Integration with Ledger Core

The Commodities crate shall never maintain an independent financial ledger.

It shall not create journal entries, maintain debit and credit balances, implement hash chains or duplicate reversal validation.

### 37.1 End-to-end transaction example

A business purchases 10 tonnes of maize at USD 300 per tonne.

* Commodities

    Resolve the maize identity, grade and specification.

* Units

    Validate the quantity of 10 metric tonnes.

* Money and Currency

    Calculate the exact USD 3,000 transaction amount.

* Inventory

    Record the authorised commodity receipt.

* Accounting

    Determine the applicable financial recognition.

* Ledger services and Ledger Core

    Validate and commit the financial transaction.

* Reporting

    Make the updated information available.

### 37.2 Illustrative journal

| Account          | Debit  | Credit |
| ---------------- | ------ | ------ |
| Inventory        | $3,000 |        |
| Cash or Payables |        | $3,000 |
| Total            | $3,000 | $3,000 |

Commodity identity and quantity evidence may accompany the transaction through the existing authorised metadata and persistence contracts.

Physical quantities must not be added to monetary debit and credit balances.

The application layer must coordinate inventory and financial updates using the existing transaction architecture. The Commodities crate shall not introduce a competing transaction coordinator.

### 38\. Continuous processing and reporting

Vimbai must support commodity-related financial reporting at any supported moment without requiring users to wait for month-end or year-end closing.

When a commodity transaction is entered, the relevant business, accounting and ledger components should process it end to end.

The Commodities crate shall provide stable identity and specification references throughout that process.

Reporting may include commodity purchases, sales, quantities, inventory values, costs, margins, production outputs and historical movements.

The reporting calculations themselves remain outside the Commodities crate.

### 39\. Integration with Vimbai Intelligence

Vimbai Intelligence shall be able to consume deterministic commodity validation results without requiring AI.

| Detection                   | Example                                                    |
| --------------------------- | ---------------------------------------------------------- |
| Unknown commodity           | Unresolved commodity name                                  |
| Ambiguous commodity         | Different materials sharing a local name                   |
| Grade inconsistency         | Quality observations contradict declared grade             |
| Unit incompatibility        | Gold quantity expressed using an unsupported measurement   |
| Specification mismatch      | Purchased material does not satisfy required specification |
| Purity inconsistency        | Invalid constituent fraction                               |
| Origin inconsistency        | Conflicting origin evidence                                |
| Historical inconsistency    | Incorrect classification edition                           |
| Duplicate definition        | Multiple records representing the same commodity           |
| Certification inconsistency | Certificate scope does not match commodity                 |
| Substitution inconsistency  | Different grades treated as interchangeable                |

The Commodities crate provides structured validation and evidence.

Intelligence owns interpretation, recommendations and broader anomaly detection.

### 40\. Integration with OCR and multimodal infrastructure

Vimbai's proposed OCR and multimodal infrastructure may extract commodity information from invoices, receipts, warehouse documents, agricultural records, assay certificates, inspection reports, customs documents and handwritten books.

For example:

```text
White maize
50 bags × 50 kg
Moisture: 12.5%
Grade: A
Origin: Zimbabwe
```

The Commodities crate shall resolve the commodity and applicable grade references.

Units shall resolve the measurement expressions.

The relevant document and business components shall validate the extracted transaction.

OCR confidence must remain separate from actual commodity quality, measurement uncertainty and certificate verification.

### 41\. Historical commodity definitions

Commodity names, grades, specifications and classifications may change over time.

The registry shall preserve:

| Historical attribute     | Requirement                      |
| ------------------------ | -------------------------------- |
| Commodity identity       | Stable canonical reference       |
| Previous names           | Retained aliases                 |
| Previous specifications  | Immutable revisions              |
| Withdrawn grades         | Historical availability          |
| Previous classifications | Edition-specific mappings        |
| Previous origins         | Applicable historical references |
| Replacement definitions  | Explicit relationships           |
| Source evidence          | Preserved provenance             |

A historical commodity transaction must remain interpretable using the definition applicable when it was recorded.

Updating a modern grade specification must not silently change historical accounting records.

### 42\. Custom commodities

Individuals and organisations must be able to define commodities not yet represented in the authoritative registry.

Examples include locally traded agricultural materials, traditional products, organisation-specific material blends, industrial by-products and emerging resources.

```text
organisation.example/
├── local_maize_variety
├── custom_copper_alloy
├── recovered_plastic_grade
├── industrial_blend_2027
└── traditional_grain_material
```

Custom commodity definitions must be namespaced, validated, versioned and isolated.

They may extend supported schemas without requiring changes to existing consumers.

Unsupported computational semantics must require a deliberate software extension rather than execution of arbitrary user-supplied code.

### 43\. Localisation and worldwide coverage

Vimbai shall support commodity names in every supported language and regional context.

For example, the same canonical commodity may be identified through names such as maize, corn, chibage or other regional equivalents where the mapping is valid.

Localisation must support:

| Capability               | Requirement         |
| ------------------------ | ------------------- |
| Official names           | Yes                 |
| Scientific names         | Where applicable    |
| Local names              | Yes                 |
| Traditional names        | Yes                 |
| Trade names              | Yes                 |
| Historical names         | Yes                 |
| Transliteration          | Yes                 |
| Multiple writing systems | Yes                 |
| Ambiguous aliases        | Explicit resolution |

Regional aliases must not create duplicate commodity identities.

The crate must not assume that every local name has a single globally valid meaning.

### 44\. Universal commodity registry

The registry shall consist of independently managed reference-data layers.

| Registry layer  | Responsibility                          |
| --------------- | --------------------------------------- |
| Global baseline | Common documented commodity definitions |
| International   | International classifications           |
| National        | National commodity definitions          |
| Regional        | Regional and traditional commodities    |
| Industry        | Specialist commodity specifications     |
| Historical      | Historical and withdrawn definitions    |
| Organisation    | Private organisational definitions      |
| Personal        | Local custom commodities                |
| Federated       | Independently administered registries   |

The registry must not require all users to depend on a central Vimbai server.

### 44.1 Public registry contract

```rust
pub trait CommodityRegistry {
    fn resolve(
        &self,
        query: &CommodityQuery,
    ) -> Result<CommodityResolution, CommodityError>;

    fn definition(
        &self,
        id: &CommodityDefinitionId,
    ) -> Result<CommodityDefinitionRef, CommodityError>;

    fn specifications(
        &self,
        query: &SpecificationQuery,
    ) -> Result<SpecificationSearchResult, CommodityError>;

    fn snapshot_id(
        &self,
    ) -> &RegistrySnapshotId;
}
```

The registry shall remain database-neutral.

### 45\. Offline-first operation

| Operation                                        | Internet required?           |
| ------------------------------------------------ | ---------------------------- |
| Resolve bundled commodities                      | No                           |
| Search local classifications                     | No                           |
| Validate specifications                          | No                           |
| Evaluate supplied quality observations           | No                           |
| Resolve historical definitions available locally | No                           |
| Register custom commodities                      | No                           |
| Import local registry packages                   | No                           |
| Validate locally available integrity evidence    | No                           |
| Retrieve new external datasets                   | Yes, unless imported locally |

A farmer, trader or mining organisation must be able to use locally available commodity definitions without internet connectivity.

Registry packages may be distributed through authorised synchronisation, removable storage, self-hosted infrastructure or other supported transport mechanisms.

### 46\. Authenticated reference-data updates

* Obtain authorised commodity reference data.

* Verify provenance and redistribution rights.

* Validate the versioned import schema.

* Resolve canonical identities and external mappings.

* Validate classifications, specifications and characteristics.

* Detect contradictory definitions and namespace conflicts.

* Construct an immutable candidate registry snapshot.

* Verify integrity and compatibility.

* Activate through the existing storage transaction infrastructure.

* Retain previous snapshots and recovery evidence.

A failed registry update must not corrupt the currently active registry.

The Commodities crate owns commodity-specific validation and update contracts, not general-purpose cryptography, database transactions or network synchronisation.

### 47\. Security architecture

| Threat                              | Required protection                  |
| ----------------------------------- | ------------------------------------ |
| Commodity identity substitution     | Canonical identity validation        |
| Grade manipulation                  | Immutable specification revisions    |
| Forged quality claims               | Evidence verification contracts      |
| False origin claims                 | Provenance and origin evidence       |
| Malicious registry packages         | Authenticated imports                |
| Cross-organisation contamination    | Namespace isolation                  |
| Classification tampering            | Versioned authoritative mappings     |
| Historical data manipulation        | Immutable revision preservation      |
| Malicious specification expressions | Restricted declarative schemas       |
| Excessive resource consumption      | Configurable execution budgets       |
| Numeric manipulation                | Shared exact numeric contracts       |
| Registry downgrade                  | Explicit version and rollback policy |
| Forged certification                | Issuer and verification evidence     |
| Unauthorised modifications          | Existing security infrastructure     |

All crate-owned Rust code shall enforce:

```rust
#![forbid(unsafe_code)]
```

The crate must not implement its own authentication system, RBAC, ABAC, cryptographic algorithms or security ledger.

### 48\. Scalability and concurrency

The crate shall scale from small offline mobile installations to large distributed institutional deployments.

| Requirement            | Proposed architecture                    |
| ---------------------- | ---------------------------------------- |
| Commodity lookup       | Indexed canonical identity               |
| Alias search           | Indexed normalised names                 |
| Classification search  | Indexed classification relationships     |
| Large registries       | Streaming and paginated access           |
| Specification matching | Validated reusable constraint evaluation |
| Historical lookup      | Temporal indexing                        |
| Concurrent readers     | Immutable registry snapshots             |
| Registry updates       | Atomic snapshot activation               |
| Private definitions    | Namespace-scoped overlays                |
| Large imports          | Incremental validation                   |
| Memory consumption     | Resource-aware loading                   |
| Reference distribution | Existing synchronisation infrastructure  |

No arbitrary fixed limit shall be imposed on the number of commodities, classifications, grades, characteristics, specifications or custom definitions.

Configurable computational budgets remain necessary to protect devices and services from resource exhaustion.

### 49\. Error architecture

```text
CommodityError
├── UnknownCommodity
├── UnknownDefinition
├── UnknownClassification
├── UnknownSpecification
├── UnknownGrade
├── UnknownCharacteristic
├── UnknownVariety
├── AmbiguousCommodity
├── AmbiguousAlias
├── InvalidIdentifier
├── IdentityCollision
├── NamespaceConflict
├── InvalidDefinition
├── InvalidClassification
├── ClassificationCycle
├── InvalidCharacteristic
├── InvalidCharacteristicValue
├── InvalidSpecification
├── InvalidGrade
├── InvalidQualityObservation
├── InvalidComposition
├── InvalidConstituentFraction
├── IncompatibleMeasurementUnit
├── MissingMeasurementContext
├── InvalidMeasurementBasis
├── MissingRequiredCharacteristic
├── InsufficientEvidence
├── ConflictingEvidence
├── InvalidOrigin
├── InvalidCertificationReference
├── InvalidRelationship
├── RelationshipCycle
├── IncompatibleCommodity
├── NonEquivalentSpecification
├── UnsupportedClassificationMapping
├── DefinitionNotFound
├── SnapshotNotFound
├── UnsupportedSchema
├── UnsupportedExtension
├── UntrustedSource
├── IntegrityFailure
├── SignatureVerificationFailure
├── RegistryUpdateRejected
├── ResourceBudgetExceeded
└── CompatibilityFailure
```

Errors shall be typed, machine-readable, localisable and deterministic where required.

An unknown commodity must not silently become another commodity.

Missing quality information must not silently become a passing quality result.

### 50\. Migration strategy

The new crate must strengthen existing implementations rather than create parallel inventory or accounting systems.

| Phase | Required work                                               |
| ----- | ----------------------------------------------------------- |
| M1    | Complete repository and governance discovery                |
| M2    | Audit all commodity and material consumers                  |
| M3    | Reconcile Currency, Units and Financial Instruments designs |
| M4    | Identify existing commodity representations                 |
| M5    | Establish canonical identity contracts                      |
| M6    | Establish classification contracts                          |
| M7    | Implement characteristic schemas                            |
| M8    | Implement specification and grade contracts                 |
| M9    | Integrate Units                                             |
| M10   | Establish baseline commodity registry                       |
| M11   | Import approved international classifications               |
| M12   | Import approved national and regional definitions           |
| M13   | Implement historical definitions                            |
| M14   | Implement custom commodity registration                     |
| M15   | Implement quality and equivalence validation                |
| M16   | Implement provenance and authenticated updates              |
| M17   | Establish legacy mappings                                   |
| M18   | Integrate Inventory and Assets                              |
| M19   | Integrate Costing                                           |
| M20   | Integrate Accounting and Invoicing                          |
| M21   | Integrate Financial Instruments                             |
| M22   | Reconcile application and persistence consumers             |
| M23   | Verify Ledger Core non-duplication                          |
| M24   | Remove superseded duplicate definitions                     |
| M25   | Complete independent readiness verification                 |

Legacy commodity names must not be automatically mapped where the available evidence is ambiguous.

Existing records must remain recoverable throughout migration.

### 51\. Integration with all Vimbai Books

| Book                       | Commodity applications                                                 |
| -------------------------- | ---------------------------------------------------------------------- |
| Personal                   | Precious metals, fuel, food and personal holdings                      |
| Household                  | Agricultural produce, energy, water and consumable materials           |
| Community                  | Shared resources, agricultural production and community trading        |
| Sole Trader                | Purchases, sales, inventory and raw materials                          |
| Company                    | Manufacturing, mining, agriculture, logistics and industrial trading   |
| Government                 | Natural resources, strategic reserves and national commodity reporting |
| Financial Institution      | Commodity-backed assets and underlying instrument references           |
| International Organisation | Standardised commodity and resource information                        |
| Future books               | Extensible commodity definitions                                       |

Basic commodity recognition shall remain independent of book-specific monetisation policies.

Adding a new book must not require rewriting the Commodities crate.

### 52\. Testing and verification

### 52.1 Fundamental invariants

| Invariant            | Requirement                                                  |
| -------------------- | ------------------------------------------------------------ |
| Identity             | Stable canonical commodity references                        |
| Classification       | Valid classification relationships                           |
| Specification        | Valid characteristic constraints                             |
| Grade                | Explicit grading-system identity                             |
| Quality              | Evidence-based conformity results                            |
| Composition          | Valid constituent fractions and bases                        |
| Measurement          | Compatible Units references                                  |
| Equivalence          | No unjustified interchangeability                            |
| Historical integrity | Previous revisions remain recoverable                        |
| Provenance           | Authoritative definitions have traceable sources             |
| Isolation            | Private definitions remain isolated                          |
| Determinism          | Equivalent inputs and snapshots produce reproducible results |
| Security             | Untrusted data cannot execute arbitrary code                 |

### 52.2 Verification suites

| Suite                | Required verification                       |
| -------------------- | ------------------------------------------- |
| Identity             | Uniqueness and stable references            |
| Classification       | Hierarchies and cross-system mappings       |
| Commodity categories | Applicable schemas                          |
| Characteristics      | Typed values and constraints                |
| Specifications       | Valid and invalid conformity cases          |
| Grades               | Thresholds and missing evidence             |
| Quality              | Observations and uncertainty                |
| Composition          | Fraction and measurement-basis correctness  |
| Units integration    | Compatible measurement contracts            |
| Equivalence          | Valid and invalid substitutions             |
| Historical           | Definition revision preservation            |
| Localisation         | Alias and ambiguity handling                |
| Registry             | Lookup and snapshot consistency             |
| Security             | Malformed and malicious imports             |
| Concurrency          | Consistent simultaneous readers             |
| Recovery             | Failed update recovery                      |
| Offline              | Network-independent operation               |
| Property testing     | Fundamental invariants                      |
| Fuzz testing         | Parser and import resilience                |
| Scale                | Large registries and complex specifications |
| Integration          | Compatibility with existing consumers       |

### 52.3 Acceptance targets

| Metric                                               | Target |
| ---------------------------------------------------- | ------ |
| Approved commodity category coverage                 | 100%   |
| Approved baseline dataset coverage                   | 100%   |
| Approved classification mapping coverage             | 100%   |
| Historical revision preservation                     | 100%   |
| Provenance for authoritative definitions             | 100%   |
| Duplicate canonical identities                       | 0      |
| Unresolved conflicts in activated authoritative data | 0      |
| Silent incompatible substitutions                    | 0      |
| Silent quality-validation failures                   | 0      |
| Unsafe crate-owned Rust                              | 0      |
| Duplicate Ledger Core implementations                | 0      |
| Duplicate Units conversion engines                   | 0      |
| Duplicate Money engines                              | 0      |
| Arbitrary hardcoded commodity-count limits           | 0      |

Universal coverage must be measured against identified, approved datasets and supported schemas.

It is not possible to guarantee that every undocumented, privately traded or historical commodity worldwide has already been catalogued. The architecture must make continuous expansion possible.

### 53\. Documentation standards

Every implemented source file shall have an associated design contract reconciled with the repository's applicable documentation requirements.

| Section             | Required information                |
| ------------------- | ----------------------------------- |
| PURPOSE             | Why the component exists            |
| STATUS              | Readiness and implementation state  |
| SCOPE               | Responsibilities owned              |
| NON_SCOPE           | Responsibilities excluded           |
| PUBLIC_CONTRACTS    | Types and interfaces                |
| DEPENDENCIES        | Permitted dependency direction      |
| INVARIANTS          | Mandatory correctness properties    |
| DATA_MODEL          | Canonical representation            |
| ERROR_SEMANTICS     | Failure behaviour                   |
| SECURITY            | Trust boundaries and threats        |
| CONCURRENCY         | Snapshot and shared-state behaviour |
| RESOURCE_MANAGEMENT | Computational requirements          |
| COMPATIBILITY       | Existing and future consumers       |
| VERIFICATION        | Required test evidence              |
| ACCEPTANCE_CRITERIA | Completion requirements             |
| FREEZE_CRITERIA     | Interface stability requirements    |

Empty modules, placeholder functions, fabricated commodity specifications and unverified datasets must not satisfy implementation acceptance requirements.

### 54\. D4 design readiness

The proposed crate shall achieve D4 only after complete architectural reconciliation and verification.

| Requirement               | Required completion evidence                 |
| ------------------------- | -------------------------------------------- |
| Repository reconciliation | Complete relevant source audit               |
| Responsibility ownership  | Verified non-duplication matrix              |
| Dependency architecture   | Acyclic Cargo dependency graph               |
| Commodity identity        | Complete canonical contracts                 |
| Classification            | Complete mapping semantics                   |
| Specifications            | Complete constraint semantics                |
| Grades                    | Complete conformity contracts                |
| Units integration         | Verified quantity and measurement boundaries |
| Registry                  | Complete versioning and snapshot contracts   |
| Data governance           | Approved authoritative sources and licensing |
| Security                  | Complete threat model                        |
| Migration                 | Verified consumer migration contracts        |
| Verification              | Complete acceptance specifications           |
| Documentation             | Individual file-level contracts              |

### 55\. Production-readiness checklist

### Commodities acceptance criteria

0/37

Complete repository and governance reconciliation

Canonical commodity identity

Universal classification architecture

Agricultural commodities

Livestock and animal commodities

Metals and minerals

Energy commodities

Forestry and marine commodities

Industrial materials

Recycled materials

Water and environmental references

International classification standards

Commodity characteristic schemas

Specification validation

Grade evaluation

Quality evidence

Composition validation

Commodity equivalence

Origin references

Certification references

Historical definitions

Custom commodity registration

Localisation

Units integration

Currency and Money separation

Financial Instruments integration

Inventory integration

Costing integration

Accounting integration

Ledger Core non-duplication

Offline operation

Authenticated registry updates

Organisation isolation

Resource-aware execution

Complete file-level documentation

Passing workspace and integration tests

Independent readiness verification

Future acceptance checklist, not a representation of completed implementation work.

### 56\. Expanded Vimbai common architecture

Following the Currency, Financial Instruments, Units and Commodities designs, the proposed common foundation shall become:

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

Existing source files shall remain until their migration or continued ownership has been explicitly established.

### 57\. Final foundation architecture

The four proposed specialist foundations must remain independent in responsibility while interoperating through stable contracts.

Currency

What monetary denomination is being used?

Money

What exact monetary amount is represented?

Units

How much physical or commercial quantity exists?

Commodities

What physical resource or standardised material is involved?

Financial Instruments

What contractual financial right or obligation exists?

Business domains

What economic activity occurred?

Accounting

How should that activity be financially recognised?

Ledger Core

How are financial recording invariants preserved?

This separation enables Vimbai to support economic activities across agriculture, mining, manufacturing, energy, financial markets and other industries without turning the common foundation into another accounting engine.

### 58\. Repository verification and outstanding work

| Verification item                                 | Status       |
| ------------------------------------------------- | ------------ |
| Actual repository accessed                        |              |
| Repository commit identified                      | Verified     |
| Common directory inspected                        | Verified     |
| Common Cargo manifest inspected                   | Verified     |
| Currency design document identified               | Verified     |
| Financial Instruments design identified           | Verified     |
| Units design document identified                  | Verified     |
| Commodities directory existence checked           | Not present  |
| Inventory source inspected                        | Partial      |
| Accounting measures inspected                     | Partial      |
| Ledger Core public interface inspected            | Verified     |
| Repository governance inspected                   | Partial      |
| Complete preceding design-document reconciliation | Outstanding  |
| Repository-wide commodity consumer audit          | Outstanding  |
| Authoritative commodity dataset acquisition       | Outstanding  |
| Dataset licensing verification                    | Outstanding  |
| Individual file design contracts                  | Outstanding  |
| Work-claim verification                           | Outstanding  |
| D4 certification                                  | Not achieved |
| Repository modifications                          | None         |

The Repository Manager initially rejected the larger bulk source-reading request because of its output budget. Smaller source reads succeeded, but complete inspection remains outstanding.

The directory hierarchy, proposed Rust contracts, commodity classifications and responsibility boundaries are architectural proposals rather than claims about existing implementation.

The ultimate objective is for `vimbai_commodities` to become Vimbai's universal commodity reference infrastructure, supporting documented commodities worldwide, from locally traded agricultural produce to global industrial resources, without duplicating Units, Currency, Financial Instruments, Accounting or Ledger Core.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/commodities/COMMODITIES-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/commodities/COMMODITIES-DESIGN.md#L2625). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: Commodity grade identity and compatible quantity basis are independent; retain declared grade editions without merging equal measurements. See [K02](COMMODITIES-ACCEPTANCE-172.md#k02) (proposed NotRun).

File-specific proposed acceptance (NotRun): K02: two synthetic merchandise lots each have 25 kg but distinct grade IDs; keep both records and reject equivalence without a separately supported grade mapping.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev172: Commodities file-level implementation readiness

The pinned map contains 451 Rust paths. This overlay adds 438 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](COMMODITIES-ACCEPTANCE-172.md) documents the qualified boundary; new acceptance is NotRun. Some specialist paths remain outside this batch. This area remains design-only. No source or workflow changed.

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
| FC-254 | `delivery/reference.rs` | `commercial/delivery_location_reference.rs`, `commercial/deliverable_specification.rs` |
| FC-256 | `grades/specifications.rs` | `grades/grade_definition.rs`, `grades/grade_requirement.rs`, `specifications/specification_version.rs` |
| FC-257 | `history/mapping.rs` | `historical/historical_lookup.rs`, `definition/commodity_alias.rs` |
| FC-260 | `identity/registry.rs` | `identity/identity_resolution.rs`, `identity/commodity_id.rs`, `registry/lookup.rs` |
| FC-263 | `pricing/reference.rs` | `commercial/benchmark_reference.rs`, `commercial/commercial_quantity_basis.rs` |
| FC-264 | `quality/evidence.rs` | `quality/quality_evidence.rs`, `quality/quality_evaluation.rs`, `quality/quality_status.rs` |
| FC-266 | `quantity/basis.rs` | `measurement/measurement_basis.rs`, `measurement/dry_basis.rs`, `measurement/wet_basis.rs`, `measurement/gross_basis.rs`, `measurement/net_basis.rs`, `measurement/moisture_context.rs` |

### Decisions

| Question | Decision |
| --- | --- |
| Quotation basis | FC-263 has no `pricing` folder here, rightly: prices belong to Market Data. What a quote is per (grade, place, unit) is held in `commercial/` |
| Moisture | The basis must be stated. 1,000 kg at 12% moisture of the wet weight is 880 kg dry. No moisture, density or purity is ever assumed |
| Missing test result | "Unresolved". It is not a pass and not a fail |

### One definition each

These pairs share a name and would define the same thing twice. The file on the left defines it. The one on the right uses it and adds only
what its own folder needs.

| Defines | Uses |
| --- | --- |
| `grades/grade_equivalence.rs` | `equivalence/grade_equivalence.rs` |
| `quality/quality_profile.rs` | `categories/agriculture/cereals/quality_profile.rs` |
| `sustainability/recycled_content.rs` | `categories/recycled/recycled_content.rs` |

### Still open

- Grade and quality standards are often licensed. None is chosen.

No test named in this design has been run.
