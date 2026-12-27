**Status:** design specification. It is not evidence that anything described here is implemented. **Start with "How the two halves fit together", the last section.**

### VIMBAI — Universal Units of Measurement Infrastructure

### Comprehensive design document for `common/units/`

The `vimbai_units` crate shall become Vimbai's authoritative foundation for units of measurement, quantities, physical dimensions, measurement systems, unit conversions and measurement-related reference data.

It shall support every recognised measurement system worldwide, including international, national, regional, historical, traditional, scientific, industrial, commercial and custom measurement units.

Vimbai must be capable of representing economic activities involving anything from milligrams of medicine, litres of fuel and kilograms of maize to megawatt-hours of electricity, tonnes of minerals, hectares of agricultural land and billions of manufactured products.

The crate must provide this infrastructure without duplicating Currency, Money, Financial Instruments, Accounting, Assets, Inventory, Costing, Ledger Core or other existing components.

### 1\. Repository verification

| Property                | Verified information                     |
| ----------------------- | ---------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                   |
| Inspected commit        | ec73d6eff45b849333c6e1501a3b381b6d2f7661 |
| Proposed directory      | rust/crates/common/units/                |
| Proposed package        | vimbai_units                             |
| Architecture layer      | Common foundation                        |
| Language                | Safe Rust                                |
| Target design readiness | D4                                       |
| Proposed document       | UNITS-DESIGN.md                          |

### 1.1 Existing common directory

The actual repository currently contains the Currency and Financial Instruments design documents from the preceding work.

```text
rust/crates/common/
├── Cargo.toml
├── currency/
│   └── CURRENCY-DESIGN.md
├── financial_instruments/
│   └── FINANCIAL-INSTRUMENTS.md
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

There is currently no independent `units/` crate under `common/`.

The design must therefore introduce a new common foundation while reconciling existing quantity and measurement functionality elsewhere in the repository.

[Verified repository directory](https://github.com/Benwellonedge28/Vimbai/tree/ec73d6eff45b849333c6e1501a3b381b6d2f7661/rust/crates/common).

### 1.2 Existing source-code findings

The repository already contains quantity-related functionality, but the inspected implementations do not share a universal measurement infrastructure.

| Existing source file                                 | Verified behaviour                                                      | Required improvement                                                                      |
| ---------------------------------------------------- | ----------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| common/src/numbers.rs                                | Floating-point rounding helpers, including two-decimal money rounding   | Do not reuse monetary rounding as universal quantity precision                            |
| common/src/lib.rs                                    | Shared numeric helpers and authoritative Money export                   | Preserve existing shared responsibilities                                                 |
| domains/assets/src/inventory.rs                      | Inventory quantities, unit costs and prices represented using f64       | Introduce dimension-aware quantities and reconcile exact monetary values                  |
| calculations/cost_accounting/src/equivalent_units.rs | Process-costing quantities and completion factors represented using f64 | Introduce typed quantity inputs while retaining costing algorithms                        |
| domains/accounting/src/measures.rs                   | Measurement vocabulary restricted to money, percent and count           | Enable extensible measurement references                                                  |
| domains/invoicing/src/invoices.rs                    | Invoice line amounts aggregated using Money                             | Preserve monetary aggregation and introduce validated quantity contracts where applicable |
| kernel/ledger-core/src/lib.rs                        | Double-entry validation, hash-chain and reversal interfaces             | Do not duplicate ledger responsibilities                                                  |

### 1.3 Verified inventory implementation

The existing inventory source contains:

```rust
pub struct Purchase {
    pub date: String,
    pub quantity: f64,
    pub unit_cost: f64,
}
```

This representation does not independently identify whether a quantity represents kilograms, litres, tonnes, boxes or individual items.

Consequently, the inventory calculation cannot enforce dimensional compatibility from the quantity type alone.

The new Units crate shall provide that capability. Inventory valuation algorithms such as FIFO and weighted average must remain in their existing owning components.

### 1.4 Verified accounting measurement implementation

The existing accounting measurement module contains:

```rust
const UNITS: [&str; 3] = [
    "money",
    "percent",
    "count"
];
```

The proposed Units infrastructure shall allow accounting and reporting components to consume an extensible measurement vocabulary without introducing a new accounting measurement engine.

### 1.5 Repository governance

The retrieved portion of the repository's `AGENTS.md` establishes mandatory requirements for financial correctness, offline-first operation, database neutrality, explicit responsibility ownership, resource awareness, reproducibility, backward compatibility, internationalisation and architectural consistency.

It also requires comprehensive repository discovery and an authorised work claim before substantive normative design work.

The present document is therefore a proposed architecture for review, not a frozen or approved D4 specification. Complete governance reconciliation, work-claim verification and consumer inspection remain necessary.

Verified sources:

* [Inventory](https://github.com/Benwellonedge28/Vimbai/blob/ec73d6eff45b849333c6e1501a3b381b6d2f7661/rust/crates/domains/assets/src/inventory.rs)

* [Equivalent units](https://github.com/Benwellonedge28/Vimbai/blob/ec73d6eff45b849333c6e1501a3b381b6d2f7661/rust/crates/calculations/cost_accounting/src/equivalent_units.rs)

* [Accounting measures](https://github.com/Benwellonedge28/Vimbai/blob/ec73d6eff45b849333c6e1501a3b381b6d2f7661/rust/crates/domains/accounting/src/measures.rs)

* [Ledger Core](https://github.com/Benwellonedge28/Vimbai/blob/ec73d6eff45b849333c6e1501a3b381b6d2f7661/rust/crates/kernel/ledger-core/src/lib.rs)

* [AGENTS.md](https://github.com/Benwellonedge28/Vimbai/blob/ec73d6eff45b849333c6e1501a3b381b6d2f7661/AGENTS.md)

### 2\. Institutional purpose

The Units crate shall provide a single authoritative measurement vocabulary throughout Vimbai.

Every Vimbai component that consumes physical quantities, commercial quantities, dimensions, measurement units or conversion relationships should use compatible contracts from this foundation.

### 2.1 Fundamental objectives

| Objective               | Requirement                                                                    |
| ----------------------- | ------------------------------------------------------------------------------ |
| Universal coverage      | All recognised measurement systems                                             |
| Extensibility           | New units without recompiling existing consumers where semantics are supported |
| Exactness               | Exact quantities and conversions wherever mathematically possible              |
| Dimensional correctness | Prevent incompatible measurements                                              |
| Historical preservation | Retain historical measurement definitions                                      |
| Internationalisation    | Support every country, territory and language                                  |
| Offline-first           | Core measurement operations without connectivity                               |
| Sovereignty             | Support independently managed registries                                       |
| Determinism             | Reproducible measurement calculations                                          |
| Scalability             | No arbitrary hardcoded quantity or unit limits                                 |
| Interoperability        | International measurement standards                                            |
| Resilience              | Failed registry updates cannot corrupt active definitions                      |
| Modularity              | No duplicated accounting or domain responsibilities                            |
| Accessibility           | Measurement recognition independent of subscription tiers                      |
| Longevity               | Accommodate future measurement systems                                         |

### 3\. Architectural boundaries

### 3.1 Responsibility ownership

| Responsibility                         | Authoritative component                           |
| -------------------------------------- | ------------------------------------------------- |
| Unit identity                          | Units                                             |
| Unit definitions                       | Units                                             |
| Physical dimensions                    | Units                                             |
| Quantity representation                | Units                                             |
| Measurement systems                    | Units                                             |
| Dimensional analysis                   | Units                                             |
| Unit conversion                        | Units                                             |
| Measurement uncertainty representation | Units                                             |
| Packaging measurement definitions      | Units                                             |
| Currency identity                      | Currency                                          |
| Monetary arithmetic                    | Money / Common                                    |
| Exchange rates                         | FX infrastructure                                 |
| Securities and instrument definitions  | Financial Instruments                             |
| Commodity identities                   | Commodities infrastructure, if established        |
| Product identities                     | Product-owning domain                             |
| Inventory quantities and movements     | Assets / Inventory                                |
| Inventory valuation                    | Assets and applicable calculations                |
| Production costing                     | Costing                                           |
| Equivalent-unit calculations           | Cost Accounting                                   |
| Financial statements                   | Accounting / Reporting                            |
| Measurement-derived statistics         | Statistical calculation infrastructure            |
| Journal entries                        | Accounting / Ledger Services                      |
| Ledger integrity                       | Ledger Core                                       |
| Calendar arithmetic                    | Existing dates and future calendar infrastructure |
| User permissions                       | RBAC, ABAC and Security                           |
| Persistent storage                     | Database adapters                                 |
| Registry distribution                  | Synchronisation infrastructure                    |

### 3.2 Conceptual architecture

Proposed consumption architecture, subject to Cargo dependency reconciliation.

### 3.3 Prohibited responsibilities

The Units crate must not independently implement:

* Inventory management or stock movements.

* Warehouse management.

* Product catalogues or commodity registries.

* Financial instrument valuation.

* Currency exchange.

* Monetary arithmetic engines.

* Financial accounting or journal posting.

* Ledger balances or ledger hash chains.

* Production planning and manufacturing.

* Cost allocation or equivalent-unit costing.

* Scientific simulation engines.

* Sensor drivers or hardware communication.

* Statistical analysis engines.

* Database engines or synchronisation protocols.

### 4\. Universal measurement coverage

Vimbai shall not restrict measurement support to kilograms, litres, metres and individual items.

### 4.1 International System of Units — SI

All seven SI base units must be supported.

| Dimension                 | Base unit | Symbol |
| ------------------------- | --------- | ------ |
| Length                    | Metre     | m      |
| Mass                      | Kilogram  | kg     |
| Time                      | Second    | s      |
| Electric current          | Ampere    | A      |
| Thermodynamic temperature | Kelvin    | K      |
| Amount of substance       | Mole      | mol    |
| Luminous intensity        | Candela   | cd     |

All SI derived units, prefixes and valid compound-unit expressions shall be supported.

### 4.2 SI prefixes

| Prefix | Symbol | Factor |
| ------ | ------ | ------ |
| Quetta | Q      | 10³⁰   |
| Ronna  | R      | 10²⁷   |
| Yotta  | Y      | 10²⁴   |
| Zetta  | Z      | 10²¹   |
| Exa    | E      | 10¹⁸   |
| Peta   | P      | 10¹⁵   |
| Tera   | T      | 10¹²   |
| Giga   | G      | 10⁹    |
| Mega   | M      | 10⁶    |
| Kilo   | k      | 10³    |
| Hecto  | h      | 10²    |
| Deca   | da     | 10¹    |
| Deci   | d      | 10⁻¹   |
| Centi  | c      | 10⁻²   |
| Milli  | m      | 10⁻³   |
| Micro  | μ      | 10⁻⁶   |
| Nano   | n      | 10⁻⁹   |
| Pico   | p      | 10⁻¹²  |
| Femto  | f      | 10⁻¹⁵  |
| Atto   | a      | 10⁻¹⁸  |
| Zepto  | z      | 10⁻²¹  |
| Yocto  | y      | 10⁻²⁴  |
| Ronto  | r      | 10⁻²⁷  |
| Quecto | q      | 10⁻³⁰  |

Prefixes shall be represented through versioned standard definitions rather than fixed application-wide branching logic.

### 4.3 Measurement categories

| Category              | Examples                                       |
| --------------------- | ---------------------------------------------- |
| Length                | Millimetre, metre, kilometre, inch, foot, mile |
| Mass                  | Microgram, gram, kilogram, tonne, pound, ounce |
| Area                  | Square metre, hectare, acre                    |
| Volume                | Millilitre, litre, cubic metre, gallon, barrel |
| Time                  | Nanosecond, second, minute, hour               |
| Temperature           | Kelvin, Celsius, Fahrenheit                    |
| Speed                 | Metres per second, kilometres per hour, knot   |
| Acceleration          | Metres per second squared                      |
| Force                 | Newton, pound-force                            |
| Pressure              | Pascal, bar, atmosphere, psi                   |
| Energy                | Joule, calorie, kilowatt-hour, BTU             |
| Power                 | Watt, kilowatt, megawatt, horsepower           |
| Frequency             | Hertz, kilohertz, gigahertz                    |
| Electrical current    | Ampere                                         |
| Voltage               | Volt                                           |
| Resistance            | Ohm                                            |
| Electrical charge     | Coulomb, ampere-hour                           |
| Capacitance           | Farad                                          |
| Magnetic flux         | Weber                                          |
| Magnetic flux density | Tesla                                          |
| Radiation             | Becquerel, gray, sievert                       |
| Light                 | Candela, lumen, lux                            |
| Substance             | Mole, millimole                                |
| Concentration         | Moles per litre, milligrams per litre          |
| Density               | Kilograms per cubic metre                      |
| Flow rate             | Litres per minute, cubic metres per second     |
| Digital information   | Bit, byte, kilobyte, kibibyte                  |
| Data transmission     | Bits per second, megabits per second           |
| Angle                 | Radian, degree, revolution                     |
| Count                 | Item, pair, dozen, gross                       |
| Ratios                | Percent, basis point, parts per million        |
| Labour                | Person-hour, person-day                        |
| Transport             | Passenger-kilometre, tonne-kilometre           |
| Environmental         | Kilograms of CO₂ equivalent                    |
| Commercial packaging  | Bag, carton, pallet, crate                     |
| Agricultural output   | Tonnes per hectare                             |
| Manufacturing         | Pieces per hour, machine-hour                  |
| Financial quantities  | Shares, contracts, lots, fund units            |

Physical dimension alone must not determine semantic compatibility.

For example, a count of shares must not automatically be interchangeable with a count of livestock.

### 5\. Global measurement systems

The crate shall support international and local measurement systems, including historical systems.

| Measurement system                | Required support                  |
| --------------------------------- | --------------------------------- |
| International System of Units     | Yes                               |
| Metric systems                    | Yes                               |
| Imperial system                   | Yes                               |
| United States customary system    | Yes                               |
| Troy weight                       | Yes                               |
| Avoirdupois weight                | Yes                               |
| Apothecaries' historical systems  | Yes                               |
| CGS systems                       | Yes                               |
| Atomic units                      | Yes                               |
| Natural units                     | Yes                               |
| Astronomical units                | Yes                               |
| Nautical measurements             | Yes                               |
| Traditional African measurements  | Extensible documented definitions |
| Traditional Asian measurements    | Extensible documented definitions |
| Traditional European measurements | Extensible documented definitions |
| Traditional American measurements | Extensible documented definitions |
| Traditional Oceanian measurements | Extensible documented definitions |
| Industry-specific systems         | Yes                               |
| Organisation-specific systems     | Yes                               |
| Historical measurement systems    | Yes                               |
| Future measurement systems        | Extensible                        |

Traditional measurements must retain their geographical, cultural, historical and commodity-specific context.

Vimbai must not assume that a traditional unit with the same name has the same magnitude everywhere.

### 6\. Comprehensive target directory structure

The following is the proposed expansion of the actual `common/` directory.

```text
rust/crates/common/units/
│
├── Cargo.toml
├── README.md
├── UNITS-DESIGN.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   │
│   ├── identity/
│   │   ├── mod.rs
│   │   ├── unit_id.rs
│   │   ├── definition_id.rs
│   │   ├── dimension_id.rs
│   │   ├── quantity_kind_id.rs
│   │   ├── system_id.rs
│   │   ├── namespace.rs
│   │   ├── external_identifier.rs
│   │   ├── canonical_identity.rs
│   │   ├── identity_resolution.rs
│   │   └── collision.rs
│   │
│   ├── definition/
│   │   ├── mod.rs
│   │   ├── unit.rs
│   │   ├── unit_kind.rs
│   │   ├── symbol.rs
│   │   ├── name.rs
│   │   ├── alias.rs
│   │   ├── reference_unit.rs
│   │   ├── definition_version.rs
│   │   ├── effective_period.rs
│   │   ├── definition_status.rs
│   │   └── extensions.rs
│   │
│   ├── dimensions/
│   │   ├── mod.rs
│   │   ├── dimension.rs
│   │   ├── dimension_vector.rs
│   │   ├── dimension_basis.rs
│   │   ├── dimension_exponent.rs
│   │   ├── dimensional_equation.rs
│   │   ├── compatibility.rs
│   │   ├── dimensional_analysis.rs
│   │   ├── dimensionless.rs
│   │   ├── physical/
│   │   │   ├── mod.rs
│   │   │   ├── length.rs
│   │   │   ├── mass.rs
│   │   │   ├── time.rs
│   │   │   ├── electric_current.rs
│   │   │   ├── temperature.rs
│   │   │   ├── substance.rs
│   │   │   └── luminous_intensity.rs
│   │   └── semantic/
│   │       ├── mod.rs
│   │       ├── quantity_kind.rs
│   │       ├── count_kind.rs
│   │       ├── ratio_kind.rs
│   │       ├── angle_kind.rs
│   │       ├── information_kind.rs
│   │       └── compatibility.rs
│   │
│   ├── quantities/
│   │   ├── mod.rs
│   │   ├── quantity.rs
│   │   ├── quantity_value.rs
│   │   ├── quantity_kind.rs
│   │   ├── quantity_reference.rs
│   │   ├── measured_quantity.rs
│   │   ├── estimated_quantity.rs
│   │   ├── exact_quantity.rs
│   │   ├── discrete_quantity.rs
│   │   ├── continuous_quantity.rs
│   │   ├── signed_quantity.rs
│   │   ├── nonnegative_quantity.rs
│   │   ├── quantity_range.rs
│   │   ├── quantity_interval.rs
│   │   ├── quantity_collection.rs
│   │   └── arithmetic/
│   │       ├── mod.rs
│   │       ├── addition.rs
│   │       ├── subtraction.rs
│   │       ├── multiplication.rs
│   │       ├── division.rs
│   │       ├── exponentiation.rs
│   │       ├── comparison.rs
│   │       ├── aggregation.rs
│   │       └── normalization.rs
│   │
│   ├── numeric/
│   │   ├── mod.rs
│   │   ├── exact_value.rs
│   │   ├── decimal_reference.rs
│   │   ├── rational_reference.rs
│   │   ├── symbolic_factor.rs
│   │   ├── approximate_value.rs
│   │   ├── numeric_policy.rs
│   │   ├── representability.rs
│   │   └── checked_operations.rs
│   │
│   ├── systems/
│   │   ├── mod.rs
│   │   ├── measurement_system.rs
│   │   ├── system_definition.rs
│   │   ├── system_registry.rs
│   │   ├── system_mapping.rs
│   │   ├── si/
│   │   │   ├── mod.rs
│   │   │   ├── base_units.rs
│   │   │   ├── derived_units.rs
│   │   │   ├── accepted_non_si.rs
│   │   │   ├── prefixes.rs
│   │   │   └── coherent_units.rs
│   │   ├── metric/
│   │   │   ├── mod.rs
│   │   │   ├── definitions.rs
│   │   │   └── mapping.rs
│   │   ├── imperial/
│   │   │   ├── mod.rs
│   │   │   ├── definitions.rs
│   │   │   └── mapping.rs
│   │   ├── us_customary/
│   │   │   ├── mod.rs
│   │   │   ├── definitions.rs
│   │   │   └── mapping.rs
│   │   ├── cgs/
│   │   ├── troy/
│   │   ├── avoirdupois/
│   │   ├── apothecaries/
│   │   ├── nautical/
│   │   ├── astronomical/
│   │   ├── atomic/
│   │   ├── natural/
│   │   ├── traditional/
│   │   │   ├── mod.rs
│   │   │   ├── regional_definition.rs
│   │   │   ├── contextual_definition.rs
│   │   │   ├── historical_definition.rs
│   │   │   └── regional_mapping.rs
│   │   └── custom/
│   │       ├── mod.rs
│   │       ├── custom_system.rs
│   │       └── registration.rs
│   │
│   ├── prefixes/
│   │   ├── mod.rs
│   │   ├── prefix.rs
│   │   ├── decimal_prefix.rs
│   │   ├── binary_prefix.rs
│   │   ├── prefix_registry.rs
│   │   ├── prefix_application.rs
│   │   └── validation.rs
│   │
│   ├── categories/
│   │   ├── mod.rs
│   │   ├── mechanical/
│   │   │   ├── mod.rs
│   │   │   ├── length.rs
│   │   │   ├── area.rs
│   │   │   ├── volume.rs
│   │   │   ├── mass.rs
│   │   │   ├── velocity.rs
│   │   │   ├── acceleration.rs
│   │   │   ├── force.rs
│   │   │   ├── torque.rs
│   │   │   ├── pressure.rs
│   │   │   ├── density.rs
│   │   │   └── viscosity.rs
│   │   ├── thermal/
│   │   │   ├── mod.rs
│   │   │   ├── temperature.rs
│   │   │   ├── temperature_interval.rs
│   │   │   ├── heat.rs
│   │   │   ├── heat_capacity.rs
│   │   │   └── thermal_conductivity.rs
│   │   ├── energy/
│   │   │   ├── mod.rs
│   │   │   ├── energy.rs
│   │   │   ├── power.rs
│   │   │   ├── energy_density.rs
│   │   │   └── specific_energy.rs
│   │   ├── electrical/
│   │   │   ├── mod.rs
│   │   │   ├── current.rs
│   │   │   ├── voltage.rs
│   │   │   ├── resistance.rs
│   │   │   ├── conductance.rs
│   │   │   ├── capacitance.rs
│   │   │   ├── inductance.rs
│   │   │   ├── charge.rs
│   │   │   ├── magnetic_flux.rs
│   │   │   └── magnetic_flux_density.rs
│   │   ├── chemical/
│   │   │   ├── mod.rs
│   │   │   ├── amount_of_substance.rs
│   │   │   ├── concentration.rs
│   │   │   ├── molar_mass.rs
│   │   │   └── catalytic_activity.rs
│   │   ├── optical/
│   │   │   ├── mod.rs
│   │   │   ├── luminous_intensity.rs
│   │   │   ├── luminous_flux.rs
│   │   │   ├── illuminance.rs
│   │   │   └── luminance.rs
│   │   ├── radiation/
│   │   │   ├── mod.rs
│   │   │   ├── activity.rs
│   │   │   ├── absorbed_dose.rs
│   │   │   └── equivalent_dose.rs
│   │   ├── acoustic/
│   │   │   ├── mod.rs
│   │   │   ├── frequency.rs
│   │   │   ├── sound_pressure.rs
│   │   │   └── sound_level.rs
│   │   ├── temporal/
│   │   │   ├── mod.rs
│   │   │   ├── duration.rs
│   │   │   ├── frequency.rs
│   │   │   └── calendar_unit_reference.rs
│   │   ├── angular/
│   │   │   ├── mod.rs
│   │   │   ├── plane_angle.rs
│   │   │   ├── solid_angle.rs
│   │   │   └── angular_velocity.rs
│   │   ├── digital/
│   │   │   ├── mod.rs
│   │   │   ├── information.rs
│   │   │   ├── storage_capacity.rs
│   │   │   ├── transmission_rate.rs
│   │   │   └── processing_rate.rs
│   │   ├── commercial/
│   │   │   ├── mod.rs
│   │   │   ├── item.rs
│   │   │   ├── pair.rs
│   │   │   ├── dozen.rs
│   │   │   ├── gross.rs
│   │   │   ├── batch.rs
│   │   │   └── lot.rs
│   │   ├── labour/
│   │   │   ├── mod.rs
│   │   │   ├── person_hour.rs
│   │   │   ├── person_day.rs
│   │   │   └── machine_hour.rs
│   │   ├── transport/
│   │   │   ├── mod.rs
│   │   │   ├── passenger_distance.rs
│   │   │   ├── freight_distance.rs
│   │   │   └── fuel_efficiency.rs
│   │   ├── environmental/
│   │   │   ├── mod.rs
│   │   │   ├── emission_quantity.rs
│   │   │   ├── carbon_equivalent.rs
│   │   │   └── water_consumption.rs
│   │   └── financial/
│   │       ├── mod.rs
│   │       ├── share_quantity.rs
│   │       ├── contract_quantity.rs
│   │       ├── fund_unit_quantity.rs
│   │       └── trading_lot_reference.rs
│   │
│   ├── derived/
│   │   ├── mod.rs
│   │   ├── derived_unit.rs
│   │   ├── compound_unit.rs
│   │   ├── unit_product.rs
│   │   ├── unit_quotient.rs
│   │   ├── unit_power.rs
│   │   ├── expression.rs
│   │   ├── simplification.rs
│   │   ├── canonicalization.rs
│   │   └── equivalence.rs
│   │
│   ├── conversion/
│   │   ├── mod.rs
│   │   ├── conversion_request.rs
│   │   ├── conversion_result.rs
│   │   ├── conversion_factor.rs
│   │   ├── conversion_rule.rs
│   │   ├── conversion_policy.rs
│   │   ├── engine.rs
│   │   ├── compatibility.rs
│   │   ├── linear/
│   │   │   ├── mod.rs
│   │   │   ├── scale.rs
│   │   │   ├── rational_factor.rs
│   │   │   └── inverse.rs
│   │   ├── affine/
│   │   │   ├── mod.rs
│   │   │   ├── scale_offset.rs
│   │   │   ├── absolute_value.rs
│   │   │   ├── interval.rs
│   │   │   └── inverse.rs
│   │   ├── nonlinear/
│   │   │   ├── mod.rs
│   │   │   ├── transformation.rs
│   │   │   ├── logarithmic.rs
│   │   │   ├── reciprocal.rs
│   │   │   ├── domain.rs
│   │   │   └── inverse.rs
│   │   ├── contextual/
│   │   │   ├── mod.rs
│   │   │   ├── context.rs
│   │   │   ├── context_schema.rs
│   │   │   ├── required_parameters.rs
│   │   │   ├── density_reference.rs
│   │   │   ├── packaging_reference.rs
│   │   │   ├── calendar_reference.rs
│   │   │   ├── commodity_reference.rs
│   │   │   └── context_validation.rs
│   │   ├── graph/
│   │   │   ├── mod.rs
│   │   │   ├── conversion_graph.rs
│   │   │   ├── edge.rs
│   │   │   ├── path.rs
│   │   │   ├── path_resolution.rs
│   │   │   ├── cycle_validation.rs
│   │   │   ├── consistency.rs
│   │   │   └── ambiguity.rs
│   │   └── evidence/
│   │       ├── mod.rs
│   │       ├── conversion_trace.rs
│   │       ├── factor_reference.rs
│   │       ├── context_reference.rs
│   │       ├── precision_evidence.rs
│   │       └── reproducibility.rs
│   │
│   ├── packaging/
│   │   ├── mod.rs
│   │   ├── package_unit.rs
│   │   ├── package_definition.rs
│   │   ├── package_content.rs
│   │   ├── package_hierarchy.rs
│   │   ├── package_quantity.rs
│   │   ├── fixed_content.rs
│   │   ├── variable_content.rs
│   │   ├── nested_package.rs
│   │   ├── mixed_content.rs
│   │   ├── product_reference.rs
│   │   ├── gross_quantity.rs
│   │   ├── net_quantity.rs
│   │   ├── tare_quantity.rs
│   │   ├── packaging_conversion.rs
│   │   └── validation.rs
│   │
│   ├── ratios/
│   │   ├── mod.rs
│   │   ├── ratio.rs
│   │   ├── percentage.rs
│   │   ├── basis_point.rs
│   │   ├── parts_per_million.rs
│   │   ├── parts_per_billion.rs
│   │   ├── proportion.rs
│   │   ├── rate.rs
│   │   └── ratio_kind.rs
│   │
│   ├── precision/
│   │   ├── mod.rs
│   │   ├── precision_policy.rs
│   │   ├── decimal_places.rs
│   │   ├── significant_figures.rs
│   │   ├── resolution.rs
│   │   ├── rounding_mode.rs
│   │   ├── rounding_reference.rs
│   │   ├── quantization.rs
│   │   ├── tolerance.rs
│   │   ├── error_bounds.rs
│   │   └── precision_validation.rs
│   │
│   ├── uncertainty/
│   │   ├── mod.rs
│   │   ├── uncertainty.rs
│   │   ├── standard_uncertainty.rs
│   │   ├── expanded_uncertainty.rs
│   │   ├── relative_uncertainty.rs
│   │   ├── coverage_factor.rs
│   │   ├── confidence_reference.rs
│   │   ├── uncertainty_interval.rs
│   │   ├── propagation_contract.rs
│   │   └── measurement_quality.rs
│   │
│   ├── measurement/
│   │   ├── mod.rs
│   │   ├── measurement.rs
│   │   ├── observation_reference.rs
│   │   ├── measurement_method.rs
│   │   ├── measurement_condition.rs
│   │   ├── measurement_timestamp.rs
│   │   ├── instrument_reference.rs
│   │   ├── calibration_reference.rs
│   │   ├── measured_value.rs
│   │   ├── nominal_value.rs
│   │   ├── estimated_value.rs
│   │   └── quality_status.rs
│   │
│   ├── standards/
│   │   ├── mod.rs
│   │   ├── standard_reference.rs
│   │   ├── standard_version.rs
│   │   ├── si_brochure/
│   │   ├── iso_80000/
│   │   ├── iec_80000/
│   │   ├── ucum/
│   │   │   ├── mod.rs
│   │   │   ├── code.rs
│   │   │   ├── grammar.rs
│   │   │   ├── mapping.rs
│   │   │   └── validation.rs
│   │   ├── unece_rec20/
│   │   │   ├── mod.rs
│   │   │   ├── code.rs
│   │   │   ├── mapping.rs
│   │   │   └── validation.rs
│   │   ├── unece_rec21/
│   │   ├── qudt/
│   │   ├── om/
│   │   ├── oiml/
│   │   ├── iec_binary_prefixes/
│   │   └── cross_reference/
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
│   │   │   ├── symbol.rs
│   │   │   ├── alias.rs
│   │   │   ├── dimension.rs
│   │   │   ├── quantity_kind.rs
│   │   │   ├── system.rs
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
│   ├── custom/
│   │   ├── mod.rs
│   │   ├── custom_unit.rs
│   │   ├── custom_dimension.rs
│   │   ├── custom_quantity_kind.rs
│   │   ├── custom_conversion.rs
│   │   ├── schema.rs
│   │   ├── registration.rs
│   │   └── validation.rs
│   │
│   ├── historical/
│   │   ├── mod.rs
│   │   ├── historical_unit.rs
│   │   ├── historical_definition.rs
│   │   ├── historical_conversion.rs
│   │   ├── historical_lookup.rs
│   │   ├── predecessor.rs
│   │   ├── successor.rs
│   │   └── timeline.rs
│   │
│   ├── geography/
│   │   ├── mod.rs
│   │   ├── jurisdiction_reference.rs
│   │   ├── regional_usage.rs
│   │   ├── regional_variant.rs
│   │   └── geographic_resolution.rs
│   │
│   ├── localisation/
│   │   ├── mod.rs
│   │   ├── locale_reference.rs
│   │   ├── localised_name.rs
│   │   ├── localised_symbol.rs
│   │   ├── plural_forms.rs
│   │   ├── display_metadata.rs
│   │   └── formatting_policy.rs
│   │
│   ├── parsing/
│   │   ├── mod.rs
│   │   ├── tokenizer.rs
│   │   ├── unit_expression.rs
│   │   ├── quantity_expression.rs
│   │   ├── symbol_resolution.rs
│   │   ├── prefix_resolution.rs
│   │   ├── exponent.rs
│   │   ├── ambiguity.rs
│   │   └── parser_limits.rs
│   │
│   ├── formatting/
│   │   ├── mod.rs
│   │   ├── quantity_format.rs
│   │   ├── unit_format.rs
│   │   ├── scientific_notation.rs
│   │   ├── engineering_notation.rs
│   │   ├── compound_notation.rs
│   │   └── canonical_notation.rs
│   │
│   ├── discovery/
│   │   ├── mod.rs
│   │   ├── search.rs
│   │   ├── filter.rs
│   │   ├── symbol_search.rs
│   │   ├── dimension_search.rs
│   │   ├── system_search.rs
│   │   ├── compatible_units.rs
│   │   └── ambiguity.rs
│   │
│   ├── validation/
│   │   ├── mod.rs
│   │   ├── identity.rs
│   │   ├── definition.rs
│   │   ├── dimension.rs
│   │   ├── quantity.rs
│   │   ├── quantity_kind.rs
│   │   ├── conversion.rs
│   │   ├── context.rs
│   │   ├── precision.rs
│   │   ├── packaging.rs
│   │   ├── uncertainty.rs
│   │   ├── registry.rs
│   │   └── validation_report.rs
│   │
│   ├── provenance/
│   │   ├── mod.rs
│   │   ├── source_reference.rs
│   │   ├── publication.rs
│   │   ├── standard_reference.rs
│   │   ├── definition_evidence.rs
│   │   ├── conversion_evidence.rs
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
│   │   ├── legacy_numeric_quantity.rs
│   │   ├── legacy_inventory_quantity.rs
│   │   ├── legacy_accounting_measure.rs
│   │   ├── legacy_invoice_quantity.rs
│   │   ├── legacy_costing_quantity.rs
│   │   ├── legacy_unit_string.rs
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
│       ├── conversion_consistency.rs
│       ├── precision_status.rs
│       ├── integrity_status.rs
│       └── diagnostic.rs
│
├── data/
│   ├── README.md
│   ├── standards/
│   │   ├── si/
│   │   ├── iso_80000/
│   │   ├── iec_80000/
│   │   ├── ucum/
│   │   ├── unece_rec20/
│   │   ├── unece_rec21/
│   │   ├── qudt/
│   │   └── om/
│   ├── systems/
│   │   ├── metric/
│   │   ├── imperial/
│   │   ├── us_customary/
│   │   ├── cgs/
│   │   ├── troy/
│   │   ├── avoirdupois/
│   │   ├── nautical/
│   │   ├── astronomical/
│   │   └── traditional/
│   ├── geographical/
│   │   ├── africa/
│   │   ├── asia/
│   │   ├── europe/
│   │   ├── north_america/
│   │   ├── south_america/
│   │   └── oceania/
│   ├── dimensions/
│   ├── quantity_kinds/
│   ├── prefixes/
│   ├── conversion_definitions/
│   ├── packaging_templates/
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
│   ├── standards/
│   ├── measurement_systems/
│   ├── dimensional_analysis/
│   ├── quantity_arithmetic/
│   ├── conversion_semantics/
│   ├── precision/
│   ├── uncertainty/
│   ├── data_governance/
│   ├── security/
│   ├── migration/
│   ├── verification/
│   └── file_specifications/
│
├── tests/
│   ├── identity/
│   ├── dimensions/
│   ├── quantities/
│   ├── systems/
│   ├── prefixes/
│   ├── standards/
│   ├── derived_units/
│   ├── linear_conversion/
│   ├── affine_conversion/
│   ├── nonlinear_conversion/
│   ├── contextual_conversion/
│   ├── conversion_graph/
│   ├── packaging/
│   ├── ratios/
│   ├── precision/
│   ├── uncertainty/
│   ├── parsing/
│   ├── formatting/
│   ├── custom/
│   ├── historical/
│   ├── localisation/
│   ├── registry/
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
    ├── unit_lookup.rs
    ├── quantity_arithmetic.rs
    ├── dimensional_analysis.rs
    ├── conversion.rs
    ├── expression_parsing.rs
    ├── registry_loading.rs
    └── concurrent_readers.rs
```

All paths above are proposed. They must be implemented only where they represent distinct, justified responsibilities.

Measurement definitions should primarily be data-driven. There must not be a separate Rust implementation for every individual unit of measurement.

### 7\. International measurement standards

The crate shall accommodate multiple international standards and reference vocabularies.

| Standard or authority          | Responsibility                                   |
| ------------------------------ | ------------------------------------------------ |
| BIPM SI Brochure               | International System of Units                    |
| ISO 80000                      | Quantities and units                             |
| IEC 80000                      | Applicable electrical and information quantities |
| UCUM                           | Machine-readable unit expressions                |
| UN/CEFACT Recommendation 20    | International trade unit codes                   |
| UN/CEFACT Recommendation 21    | Package and packaging codes                      |
| QUDT                           | Quantity, unit and dimension interoperability    |
| OM                             | Ontology of units of measure                     |
| OIML                           | Applicable legal metrology references            |
| JCGM VIM                       | International metrology vocabulary               |
| JCGM GUM                       | Measurement uncertainty principles               |
| Unicode CLDR                   | Localised unit names and presentation            |
| IEC binary-prefix standards    | Digital information prefixes                     |
| National metrology authorities | National measurement definitions                 |

Each supported standard must retain its edition, source, licensing conditions and applicable effective dates.

A standard-specific identifier must map to a canonical Vimbai unit identity without creating competing unit definitions.

### 8\. Canonical unit identity

A unit's identity must remain independent of its display name, language, symbol or external standard code.

### 8.1 Identity contracts

| Identity            | Purpose                           |
| ------------------- | --------------------------------- |
| UnitId              | Permanent canonical unit identity |
| UnitDefinitionId    | Immutable definition revision     |
| DimensionId         | Physical dimension identity       |
| QuantityKindId      | Semantic measurement identity     |
| MeasurementSystemId | Measurement system identity       |
| ConversionRuleId    | Canonical conversion rule         |
| RegistrySnapshotId  | Immutable reference-data snapshot |

### 8.2 Namespaces

```text
si/
metric/
imperial/
us_customary/
troy/
nautical/
traditional/
historical/
industry/
organisation/
private/
custom/
```

Namespacing must be extensible.

For example, the symbol `gal` may refer to a US liquid gallon or an imperial gallon. Vimbai must not resolve that ambiguity silently.

### 9\. Canonical unit definition

The following is an illustrative proposed Rust contract.

```rust
pub struct UnitDefinition {
    pub unit_id: UnitId,
    pub definition_id: UnitDefinitionId,

    pub names: UnitNames,
    pub symbols: UnitSymbols,
    pub aliases: Vec<UnitAlias>,

    pub dimension: DimensionVector,
    pub quantity_kind: QuantityKindId,

    pub systems: Vec<MeasurementSystemId>,
    pub identifiers: Vec<ExternalIdentifier>,

    pub reference_unit: Option<UnitId>,
    pub conversion: ConversionDefinition,

    pub precision: PrecisionMetadata,
    pub prefix_policy: PrefixPolicy,

    pub jurisdictions: Vec<JurisdictionReference>,
    pub effective_period: EffectivePeriod,

    pub status: DefinitionStatus,
    pub provenance: DefinitionProvenance,

    pub extensions: UnitExtensions,
}
```

The unit definition shall not contain inventory balances, prices, product ownership or accounting information.

### 10\. Dimensional analysis

Every applicable physical unit must be associated with a dimensional representation.

The seven SI base dimensions provide a standard physical basis.

D=L^aM^bT^cI^d\\Theta^eN^fJ^g

Where the exponents describe the dimensional composition of a quantity.

| Quantity     | Dimension |
| ------------ | --------- |
| Length       | L         |
| Area         | L²        |
| Volume       | L³        |
| Mass         | M         |
| Velocity     | LT⁻¹      |
| Acceleration | LT⁻²      |
| Force        | MLT⁻²     |
| Energy       | ML²T⁻²    |
| Power        | ML²T⁻³    |
| Pressure     | ML⁻¹T⁻²   |
| Density      | ML⁻³      |

The crate shall support validated dimensional expressions, including applicable rational exponents.

### 10.1 Dimensional correctness

5 kg + 3 kg = 8 kg

Compatible quantities.

5 kg + 500 g = 5.5 kg

Compatible dimensions with exact conversion.

5 kg + 3 litres

Rejected: incompatible physical dimensions.

5 m × 3 m = 15 m²

Derived dimension produced through multiplication.

### 10.2 Semantic dimensional correctness

Dimensional compatibility is necessary but not always sufficient.

| Measurements                                    | Same physical dimensions? | Automatically interchangeable? |
| ----------------------------------------------- | ------------------------- | ------------------------------ |
| Joule and newton-metre of torque                | Yes                       | No                             |
| Hertz and becquerel                             | Yes                       | No                             |
| Count of shares and count of cattle             | Dimensionless             | No                             |
| Percent concentration and percent profit margin | Dimensionless             | No                             |
| Radians and generic ratios                      | Dimensionless             | No                             |

The crate shall therefore preserve quantity kinds in addition to physical dimensions.

### 11\. Universal quantity representation

```rust
pub struct Quantity {
    pub value: QuantityValue,
    pub unit: UnitDefinitionId,
    pub kind: QuantityKindId,

    pub precision: Option<PrecisionMetadata>,
    pub uncertainty: Option<MeasurementUncertainty>,
}
```

The authoritative quantity value must support exact integers, exact decimals, exact rational numbers and explicitly identified approximate values.

### 11.1 Quantity categories

| Quantity category | Example                 |
| ----------------- | ----------------------- |
| Discrete          | 100 chairs              |
| Continuous        | 12.345678 litres        |
| Fractional        | 0.125 tonnes            |
| Signed            | −5 kg stock adjustment  |
| Nonnegative       | 500 kg physical stock   |
| Measured          | 10.02 litres measured   |
| Estimated         | Approximately 10 litres |
| Nominal           | 50 kg labelled bag      |
| Range             | 48–52 kg                |
| Uncertain         | 50 ± 0.2 kg             |
| Derived           | 25 kg/m²                |

The Units crate defines the representation. The consuming domain determines whether a negative quantity, fractional item or estimated quantity is acceptable for a particular operation.

### 12\. Exact numerical architecture

Vimbai must not treat all measurements as floating-point numbers.

### 12.1 Numeric representation requirements

| Representation              | Purpose                                                                 |
| --------------------------- | ----------------------------------------------------------------------- |
| Arbitrary-precision integer | Exact counts                                                            |
| Arbitrary-precision decimal | Exact finite decimal quantities                                         |
| Rational number             | Exact fractional quantities and conversion factors                      |
| Symbolic factor             | Mathematical constants where exact symbolic representation is supported |
| Approximate numeric value   | Measurements or calculations requiring approximation                    |
| Interval                    | Bounded quantity                                                        |
| Uncertainty metadata        | Measurement uncertainty                                                 |

For example:

1\\text{ inch}=\\frac{127}{5000}\\text{ metres}

This relationship is exact and must not introduce floating-point drift.

The crate should reuse shared numeric primitives rather than establish an incompatible general-purpose arithmetic library.

### 12.2 No universal decimal-place restriction

Vimbai must not impose the existing monetary wire precision on all measurements.

| Quantity              | Example precision                      |
| --------------------- | -------------------------------------- |
| Product count         | 100                                    |
| Fuel volume           | 12.345 litres                          |
| Laboratory mass       | 0.000000125 kg                         |
| Agricultural land     | 25.123456 hectares                     |
| Electrical energy     | 125.456789 kWh                         |
| Industrial dimensions | 0.000000001 m                          |
| Astronomical distance | Very large exact or approximate values |

Precision must follow the measurement, source, applicable standard and consumer policy.

The existing Money representation and its wire-boundary rules remain separate.

### 13\. Conversion architecture

The Units crate shall provide one canonical conversion infrastructure for Vimbai.

### 13.1 Linear conversions

y=ax

Examples include metres to kilometres, kilograms to grams, hours to seconds and litres to cubic metres.

### 13.2 Affine conversions

y=ax+b

These conversions include absolute temperature relationships.

T_K=T_{^\\circ C}+273.15

Temperature intervals must be distinguished from absolute temperatures.

A change of 10°C corresponds to a change of 10 K, not 283.15 K.

### 13.3 Nonlinear conversions

The architecture shall support validated nonlinear transformations where required, including logarithmic units, reciprocal relationships and reference-dependent scales.

Examples include decibels, pH-related representations and fuel-consumption expressions.

Nonlinear transformations must declare their valid input domain, required reference values, inverse behaviour and approximation policy.

### 13.4 Context-dependent conversions

Some conversions require additional information.

| Conversion                  | Required context                              |
| --------------------------- | --------------------------------------------- |
| Litres to kilograms         | Material density and applicable conditions    |
| Bags to kilograms           | Actual or defined bag contents                |
| Boxes to items              | Packaging definition                          |
| Person-days to person-hours | Applicable work-duration definition           |
| Months to days              | Calendar and reference period                 |
| Gas volume to mass          | Composition, temperature, pressure or density |
| Trading lots to shares      | Instrument-specific lot definition            |
| Commodity volume to energy  | Applicable energy-content factor              |

The crate must reject missing or ambiguous context.

It must never assume that one litre of every liquid weighs one kilogram.

### 14\. Interactive conversion example

### Illustrative Vimbai unit converter

Measurement category

Mass

Volume

Length

Energy

Quantity

Kilogram

Convert toGram

Converted quantity

### 50,000

Gram

This demonstration uses ordinary browser arithmetic. Production Vimbai conversions must use the proposed exact numeric contracts.

### 15\. Conversion graph and consistency

Units may be related through several conversion paths.

Independent exact conversion paths must produce equivalent results.

The conversion engine shall detect inconsistent cycles, contradictory factors, missing relationships, ambiguous paths and incompatible dimensions.

Where several exact paths exist, canonical resolution must be deterministic.

Where approximate paths exist, selection must follow an explicit precision and provenance policy.

### 16\. Compound and derived units

Vimbai shall support dynamically constructed compound units.

| Expression      | Meaning                       |
| --------------- | ----------------------------- |
| kg/m³           | Density                       |
| m/s             | Velocity                      |
| m/s²            | Acceleration                  |
| kWh/m²          | Energy consumption per area   |
| kg/ha           | Agricultural application rate |
| t/ha            | Agricultural yield            |
| L/min           | Volume flow                   |
| items/hour      | Production rate               |
| person-hour     | Labour effort                 |
| tonne-kilometre | Freight transport activity    |
| kg CO₂e/kWh     | Emissions intensity           |
| currency/kg     | Monetary price per mass       |

Monetary compound quantities such as USD/kg must reference Currency and Money rather than treating USD as an ordinary physical unit.

The crate shall provide the denominator and dimensional contracts; the financial consumer owns the monetary numerator.

### 17\. Commercial packaging architecture

Packaging must be supported without confusing packaging identities with physical quantities.

### 17.1 Packaging categories

| Package          | Examples                       |
| ---------------- | ------------------------------ |
| Individual       | Piece, item, unit              |
| Grouped          | Pair, dozen, gross             |
| Flexible         | Bag, sack, pouch               |
| Rigid            | Box, carton, crate             |
| Liquid container | Bottle, drum, barrel           |
| Industrial       | Pallet, container, bundle      |
| Agricultural     | Bale, basket, sack             |
| Custom           | Organisation-defined packaging |

### 17.2 Nested packaging

### Nested packaging example

Pallets

Cartons per pallet

Bottles per carton

Litres per bottle

Total bottles

### 960

Total volume

### 720 L

Package contents are contextual definitions, not universal conversion factors.

### 17.3 Variable-content packages

A bag may contain 10 kg, 25 kg, 50 kg or another quantity.

A barrel may refer to a standard petroleum volume, a physical container of another size or a historical measurement.

The crate must preserve these distinctions.

Actual packaging specifications must be supplied by the relevant product or inventory domain and referenced through the Units crate's contextual conversion contracts.

### 17.4 Gross, net and tare quantities

\\text{Gross mass}=\\text{Net mass}+\\text{Tare mass}

These relationships must be representable and validated.

The crate shall not maintain actual warehouse stock or packaging inventory.

### 18\. Agricultural measurement support

Vimbai must accommodate agricultural economies worldwide, including small-scale and informal farming.

| Measurement            | Examples                    |
| ---------------------- | --------------------------- |
| Land area              | Hectare, acre, square metre |
| Crop mass              | Kilogram, tonne             |
| Harvest packaging      | Sack, bag, basket           |
| Yield                  | Tonnes per hectare          |
| Seed application       | Kilograms per hectare       |
| Fertiliser application | Kilograms per hectare       |
| Irrigation             | Litres, cubic metres        |
| Rainfall               | Millimetres                 |
| Livestock              | Head, flock, herd           |
| Milk production        | Litres per animal per day   |
| Labour                 | Person-hours, person-days   |

Traditional and local agricultural units shall be registerable without requiring internationally recognised codes.

A Zimbabwean farmer should be able to record maize in 50 kg bags, sell it in kilograms and report production in tonnes.

The same architecture must accommodate farmers in every other jurisdiction.

### 19\. Mining and commodity measurement support

| Industry            | Measurement requirements                  |
| ------------------- | ----------------------------------------- |
| Gold mining         | Gram, kilogram, troy ounce                |
| Coal mining         | Metric tonne, short ton, long ton         |
| Diamond mining      | Carat                                     |
| Petroleum           | Barrel, litre, cubic metre                |
| Natural gas         | Cubic metre and standard-condition volume |
| Metals              | Kilogram, tonne                           |
| Mineral grades      | Grams per tonne, percentage               |
| Industrial minerals | Mass and volume                           |
| Precious metals     | Troy-weight measurements                  |

Commodity identities, purity, grade, quality and pricing remain responsibilities of the applicable commodity or business domain.

The Units crate shall provide measurement and conversion contracts for those attributes.

For example, a troy ounce and an ordinary avoirdupois ounce must have distinct canonical identities.

### 20\. Energy and utility measurement support

Vimbai shall support electricity, fuel, water, gas and other utility-related measurements.

| Measurement       | Units             |
| ----------------- | ----------------- |
| Electrical energy | Wh, kWh, MWh, GWh |
| Electrical power  | W, kW, MW, GW     |
| Battery charge    | Ah, mAh           |
| Voltage           | V, kV             |
| Current           | A, mA             |
| Fuel volume       | L, m³             |
| Fuel consumption  | L/100 km          |
| Gas volume        | m³                |
| Water consumption | L, m³             |
| Heat energy       | J, MJ, GJ, BTU    |

Power and energy must never be treated as interchangeable quantities.

1\\text{ kWh}=3,600,000\\text{ J}

A battery rated at 100 Ah cannot be converted to watt-hours without the applicable voltage or more detailed electrical conditions.

Utility tariffs, billing calculations and monetary costs remain outside this crate.

### 21\. Digital and computing measurements

The crate shall distinguish decimal and binary information units.

| Unit     | Exact quantity      |
| -------- | ------------------- |
| Byte     | 8 bits              |
| Kilobyte | 1,000 bytes         |
| Kibibyte | 1,024 bytes         |
| Megabyte | 1,000,000 bytes     |
| Mebibyte | 1,048,576 bytes     |
| Gigabyte | 1,000,000,000 bytes |
| Gibibyte | 1,073,741,824 bytes |

Additional support shall include data transmission rates, storage capacities, processing rates, request counts and computing resource measurements.

Cloud billing, infrastructure management and computing performance analysis remain separate responsibilities.

### 22\. Labour and service measurements

The crate shall support labour and service-related quantities such as person-hours, person-days, machine-hours, service-hours, consultation-hours and service units.

A person-day must not universally equal eight hours.

Its meaning may depend on contractual arrangements, working schedules, national legislation or organisation policy.

Payroll, employment rules, overtime and labour costing remain with their existing owning components.

### 23\. Financial instrument quantity integration

Financial instruments require quantities distinct from monetary values.

| Instrument           | Quantity representation                |
| -------------------- | -------------------------------------- |
| Ordinary shares      | Share count                            |
| Fractional shares    | Exact fractional share quantity        |
| Bonds                | Security count or nominal denomination |
| Futures              | Contract count                         |
| Options              | Contract count                         |
| Funds                | Fund units                             |
| Depositary receipts  | Receipt count                          |
| Tokenised securities | Exact token quantity                   |
| Trading lots         | Instrument-specific lot quantity       |

The Units crate shall provide the quantity representation.

The Financial Instruments crate shall provide instrument identities, contractual lot definitions, multipliers and denomination terms.

The Finance and Equity domains shall own actual holdings and issued quantities.

### 24\. Environmental and sustainability measurements

Vimbai shall accommodate environmental accounting and reporting.

| Measurement         | Example         |
| ------------------- | --------------- |
| Greenhouse gas mass | kg CO₂          |
| Carbon equivalent   | t CO₂e          |
| Emissions intensity | kg CO₂e/kWh     |
| Water consumption   | m³              |
| Waste generation    | kg, tonne       |
| Recycled materials  | kg              |
| Land utilisation    | Hectare         |
| Renewable energy    | MWh             |
| Transport activity  | Tonne-kilometre |

The Units crate shall distinguish carbon dioxide mass from carbon dioxide equivalent.

Converting greenhouse gas quantities into CO₂ equivalent requires applicable global warming potential factors, assessment horizons and methodology versions.

Those environmental factors must be supplied by the responsible environmental reference-data or calculation infrastructure rather than hardcoded into the Units crate.

### 25\. Measurement precision and uncertainty

Measurement accuracy is not the same as numeric precision.

A quantity recorded with ten decimal places is not necessarily accurate to ten decimal places.

### 25.1 Measurement metadata

| Attribute             | Meaning                                                    |
| --------------------- | ---------------------------------------------------------- |
| Resolution            | Smallest distinguishable measurement increment             |
| Precision             | Applicable representation or measurement precision         |
| Significant figures   | Meaningful reported digits                                 |
| Standard uncertainty  | Standard uncertainty estimate                              |
| Expanded uncertainty  | Uncertainty using a coverage factor                        |
| Tolerance             | Permitted deviation                                        |
| Calibration reference | Relevant calibration evidence                              |
| Measurement method    | How the value was obtained                                 |
| Quality status        | Verified, estimated, unresolved or other applicable status |

For example:

Illustrative measured quantity

### 50.00 ± 0.20 kg

The displayed interval represents the stated uncertainty bounds; its statistical interpretation depends on the measurement method.

The crate shall support uncertainty metadata and applicable deterministic propagation contracts.

General statistical modelling must remain outside the Units crate.

### 26\. Rounding and quantisation

The crate must support explicit rounding policies rather than a universal two-decimal rule.

| Rounding policy          | Support |
| ------------------------ | ------- |
| Half to even             | Yes     |
| Half away from zero      | Yes     |
| Half toward zero         | Yes     |
| Toward zero              | Yes     |
| Away from zero           | Yes     |
| Toward positive infinity | Yes     |
| Toward negative infinity | Yes     |
| Significant figures      | Yes     |
| Measurement increment    | Yes     |
| Exact-only operation     | Yes     |

Rounding shall occur only when explicitly required by a measurement, standard, output format or consumer policy.

Original quantities and exact conversion results must remain recoverable.

Existing general-purpose rounding infrastructure should be reused or reconciled rather than duplicated.

### 27\. Historical measurements

Every historically documented measurement unit should be representable.

Examples include cubits, historical miles, traditional pounds, regional bushels, historical acres, local grain measures and historical precious-metal weights.

Historical definitions must preserve their applicable geographical region, effective period, source and uncertainty.

A historical measurement must not automatically inherit the definition of a modern unit with the same name.

The registry shall support historical lookup by definition revision and effective date.

### 28\. Custom measurement systems

Users and organisations must be able to register their own measurement units.

For example:

```text
organisation.example/
├── maize_bag_50kg
├── fertiliser_bag_25kg
├── production_batch_500_items
├── delivery_crate_24_bottles
└── standard_workday_7_5_hours
```

Custom units must be validated, namespaced and versioned.

An organisation may define its own packaging or working-day conventions, but it must not redefine the globally authoritative kilogram, metre or litre.

Unsupported computational semantics must be rejected rather than executed through arbitrary embedded code.

### 29\. Parsing and expression architecture

The crate shall support machine-readable and human-readable unit expressions.

Examples:

```text
kg
m/s
m/s^2
kg/m^3
kWh
t/ha
mg/L
m²
m³
µg
MiB
person-hour
```

The parser shall support canonical symbols, prefixes, compound expressions, exponents, aliases and localised representations.

It must preserve case sensitivity where required.

For example, `mW` means milliwatt while `MW` means megawatt.

Ambiguous symbols must require context or explicit user resolution.

Untrusted expressions must be parsed under configurable resource budgets.

### 30\. Localisation and accessibility

The registry shall support localised unit names, plural forms, symbols, abbreviations and display preferences.

The same canonical unit may be presented differently according to language or locale.

| Canonical identity | Possible presentation    |
| ------------------ | ------------------------ |
| Kilogram           | kg, kilogram, kilogramme |
| Metre              | metre, meter, m          |
| Litre              | litre, liter, L          |
| Square metre       | m², square metres        |

Localised formatting must not change the underlying unit definition.

Canonical storage and machine-readable interchange must remain independent of the user's display language.

### 31\. Universal measurement registry

The registry shall contain multiple independently manageable layers.

| Registry layer | Responsibility                        |
| -------------- | ------------------------------------- |
| Baseline       | SI and approved foundational units    |
| International  | International standard mappings       |
| National       | National measurement definitions      |
| Regional       | Regional and traditional units        |
| Historical     | Withdrawn and historical definitions  |
| Industry       | Specialist measurement vocabularies   |
| Organisation   | Private organisational units          |
| Local          | Offline and personal custom units     |
| Federated      | Independently administered registries |

Geographical and industry datasets must reference canonical unit identities rather than duplicate definitions.

### 31.1 Immutable snapshots

Every activated registry snapshot shall have a stable identity and immutable content.

An existing quantity must retain the definition revision under which it was originally interpreted.

New registry updates must not silently alter historical transactions.

### 31.2 Registry interface

```rust
pub trait UnitRegistry {
    fn resolve(
        &self,
        query: &UnitQuery,
    ) -> Result<UnitResolution, UnitError>;

    fn definition(
        &self,
        id: &UnitDefinitionId,
    ) -> Result<UnitDefinitionRef, UnitError>;

    fn compatible_units(
        &self,
        query: &CompatibilityQuery,
    ) -> Result<UnitSearchResult, UnitError>;

    fn snapshot_id(
        &self,
    ) -> &RegistrySnapshotId;
}
```

The registry must remain database-neutral.

### 32\. Public conversion contracts

```rust
pub struct ConversionRequest {
    pub quantity: Quantity,
    pub target: UnitDefinitionId,

    pub context: ConversionContext,
    pub policy: ConversionPolicy,
}

pub struct ConversionResult {
    pub quantity: Quantity,

    pub exactness: ConversionExactness,
    pub evidence: ConversionEvidence,

    pub registry_snapshot: RegistrySnapshotId,
}
```

The result must identify whether the conversion was exact, rounded, approximate or context-dependent.

### 32.1 Conversion evidence

Every financially consequential conversion should be reproducible from its original quantity, source unit revision, target unit revision, conversion rule revision, applicable context, precision policy and registry snapshot.

This evidence shall be available to consuming domains for audit purposes.

It is not a replacement for Ledger Core's financial transaction integrity mechanisms.

### 33\. Offline-first operation

| Operation                                   | Internet required              |
| ------------------------------------------- | ------------------------------ |
| Resolve bundled units                       | No                             |
| Convert compatible quantities               | No                             |
| Perform dimensional analysis                | No                             |
| Register custom units                       | No                             |
| Validate compound expressions               | No                             |
| Retrieve locally available historical units | No                             |
| Import local reference packages             | No                             |
| Validate available signatures               | No                             |
| Resolve private packaging definitions       | No                             |
| Retrieve new external standard datasets     | External connectivity required |

The core measurement engine must not depend on a remote API.

Vimbai must support local registry updates through files, removable storage, self-hosted services and authorised synchronisation infrastructure.

### 34\. Authenticated reference-data updates

* Obtain authorised measurement definitions.

* Verify provenance and licensing.

* Parse the versioned reference-data schema.

* Validate unit identities and dimensions.

* Validate conversion factors and graph consistency.

* Detect conflicting or ambiguous definitions.

* Construct an immutable candidate snapshot.

* Verify integrity and compatibility.

* Activate the validated snapshot atomically through the storage infrastructure.

* Retain historical snapshots and recovery evidence.

A failed update must not affect the currently active registry.

Cryptographic primitives, persistent transactions and network distribution shall be provided by the appropriate existing infrastructure.

### 35\. Security architecture

| Threat                              | Required protection                    |
| ----------------------------------- | -------------------------------------- |
| Conversion factor manipulation      | Authenticated immutable definitions    |
| Unit identity substitution          | Canonical identity validation          |
| Historical definition replacement   | Revision preservation                  |
| Malicious expressions               | Safe parsing and resource budgets      |
| Numeric overflow                    | Checked numeric operations             |
| Excessive numeric precision attacks | Configurable resource controls         |
| Inconsistent conversion cycles      | Graph consistency validation           |
| Cross-organisation contamination    | Namespace isolation                    |
| Ambiguous symbols                   | Explicit resolution                    |
| Registry downgrade                  | Version and rollback policies          |
| Forged standard definitions         | Provenance verification                |
| Malicious custom units              | Schema and semantic validation         |
| Context substitution                | Verified context references            |
| Unauthorised registry changes       | Existing access-control infrastructure |

The crate shall enforce `#![forbid(unsafe_code)]` in crate-owned Rust code.

It must not accept arbitrary executable conversion scripts from untrusted users or imported datasets.

### 36\. Scalability and resource management

The Units crate must scale from a low-resource offline mobile device to distributed institutional infrastructure.

| Requirement             | Architecture                       |
| ----------------------- | ---------------------------------- |
| Unit lookup             | Indexed canonical identity         |
| Symbol resolution       | Indexed names and aliases          |
| Dimension lookup        | Dimension-based indexing           |
| Conversion              | Deterministic rule resolution      |
| Large custom registries | Paginated or streaming access      |
| Historical lookup       | Temporal indexing                  |
| Concurrent readers      | Immutable snapshots                |
| Registry updates        | Atomic activation                  |
| Memory management       | Resource-aware loading             |
| Custom unit counts      | No arbitrary fixed business limit  |
| Numeric magnitude       | Resource-aware arbitrary precision |
| Expression complexity   | Configurable computational budgets |

No arbitrary fixed limit shall be imposed on the number of supported units, dimensions, custom definitions or registry entries.

However, mathematically unbounded quantities do not imply unlimited computational resources. Implementations must use explicit resource budgets to prevent denial-of-service conditions.

### 37\. Integration with existing Vimbai components

### 37.1 Assets and Inventory

Verified existing path:

```text
rust/crates/domains/assets/src/inventory.rs
```

The inventory implementation currently uses untyped floating-point quantities.

The proposed migration introduces unit-aware quantities while preserving inventory valuation responsibilities.

Illustrative target contract:

```rust
pub struct InventoryPurchase {
    pub quantity: Quantity,
    pub unit_cost: MonetaryRate,
    pub purchase_date: EffectiveDate,
}
```

`MonetaryRate` represents a proposed financial consumer contract referencing Money, Currency and a quantity denominator.

The Units crate must not implement FIFO, LIFO, weighted-average valuation or stock movements.

### 37.2 Costing

Verified existing directory:

```text
rust/crates/domains/costing/
```

Relevant existing files include:

```text
absorption.rs
basis_apportionment.rs
cost_calculations.rs
job_costing.rs
overhead_absorption.rs
```

Costing shall consume typed measurements for labour, materials, machine-hours, production quantities and allocation bases.

Actual costing and allocation algorithms remain in the Costing domain.

### 37.3 Cost Accounting calculations

Verified existing directory:

```text
rust/crates/calculations/cost_accounting/
```

Relevant files include:

```text
equivalent_units.rs
material_variance.rs
labour_variance.rs
standard_cost.rs
prime_cost.rs
throughput.rs
total_production_cost.rs
```

The Units crate shall supply measurement primitives.

Equivalent production units must remain a process-costing calculation, not become a universal physical conversion.

### 37.4 Accounting

Verified existing file:

```text
rust/crates/domains/accounting/src/measures.rs
```

The accounting measurement infrastructure should support extensible unit references rather than relying exclusively on the three currently declared measurement categories.

Examples include revenue per kilogram, labour cost per person-hour, production per machine-hour and energy consumption per reporting period.

The accounting module remains responsible for calculating and reporting those measures.

### 37.5 Invoicing

Verified existing directory:

```text
rust/crates/domains/invoicing/
```

Invoice lines should support validated quantities, unit references and monetary rates.

For example:

25\\text{ kg}\\times 2\\text{ USD/kg}=50\\text{ USD}

The Units crate validates and converts the quantity. Money handles the exact monetary amount. Invoicing applies pricing and document rules.

### 37.6 Currency

The Currency crate shall remain responsible for currency identity, currency metadata and monetary denomination.

The Units crate shall not convert USD to EUR or ZWG.

Currency exchange is economically determined and time-dependent, unlike a fixed conversion between kilograms and grams.

### 37.7 Financial Instruments

The Financial Instruments crate shall reference Units for instrument quantities, contract quantities, lot measurements and underlying physical quantities.

Instrument-specific contractual terms must remain with Financial Instruments.

### 38\. Integration with Ledger Core

The verified Ledger Core public interfaces concern double-entry validation, hash-chain integrity and reversal validation.

The Units crate must not reproduce those responsibilities.

### 38.1 End-to-end transaction example

An organisation purchases two metric tonnes of maize at $0.30 per kilogram.

* Units

    Convert 2 tonnes into 2,000 kilograms.

* Currency and Money

    Calculate the exact monetary amount of $600.

* Inventory / Assets

    Record the authorised receipt of 2,000 kilograms.

* Accounting

    Determine the applicable financial recognition.

* Ledger Services and Ledger Core

    Validate and commit the authorised journal transaction.

* Reporting

    Make the updated financial information available.

The application layer must coordinate these operations using the existing atomicity, security and transaction contracts.

### 38.2 Illustrative financial entry

| Account          | Debit | Credit |
| ---------------- | ----- | ------ |
| Inventory        | $600  |        |
| Cash or Payables |       | $600   |
| Total            | $600  | $600   |

The financial ledger remains balanced in monetary terms.

Physical quantities must not be added to monetary journal balances.

If physical quantity evidence is associated with a ledger transaction, it must use the existing authorised transaction metadata and persistence architecture rather than introduce a competing ledger.

### 39\. Continuous accounting and reporting

Vimbai shall be capable of consuming unit-aware economic events immediately.

When an organisation purchases, produces, transfers or sells measured resources, the appropriate domain and accounting components should process the event without waiting for a monthly or annual closing period.

The Units crate shall enable consistent measurements throughout this process.

It shall not implement financial reporting schedules or accounting period closure.

### 40\. Integration with Vimbai Intelligence

Vimbai Intelligence may use measurement contracts to identify problems deterministically.

| Detection                | Example                                               |
| ------------------------ | ----------------------------------------------------- |
| Incompatible units       | Adding kilograms to litres                            |
| Suspicious conversion    | Incorrect tonne-to-kilogram factor                    |
| Missing measurement      | Invoice quantity without a unit                       |
| Ambiguous symbol         | Gallon without measurement system                     |
| Packaging inconsistency  | Carton contents contradict product definition         |
| Precision loss           | Quantity rounded before calculation                   |
| Historical inconsistency | Changed conversion definition applied retrospectively |
| Missing context          | Volume-to-mass conversion without density             |
| Implausible quantity     | Domain-specific measurement anomaly                   |
| Duplicate definitions    | Several incompatible units sharing one identity       |

The Units crate supplies validation results and measurement evidence.

Intelligence owns anomaly interpretation and recommendations.

### 41\. Integration with OCR and multimodal infrastructure

Vimbai's OCR and multimodal components may extract quantities from receipts, invoices, product labels, handwritten books, scanned documents and other supported sources.

Examples include:

```text
50 KG
25kgs
2 tonnes
500ml
12 × 750 mL
5 boxes
3 dozen
10 kWh
```

The Units crate shall resolve these extracted expressions into canonical measurements where sufficient evidence exists.

OCR confidence must remain separate from measurement uncertainty.

Ambiguous extracted quantities must be presented for resolution rather than automatically assigned invented meanings.

### 42\. Integration with all Vimbai Books

| Book                       | Measurement applications                          |
| -------------------------- | ------------------------------------------------- |
| Personal                   | Fuel, food, utilities, investments                |
| Household                  | Water, electricity, groceries                     |
| Community                  | Shared resources and agricultural produce         |
| Sole Trader                | Inventory, materials and services                 |
| Company                    | Production, costing and logistics                 |
| Government                 | Infrastructure and national resource measurements |
| Financial Institution      | Instrument quantities and contracts               |
| International Organisation | Standardised resource measurements                |
| Future books               | Extensible measurement support                    |

Measurement recognition and basic conversion infrastructure must remain independent of book-specific monetisation policies.

Adding a new book must not require rewriting the Units crate.

### 43\. Error architecture

```text
UnitError
├── UnknownUnit
├── UnknownDimension
├── UnknownQuantityKind
├── UnknownMeasurementSystem
├── AmbiguousUnit
├── AmbiguousSymbol
├── InvalidIdentifier
├── IdentityCollision
├── NamespaceConflict
├── InvalidDefinition
├── InvalidQuantity
├── InvalidNumericValue
├── IncompatibleDimensions
├── IncompatibleQuantityKinds
├── InvalidUnitExpression
├── InvalidPrefix
├── InvalidExponent
├── UnsupportedConversion
├── MissingConversionContext
├── InvalidConversionContext
├── ConversionDomainViolation
├── ConversionFactorConflict
├── InconsistentConversionCycle
├── AmbiguousConversionPath
├── DivisionByZero
├── NonRepresentableExactValue
├── PrecisionLoss
├── InvalidRoundingPolicy
├── InvalidUncertainty
├── InvalidPackagingDefinition
├── CircularPackagingRelationship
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

Errors must be typed, machine-readable, localisable and deterministic where required.

Invalid operations must not silently return zero.

### 44\. Migration strategy

The new crate shall strengthen existing implementations rather than create parallel inventory, costing or accounting engines.

| Phase | Required work                                        |
| ----- | ---------------------------------------------------- |
| M1    | Complete repository and governance discovery         |
| M2    | Audit all existing quantity consumers                |
| M3    | Identify duplicated measurement representations      |
| M4    | Preserve existing behavioural fixtures               |
| M5    | Establish canonical unit identity                    |
| M6    | Establish dimensional and quantity-kind contracts    |
| M7    | Reconcile exact numeric primitives                   |
| M8    | Implement baseline measurement registry              |
| M9    | Implement exact linear conversions                   |
| M10   | Implement affine and supported nonlinear conversions |
| M11   | Implement contextual conversion contracts            |
| M12   | Implement packaging definitions                      |
| M13   | Implement historical and custom units                |
| M14   | Implement legacy compatibility mappings              |
| M15   | Integrate existing Inventory                         |
| M16   | Integrate Costing and Cost Accounting                |
| M17   | Integrate Accounting measures                        |
| M18   | Integrate Invoicing                                  |
| M19   | Integrate Financial Instruments                      |
| M20   | Reconcile wire, database and application consumers   |
| M21   | Verify Ledger Core compatibility                     |
| M22   | Remove superseded duplicate definitions              |
| M23   | Complete independent readiness verification          |

Legacy quantities without explicit units must not automatically be interpreted as kilograms, pieces or another measurement.

They shall be preserved as unresolved or explicitly legacy-unitless quantities until reliable evidence establishes their meaning.

### 45\. Testing and verification

### 45.1 Fundamental invariants

| Invariant               | Requirement                                                  |
| ----------------------- | ------------------------------------------------------------ |
| Identity                | One canonical identity per distinct definition               |
| Dimensional correctness | Incompatible dimensions rejected                             |
| Semantic correctness    | Incompatible quantity kinds rejected                         |
| Exact conversion        | Exact factors preserve mathematical equality                 |
| Reversibility           | Invertible exact conversions round-trip exactly              |
| Historical integrity    | Original definitions remain recoverable                      |
| Context integrity       | Required context cannot be omitted                           |
| Registry consistency    | Contradictory authoritative definitions rejected             |
| Precision               | No silent precision loss                                     |
| Security                | Untrusted definitions cannot execute arbitrary code          |
| Isolation               | Private units remain isolated                                |
| Determinism             | Equivalent inputs and snapshots produce reproducible results |

### 45.2 Verification suites

| Suite                   | Required verification                             |
| ----------------------- | ------------------------------------------------- |
| SI conformance          | Base units, derived units and prefixes            |
| International standards | Approved mappings and code validation             |
| Dimensions              | Valid and invalid dimensional operations          |
| Quantities              | Integer, decimal, rational and approximate values |
| Linear conversion       | Exact conversion factors                          |
| Affine conversion       | Absolute temperatures and intervals               |
| Nonlinear conversion    | Domain restrictions and inverse behaviour         |
| Contextual conversion   | Required context and provenance                   |
| Packaging               | Nested, mixed and variable-content packages       |
| Historical              | Temporal definitions and lookup                   |
| Precision               | Explicit rounding and exactness                   |
| Uncertainty             | Valid uncertainty representation                  |
| Parsing                 | Valid, invalid and ambiguous expressions          |
| Security                | Malformed and malicious inputs                    |
| Concurrency             | Consistent snapshot access                        |
| Recovery                | Failed registry update recovery                   |
| Offline                 | Network-independent operation                     |
| Property testing        | Arithmetic and conversion invariants              |
| Fuzz testing            | Parser and import resilience                      |
| Scale                   | Large registries and numeric workloads            |
| Integration             | Existing Vimbai consumer compatibility            |

### 45.3 Acceptance targets

| Metric                                                    | Target |
| --------------------------------------------------------- | ------ |
| SI base-unit coverage                                     | 100%   |
| SI prefix coverage                                        | 100%   |
| Approved international standard coverage                  | 100%   |
| Approved measurement categories                           | 100%   |
| Silent incompatible conversions                           | 0      |
| Silent precision-loss paths                               | 0      |
| Duplicate canonical identities                            | 0      |
| Unresolved conflicts in activated authoritative snapshots | 0      |
| Unsafe crate-owned Rust                                   | 0      |
| Duplicate Ledger Core implementations                     | 0      |
| Duplicate Money implementations                           | 0      |
| Arbitrary hardcoded unit-count limits                     | 0      |
| Historical revision preservation                          | 100%   |

Universal coverage means supporting all approved measurement systems and providing extensibility for newly documented units. It does not mean claiming that every undocumented historical or informal measurement has already been collected.

### 46\. Performance requirements

Performance shall be verified using representative deployment profiles.

| Deployment                 | Expected capability                         |
| -------------------------- | ------------------------------------------- |
| Offline mobile             | Efficient local measurement operations      |
| Personal computer          | Complete approved baseline registry         |
| Small business             | Product-specific packaging and measurements |
| Enterprise                 | Extensive custom unit registries            |
| Manufacturing              | High-volume compound quantity calculations  |
| Mining                     | Specialist measurement definitions          |
| Government                 | Large-scale measurement interoperability    |
| Distributed infrastructure | Federated reference-data registries         |

Benchmarks must report hardware, memory consumption, dataset size, numeric complexity, concurrency and execution time.

No unsupported universal throughput claim shall be used as evidence of production readiness.

### 47\. Documentation standards

Every implemented source file shall have an associated design contract reconciled with the repository's applicable documentation requirements.

| Section             | Required information                |
| ------------------- | ----------------------------------- |
| PURPOSE             | Why the component exists            |
| STATUS              | Design and implementation readiness |
| SCOPE               | Responsibilities owned              |
| NON_SCOPE           | Responsibilities excluded           |
| PUBLIC_CONTRACTS    | Types and interfaces                |
| DEPENDENCIES        | Permitted dependency direction      |
| INVARIANTS          | Mandatory correctness properties    |
| DATA_MODEL          | Canonical representation            |
| ERROR_SEMANTICS     | Failure behaviour                   |
| SECURITY            | Trust boundaries and threats        |
| CONCURRENCY         | Shared-state and snapshot behaviour |
| RESOURCE_MANAGEMENT | Computational requirements          |
| COMPATIBILITY       | Existing and future consumers       |
| VERIFICATION        | Required test evidence              |
| ACCEPTANCE_CRITERIA | Completion requirements             |
| FREEZE_CRITERIA     | Interface stability requirements    |

No file shall be considered implemented merely because it exists or compiles.

Empty modules, placeholder functions, fabricated conversion factors and unverified datasets shall not satisfy completion requirements.

### 48\. D4 design readiness

The proposed crate shall achieve D4 only after the required architecture and file-level contracts are independently verified.

| Requirement               | Completion evidence                            |
| ------------------------- | ---------------------------------------------- |
| Repository reconciliation | Complete relevant source audit                 |
| Responsibility boundaries | Verified ownership matrix                      |
| Dependency architecture   | Acyclic Cargo dependency design                |
| Canonical schemas         | Complete versioned contracts                   |
| Numeric architecture      | Verified exactness requirements                |
| Measurement architecture  | Complete dimension and quantity-kind semantics |
| Conversion architecture   | Complete conversion contracts                  |
| Registry architecture     | Versioning and historical preservation         |
| Security architecture     | Threat model and trust contracts               |
| Data governance           | Authoritative sources and licensing            |
| Migration architecture    | Verified consumer migration contracts          |
| Verification              | Complete acceptance specifications             |
| Documentation             | Individual file design contracts               |

### 49\. Production-readiness checklist

### Units crate acceptance criteria

0/35

Complete repository and governance reconciliation

Canonical unit identities

All seven SI base units

All SI prefixes

International measurement standards

Global and historical measurement systems

Exact numeric quantities

Dimensional analysis

Semantic quantity compatibility

Linear conversions

Affine conversions

Supported nonlinear conversions

Context-dependent conversions

Compound units

Nested packaging definitions

Measurement uncertainty

Explicit precision and rounding

Custom measurement systems

Localised names and symbols

Immutable historical definitions

Authenticated registry updates

Offline operation

Organisation isolation

Resource-aware execution

Inventory integration

Costing integration

Accounting integration

Invoicing integration

Financial Instruments integration

Currency and Money separation

Ledger Core non-duplication

Legacy compatibility

Complete file-level documentation

Passing workspace and integration tests

Independent readiness verification

Future implementation acceptance checklist. No criterion is represented as already completed.

### 50\. Expanded Vimbai common architecture

Following the preceding Currency and Financial Instruments designs, the proposed common foundation would include:

```text
rust/crates/common/
├── Cargo.toml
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

Existing source files are retained until their migration or continued ownership is explicitly established.

The proposed nested crates must be registered in the Rust workspace without introducing circular dependencies.

### 51\. Final architectural decision

The `vimbai_units` crate shall become Vimbai's universal measurement infrastructure.

Its authoritative responsibilities shall be:

Unit identity, quantity representation, physical dimensions, semantic quantity kinds, measurement systems, dimensional analysis, unit conversion, contextual measurements, packaging definitions, precision, uncertainty, international standards, historical definitions and authenticated measurement registries.

Vimbai should be capable of measuring economic activities across all industries, countries, organisations and deployment environments without rewriting its accounting infrastructure whenever a new measurement unit is introduced.

The fundamental separation shall remain:

Units

How much physical or commercial quantity exists

Currency

What monetary denomination is being used

Money

What exact monetary amount is represented

Financial Instruments

What contractual financial instrument is involved

Business domains

What economic activity occurred

Accounting

How that activity is financially recognised

Ledger Core

How financial recording invariants are preserved

This separation allows Vimbai to grow into universal financial infrastructure without allowing its common foundation to become another accounting engine.

### 52\. Repository verification and outstanding work

| Verification item                                  | Status       |
| -------------------------------------------------- | ------------ |
| Actual repository accessed                         |              |
| Repository commit identified                       | Verified     |
| Common directory inspected                         | Verified     |
| Currency design document identified                | Verified     |
| Financial Instruments design document identified   | Verified     |
| Common Cargo manifest inspected                    | Verified     |
| Common numeric helpers inspected                   | Verified     |
| Inventory implementation inspected                 | Verified     |
| Accounting measurement source inspected            | Partial      |
| Invoicing source inspected                         | Partial      |
| Equivalent-unit calculation inspected              | Partial      |
| Costing directory inspected                        | Verified     |
| Assets directory inspected                         | Verified     |
| Ledger Core public interface inspected             | Verified     |
| Root governance document inspected                 | Partial      |
| Complete consumer source audit                     | Outstanding  |
| Existing design-document dependency reconciliation | Outstanding  |
| Work-claim and roadmap reconciliation              | Outstanding  |
| Individual file design contracts                   | Outstanding  |
| D4 certification                                   | Not achieved |
| Repository modifications                           | None         |

The proposed directory hierarchy, public types and implementation architecture are new design decisions, not claims about existing repository functionality.

The principal repository findings establish the need for a common measurement foundation. However, complete source-level reconciliation, governance verification and individual file specifications remain prerequisites before this design can be frozen and implementation begins.


## Candidate 120: source-bound reconciliation (NotRun)

Pinned evidence: [rust/crates/common/units/UNITS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/common/units/UNITS-DESIGN.md#L2581). The pinned Common owner narrative preserves the quoted ownership boundary. Archived file-level coverage counts are planned scope, not a declaration that each target is reconciled or runtime-tested; held paths stay open.

Reconciliation rule: A packaging quantity definition binds exact edition and unit; later metadata must not retroactively substitute the historical unit factor. See [U4](ACCEPTANCE-148.md#u4) (proposed NotRun).

File-specific proposed acceptance (NotRun): U4: three cartons with edition R1 (12 items) remain 36 items when R2 (10 items) becomes selectable; variable carton without edition is unresolved.

Archived requirements retained below as proposed design, not runtime or coverage evidence.

### Rev148: Units file-level readiness

The mapped tree now has 488 colocated Rust companions. No source, manifest, dataset or workflow changed. [Acceptance cases](ACCEPTANCE-148.md) remain NotRun.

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
| FC-168 | `conversion/affine.rs` | `conversion/affine/absolute_value.rs`, `conversion/affine/interval.rs`, `conversion/affine/scale_offset.rs` |
| FC-169 | `conversion/contextual.rs` | `conversion/contextual/context.rs`, `conversion/contextual/context_validation.rs`, `conversion/contextual/density_reference.rs` |
| FC-170 | `conversion/linear.rs` | `conversion/linear/`, `conversion/conversion_factor.rs` |
| FC-172 | `dimensions/algebra.rs` | `dimensions/dimension_vector.rs`, `dimensions/dimension_exponent.rs`, `dimensions/semantic/compatibility.rs` |
| FC-175 | `identity/registry.rs` | `identity/identity_resolution.rs`, `identity/unit_id.rs`, `registry/lookup.rs` |
| FC-177 | `quantities/allocation.rs` | `quantities/allocation.rs` (new file, [specification](src/quantities/allocation.rs.md)) |

### Decisions

| Question | Decision |
| --- | --- |
| Conversion paths | If two routes between the same units give different factors, the registry edition is refused. The first route found is never simply used |
| Temperature and other offset scales | The offset applies to a reading, not to a difference: 0 °C is 273.15 K, and a change of 1 °C is a change of 1 K |
| Litres to kilograms, boxes to pieces | Only with evidence supplied by the caller. Water is never assumed |
| Numbers | `numeric/` names Common's decimal, fraction and whole-number types for this crate. It holds no arithmetic of its own |

### Still open

- Nothing. The tables of units are Vimbai's own. Each names the public document that defines its sizes: the SI Brochure, NIST SP 811 and
  Handbook 44, and the British Weights and Measures Act 1985. Sizes are facts, and no list of others was copied. The lines were written
  from general knowledge of those documents and compared with an open copy of UN/ECE Recommendation 20 on 2026-12-27; nobody has read
  them against the documents themselves yet.

## As built, 2026-12-27

The crate is `vimbai_units`. Each page under `src/` begins with what was built, or says why there is no file. The first part of Vimbai
that uses it is the stock register in [Inventory](../../domains/inventory/INVENTORY-DESIGN.md).

Left out, because nothing uses them yet: decibels and other scales that are not straight, UCUM codes, how a figure was measured and how
sure it is, names in other languages, and traditional units, which a business can add once it names a source for them.
