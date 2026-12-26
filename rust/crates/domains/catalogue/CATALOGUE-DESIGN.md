**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI CATALOGUE

### Comprehensive domain architecture and engineering design specification

The Catalogue crate shall become Vimbai's universal product, service and commercial offering definition domain, supporting individuals, households, sole traders, communities, companies, governments and international organisations.

This revised design shall preserve the capabilities of the previous Catalogue proposal while correcting internal duplication, strengthening ownership boundaries and incorporating the complete engineering documentation architecture.

| Specification           | Target                                                |
| ----------------------- | ----------------------------------------------------- |
| Directory               | rust/crates/domains/catalogue/                        |
| Master design           | CATALOGUE-DESIGN.md                                   |
| Normative contract      | CATALOGUE-CONTRACT.md                                 |
| Architectural layer     | Domain                                                |
| Implementation language | Safe Rust                                             |
| Target design readiness | D4                                                    |
| Architecture            | Offline-first, distributed, federated and self-hosted |
| Monetary authority      | Existing Common monetary primitives                   |
| Financial authority     | Ledger Core                                           |
| Extensibility           | Configuration-driven                                  |
| Capacity                | No arbitrary business capacity ceilings               |
| Security                | Existing Security and Access Control contracts        |

The central architectural rule is:

Catalogue defines what users offer. Operational domains manage fulfilment. Accounting determines financial recognition. Ledger Core preserves financial truth.

Catalogue shall not become a second inventory, invoicing, costing, security, accounting or ledger engine.

### PART I — Repository verification

### 1\. Actual repository baseline

I accessed the Vimbai repository afresh through the Repository Manager.

Verified commit:

`f1c986c3db58cab7b3984a85fa336ecb95f750d6`

[View the pinned Vimbai repository](https://github.com/Benwellonedge28/Vimbai/tree/f1c986c3db58cab7b3984a85fa336ecb95f750d6)

The requested directory was checked:

```text
rust/crates/domains/catalogue/
```

The Repository Manager returned:

```text
directory_missing:
The directory does not exist at this commit.
```

I also inspected the complete Rust workspace manifest. Catalogue is not registered as a workspace member.

Therefore, this design specifies a new crate, incorporating and respecting relevant existing functionality elsewhere in Vimbai rather than pretending that Catalogue already exists.

### 2\. Verified existing components

| Component                              | Repository finding                        |
| -------------------------------------- | ----------------------------------------- |
| rust/Cargo.toml                        | Complete manifest inspected               |
| domains/catalogue/                     | Directory absent                          |
| domains/invoicing/src/lib.rs           | Complete file inspected                   |
| domains/invoicing/src/discounts.rs     | Relevant opening implementation inspected |
| domains/costing/src/price_reduction.rs | Relevant opening implementation inspected |
| AGENTS.md                              | Opening governance requirements inspected |
| kernel/ledger-core/                    | Registered workspace component            |
| kernel/ledger-services/                | Registered workspace component            |
| domains/security/                      | Registered workspace component            |
| platform/access-control/rbac/          | Registered workspace component            |
| platform/access-control/abac/          | Registered workspace component            |
| platform/integrations/                 | Registered workspace component            |
| platform/offline-sync/                 | Registered workspace component            |
| platform/documents/                    | Registered workspace component            |

### 3\. Existing functionality that Catalogue must reuse

### 3.1. Invoicing

The existing Invoicing crate explicitly owns:

* Customers a Book bills.

* Invoices and invoice payment records.

* Percentage and fixed-amount discounts.

* Compulsory and optional discounts.

* Customer eligibility for discounts.

* Effective-dated discount rules.

* Subscription plans sold by a Book.

* Subscriptions taken against those plans.

Catalogue must not independently recreate these capabilities.

### 3.2. Costing

The existing `price_reduction.rs` performs selling-price analysis using `vimbai_common::Money`.

It includes contribution analysis, expected sales volumes, price reductions, break-even volume requirements and recommendations.

Catalogue shall supply commercial price definitions and consume appropriate Costing results through authorised application contracts.

It shall not implement another contribution or profitability calculation engine.

### 3.3. Repository governance

The inspected root `AGENTS.md` establishes mandatory requirements concerning financial correctness, architectural consistency, privacy, security, offline-first operation, determinism, database neutrality, extensibility, backward compatibility, maintainability, portability and resilience.

It also requires contributors to distinguish proposed capabilities from implemented and verified capabilities.

This document follows that distinction. All new structures below are proposed unless explicitly identified as existing.

### PART II — Architectural purpose

### 4\. Universal economic offering definitions

Catalogue shall support the definition of anything that an individual or organisation legitimately sells, purchases, rents, manufactures, distributes, provides, exchanges or consumes.

This includes:

Physical products

Digital products

Professional services

Transportation services

Raw materials

Manufactured products

Agricultural products

Mineral products

Rental offerings

Educational services

Healthcare services

Financial offerings

Insurance offerings

Utility services

Construction services

Hospitality services

Environmental offerings

Intellectual property

Commercial rights

Composite offerings

Recurring offerings

Custom economic offerings

These are supported commercial concepts, not a closed enumeration of industries.

Adding a new type of product or service shall ordinarily require defining attributes, specifications, commercial conditions and capabilities rather than modifying the Catalogue engine.

### 5\. Architectural position

Individuals

Households

Communities

Businesses

Governments

Institutions

### Vimbai Catalogue

Products · Services · Offerings · Prices

Universal commercial definitions

Inventory

Procurement

Invoicing

Transport

Costing

Contracts

Manufacturing

Taxation

Payments

Application orchestration and Accounting

Authorised operations and financial recognition

Ledger Core

Authoritative financial commitment

The operational components shown include proposed architectural owners whose exact locations and contracts still require reconciliation.

### 6\. Authoritative responsibility boundaries

| Component       | Authoritative responsibility                               |
| --------------- | ---------------------------------------------------------- |
| Catalogue       | Commercial definitions, specifications and declared prices |
| Inventory       | Physical stock and stock movements                         |
| Assets          | Asset recognition and asset lifecycle                      |
| Costing         | Cost determination and profitability analysis              |
| Invoicing       | Invoices, applied discounts and recurring billing          |
| Procurement     | Purchasing operations                                      |
| Sales           | Commercial transaction execution                           |
| Transport       | Trips, routes, dispatch and transport fulfilment           |
| Manufacturing   | Production execution                                       |
| Contracts       | Binding contractual obligations                            |
| Identity        | Economic participants and identity evidence                |
| Taxation        | Tax determination                                          |
| Payments        | Payment observations and settlement evidence               |
| Accounting      | Financial recognition and measurement                      |
| Ledger Core     | Authoritative financial commitment                         |
| Ledger Services | Authoritative ledger service interfaces                    |
| Calculations    | Reusable mathematical algorithms                           |
| Monetization    | Vimbai's own subscriptions and entitlements                |
| Security        | Security policy and protective decisions                   |
| Access Control  | RBAC and ABAC                                              |
| Books           | Book definitions and lifecycle                             |
| Tenancy         | Organisation boundaries and membership                     |
| Documents       | Document lifecycle and content                             |
| Multimodal      | Extraction and recognition                                 |
| Integrations    | External-system interoperability                           |
| Events          | Internal event distribution                                |
| Offline Sync    | Authoritative replication                                  |
| Cache           | Derived cache management                                   |
| Runtime         | Execution and resource management                          |
| Database        | Physical persistence                                       |
| Application     | Cross-component orchestration                              |

Catalogue must not directly import neighbouring domain crates where repository architecture prohibits such dependencies.

### PART III — Root architecture

### 7\. Proposed crate root

```text
rust/crates/domains/catalogue/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CATALOGUE-DESIGN.md
├── CATALOGUE-CONTRACT.md
├── CHANGELOG.md
│
├── src/
├── catalog/
├── contracts/
├── specifications/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

Published machine-readable contracts shall follow the repository's authoritative contract placement rules. Local contract directories must not duplicate equivalent root-level contracts.

### 8\. Proposed Cargo package

Following the naming convention of existing service-oriented domain crates, the candidate package name is:

```toml
[package]
name = "vimbai_service_catalogue"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }

vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
```

This is a proposed manifest, not an existing or compiled manifest.

Dependencies shall be added only when required by verified implementation contracts.

The crate root shall enforce:

```rust
#![forbid(unsafe_code)]
```

No arbitrary executable commercial formulas, embedded networking stack or independent database engine shall be introduced.

### PART IV — Canonical foundations

### 9\. Foundation

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
└── foundation/
    ├── mod.rs
    ├── identifiers.rs
    ├── scope.rs
    ├── revision.rs
    ├── provenance.rs
    ├── effective_period.rs
    ├── recorded_time.rs
    ├── operation_context.rs
    ├── operation_identity.rs
    ├── canonical_reference.rs
    └── invariants.rs
```

Foundation owns only Catalogue-specific foundational semantics.

Shared money, currency, time, quantity, hashing and identifier mechanisms shall reuse authoritative Common components.

### 10\. Public contracts

```text
src/contracts/
├── mod.rs
├── commands.rs
├── queries.rs
├── operation_receipt.rs
├── catalogue_provider.rs
├── price_provider.rs
├── availability_provider.rs
├── classification_provider.rs
├── authority_provider.rs
├── snapshot_provider.rs
└── external_reference_provider.rs
```

These contracts shall define domain-facing interfaces without embedding the implementation of other domains.

There shall be no standalone `model/` directory containing competing product, service or offering definitions.

Each canonical model shall reside in its authoritative subsystem.

### PART V — Registries and catalogues

### 11\. Extensible definition registry

```text
src/registry/
├── mod.rs
├── definition_registry.rs
├── definition_namespace.rs
├── definition_descriptor.rs
├── definition_version.rs
├── registration.rs
├── resolution.rs
├── validation.rs
├── compatibility.rs
└── retirement.rs
```

The registry shall resolve extensible definitions for item types, attributes, pricing models, relationships and commercial capabilities.

It shall not duplicate the actual repositories of products, services or prices.

### 12\. Multiple catalogues

```text
src/catalogues/
├── mod.rs
├── catalogue_definition.rs
├── catalogue_membership.rs
├── catalogue_configuration.rs
├── catalogue_relationship.rs
├── catalogue_scope.rs
│
├── management/
│   ├── mod.rs
│   ├── creation.rs
│   ├── amendment.rs
│   ├── membership_update.rs
│   └── ownership_transfer_binding.rs
│
└── views/
    ├── mod.rs
    ├── sales_catalogue.rs
    ├── purchasing_catalogue.rs
    ├── supplier_catalogue.rs
    ├── internal_catalogue.rs
    ├── public_catalogue.rs
    └── custom_catalogue.rs
```

One Book may maintain multiple catalogues.

The same product or service may appear in several catalogues without duplicating its canonical identity.

Ownership transfers must respect Book, tenancy and security restrictions. A Catalogue operation shall never bypass an authoritative Book ownership rule.

### PART VI — Products

### 13\. Universal product definitions

```text
src/products/
├── mod.rs
├── product_definition.rs
├── product_descriptor.rs
├── product_configuration.rs
├── product_reference.rs
├── product_capabilities.rs
│
├── characteristics/
│   ├── mod.rs
│   ├── physical_characteristics.rs
│   ├── digital_characteristics.rs
│   ├── dimensions.rs
│   ├── material_specification.rs
│   ├── storage_requirements.rs
│   ├── handling_requirements.rs
│   └── composition.rs
│
├── management/
│   ├── mod.rs
│   ├── creation.rs
│   ├── amendment.rs
│   ├── replacement.rs
│   └── discontinuation.rs
│
└── validation/
    ├── mod.rs
    ├── definition_validation.rs
    ├── capability_validation.rs
    └── characteristic_validation.rs
```

Product definitions shall support physical, digital, consumable, durable, composite, raw-material, component and made-to-order characteristics.

These characteristics may coexist.

A product must not require a new Rust type merely because it belongs to a new industry.

### PART VII — Services

### 14\. Universal service definitions

```text
src/services/
├── mod.rs
├── service_definition.rs
├── service_descriptor.rs
├── service_configuration.rs
├── service_reference.rs
├── service_capabilities.rs
│
├── specifications/
│   ├── mod.rs
│   ├── duration.rs
│   ├── deliverable.rs
│   ├── service_area.rs
│   ├── service_requirements.rs
│   ├── capacity_reference.rs
│   ├── performance_reference.rs
│   ├── service_level_reference.rs
│   └── service_conditions.rs
│
├── management/
│   ├── mod.rs
│   ├── creation.rs
│   ├── amendment.rs
│   ├── replacement.rs
│   └── discontinuation.rs
│
└── validation/
    ├── mod.rs
    ├── definition_validation.rs
    ├── capability_validation.rs
    └── specification_validation.rs
```

Services shall support configurable delivery models, including time, distance, quantity, usage, milestones, recurring periods and outcomes.

Catalogue defines the service. It does not execute or certify its fulfilment.

### PART VIII — Commercial offerings

### 15\. Offering architecture

```text
src/offerings/
├── mod.rs
├── offering_definition.rs
├── offering_descriptor.rs
├── offering_item.rs
├── offering_context.rs
├── offering_conditions.rs
├── offering_capabilities.rs
│
├── configuration/
│   ├── mod.rs
│   ├── selectable_option.rs
│   ├── option_group.rs
│   ├── option_constraint.rs
│   ├── configuration_selection.rs
│   └── configuration_validation.rs
│
├── recurring/
│   ├── mod.rs
│   ├── recurring_definition.rs
│   ├── billing_plan_reference.rs
│   ├── usage_allowance.rs
│   ├── renewal_conditions.rs
│   ├── cancellation_conditions.rs
│   └── trial_reference.rs
│
├── rental/
│   ├── mod.rs
│   ├── rental_definition.rs
│   ├── resource_reference.rs
│   ├── duration_conditions.rs
│   ├── deposit_requirement.rs
│   ├── usage_conditions.rs
│   ├── excess_usage_conditions.rs
│   └── contract_reference.rs
│
├── digital/
│   ├── mod.rs
│   ├── digital_definition.rs
│   ├── content_reference.rs
│   ├── licence_conditions.rs
│   ├── licence_metric.rs
│   ├── access_duration.rs
│   ├── device_allowance.rs
│   └── delivery_reference.rs
│
├── management/
│   ├── mod.rs
│   ├── creation.rs
│   ├── amendment.rs
│   └── withdrawal.rs
│
└── validation/
    ├── mod.rs
    ├── offering_validation.rs
    ├── configuration_validation.rs
    └── condition_validation.rs
```

Recurring offerings shall reference existing Invoicing billing plans.

Rental offerings shall not record deposits as liabilities or recognise rental revenue.

Digital offerings shall not implement authentication, digital rights enforcement or file distribution infrastructure.

### 16\. Commercial terms

```text
src/commercial_terms/
├── mod.rs
├── terms_definition.rs
├── minimum_quantity.rs
├── maximum_quantity.rs
├── quantity_increment.rs
├── eligibility_condition.rs
├── fulfilment_condition.rs
├── lead_time.rs
├── delivery_condition.rs
├── payment_terms_reference.rs
├── return_policy_reference.rs
├── cancellation_condition.rs
├── commercial_restriction.rs
├── quotation_requirement.rs
├── negotiation_condition.rs
├── donation_condition.rs
├── barter_specification.rs
├── licensing_condition.rs
└── terms_validation.rs
```

Catalogue shall support free offerings, open-price offerings, negotiated prices, voluntary contributions, barter arrangements and requests for quotations.

It shall not establish that a donation, payment or exchange has actually occurred.

### PART IX — Categories and classification

### 17\. Organisation-defined categories

```text
src/categories/
├── mod.rs
├── category_definition.rs
├── category_hierarchy.rs
├── category_membership.rs
├── category_relationship.rs
├── category_constraints.rs
├── category_merge.rs
├── category_replacement.rs
└── category_validation.rs
```

Categories shall support hierarchical and non-hierarchical relationships.

An item may belong to multiple categories simultaneously.

### 18\. External classifications

```text
src/classification/
├── mod.rs
├── classification_reference.rs
├── classification_assignment.rs
├── classification_mapping.rs
├── classification_version_binding.rs
├── classification_resolution.rs
├── classification_provenance.rs
└── classification_validation.rs
```

Universal classifications shall remain with the appropriate Common infrastructure.

Catalogue owns the association between a commercial item and its classifications, not the universal classification datasets themselves.

### PART X — Attributes and specifications

### 19\. Dynamic attributes

```text
src/attributes/
├── mod.rs
├── attribute_definition.rs
├── attribute_schema.rs
├── attribute_value.rs
├── attribute_group.rs
├── attribute_constraint.rs
│
├── types/
│   ├── mod.rs
│   ├── text.rs
│   ├── numeric.rs
│   ├── boolean.rs
│   ├── temporal.rs
│   ├── quantity.rs
│   ├── monetary.rs
│   ├── enumeration.rs
│   ├── reference.rs
│   └── composite.rs
│
├── validation/
│   ├── mod.rs
│   ├── required_attributes.rs
│   ├── value_validation.rs
│   ├── dimensional_validation.rs
│   ├── conditional_attributes.rs
│   └── constraint_validation.rs
│
└── evolution/
    ├── mod.rs
    ├── schema_revision.rs
    ├── semantic_compatibility.rs
    ├── value_migration.rs
    └── migration_validation.rs
```

The attribute system shall distinguish missing, unknown, inapplicable and explicitly supplied values.

A change in an attribute's meaning shall not silently reinterpret historical records.

### 20\. Specifications

```text
src/specifications/
├── mod.rs
├── specification_definition.rs
├── specification_template.rs
├── technical_specification.rs
├── commercial_specification.rs
├── quality_specification.rs
├── performance_specification.rs
├── safety_specification.rs
├── regulatory_reference.rs
├── certification_reference.rs
├── specification_claim.rs
├── evidence_reference.rs
└── specification_validation.rs
```

A specification may state that a product has a particular characteristic.

Such a statement shall not be treated as independently verified regulatory compliance without authoritative evidence.

### PART XI — Variants and configuration

### 21\. Variant management

```text
src/variants/
├── mod.rs
├── variant_definition.rs
├── variant_dimension.rs
├── variant_option.rs
├── variant_combination.rs
├── variant_constraint.rs
├── variant_inheritance.rs
├── variant_override.rs
│
├── generation/
│   ├── mod.rs
│   ├── sparse_generation.rs
│   ├── lazy_generation.rs
│   ├── combination_validation.rs
│   └── generation_budget.rs
│
└── management/
    ├── mod.rs
    ├── creation.rs
    ├── amendment.rs
    ├── replacement.rs
    └── retirement.rs
```

### Example: configurable product variants

One canonical product with independently identifiable configurations.

T-shirt

Small

Black

White

Blue

Medium

Black

White

Blue

Large

Black

White

Blue

9 possible variants. Only required combinations need to be materialised.

Variant generation must not create every theoretical combination when only a small subset is commercially relevant.

### PART XII — Identifiers and measurement

### 22\. Commercial identifiers

```text
src/identifiers/
├── mod.rs
├── identifier_definition.rs
├── identifier_namespace.rs
├── identifier_assignment.rs
├── identifier_resolution.rs
├── identifier_alias.rs
├── identifier_history.rs
│
├── schemes/
│   ├── mod.rs
│   ├── sku.rs
│   ├── gtin_binding.rs
│   ├── isbn_binding.rs
│   ├── manufacturer_code.rs
│   ├── supplier_code.rs
│   └── external_identifier.rs
│
└── validation/
    ├── mod.rs
    ├── format_validation.rs
    ├── check_digit_binding.rs
    ├── uniqueness_validation.rs
    └── collision_resolution.rs
```

Internal identity shall remain separate from commercial identifiers.

SKU uniqueness shall be enforced within its configured namespace, not necessarily across every Book in Vimbai.

### 23\. Measurement

```text
src/measurement/
├── mod.rs
├── measurement_context.rs
├── quantity_binding.rs
├── dimension_binding.rs
├── base_unit.rs
├── sales_unit.rs
├── purchasing_unit.rs
├── packaging_unit.rs
├── service_unit.rs
├── conversion_binding.rs
├── item_specific_conversion.rs
└── measurement_validation.rs
```

| Offering    | Example measurements       |
| ----------- | -------------------------- |
| Fuel        | Litre, gallon              |
| Gold        | Gram, kilogram, troy ounce |
| Transport   | Passenger, trip, kilometre |
| Consulting  | Minute, hour, day          |
| Electricity | Kilowatt-hour              |
| Property    | Square metre, day, month   |
| Agriculture | Kilogram, tonne, bag       |
| Software    | User, licence, device      |

Catalogue shall own item-specific conversion facts, such as twelve bottles per carton.

Universal dimensional arithmetic shall remain in the authoritative shared unit infrastructure.

### PART XIII — Commercial pricing

### 24\. Canonical pricing subsystem

Pricing shall be consolidated into one authoritative subsystem rather than dispersed among products, services, offerings and price lists.

```text
src/pricing/
├── mod.rs
├── price_context.rs
├── price_reference.rs
├── price_outcome.rs
│
├── definitions/
│   ├── mod.rs
│   ├── price_definition.rs
│   ├── price_amount.rs
│   ├── price_currency.rs
│   ├── price_basis.rs
│   ├── tax_treatment_reference.rs
│   ├── effective_period.rs
│   └── price_validation.rs
│
├── models/
│   ├── mod.rs
│   ├── pricing_model.rs
│   ├── fixed.rs
│   ├── per_unit.rs
│   ├── graduated.rs
│   ├── volume.rs
│   ├── time_based.rs
│   ├── distance_based.rs
│   ├── usage_based.rs
│   ├── recurring.rs
│   ├── milestone.rs
│   ├── composite.rs
│   ├── negotiated.rs
│   ├── open_price.rs
│   └── free.rs
│
├── conditions/
│   ├── mod.rs
│   ├── quantity_condition.rs
│   ├── customer_condition.rs
│   ├── location_condition.rs
│   ├── channel_condition.rs
│   ├── market_condition.rs
│   ├── currency_condition.rs
│   ├── temporal_condition.rs
│   └── eligibility_condition.rs
│
├── price_lists/
│   ├── mod.rs
│   ├── price_list_definition.rs
│   ├── price_list_entry.rs
│   ├── price_list_scope.rs
│   ├── price_list_priority.rs
│   ├── price_list_inheritance.rs
│   ├── price_list_conflict.rs
│   └── price_list_validation.rs
│
├── formulas/
│   ├── mod.rs
│   ├── formula_definition.rs
│   ├── formula_input.rs
│   ├── expression_binding.rs
│   ├── dimensional_validation.rs
│   ├── monetary_validation.rs
│   ├── evaluation_binding.rs
│   └── evaluation_budget.rs
│
├── resolution/
│   ├── mod.rs
│   ├── resolution_request.rs
│   ├── candidate_selection.rs
│   ├── applicability.rs
│   ├── precedence.rs
│   ├── conflict_detection.rs
│   ├── missing_inputs.rs
│   ├── resolution_result.rs
│   └── resolution_receipt.rs
│
├── quotations/
│   ├── mod.rs
│   ├── price_quote.rs
│   ├── quote_validity.rs
│   ├── quote_conditions.rs
│   ├── quote_expiration.rs
│   └── quote_acceptance_binding.rs
│
├── snapshots/
│   ├── mod.rs
│   ├── price_snapshot.rs
│   ├── commercial_context_snapshot.rs
│   ├── calculation_evidence.rs
│   └── snapshot_verification.rs
│
├── simulation/
│   ├── mod.rs
│   ├── simulation_request.rs
│   ├── hypothetical_context.rs
│   ├── price_comparison.rs
│   ├── costing_result_binding.rs
│   └── simulation_result.rs
│
└── governance/
    ├── mod.rs
    ├── price_change_request.rs
    ├── approval_binding.rs
    ├── publication_binding.rs
    ├── scheduled_amendment.rs
    └── price_history.rs
```

Mathematical evaluation shall reuse appropriate Common or Calculations mechanisms.

Catalogue owns the commercial meaning of a pricing model, its inputs, applicability and resulting price evidence.

### 25\. Supported pricing models

| Model          | Example                                      |
| -------------- | -------------------------------------------- |
| Fixed          | $10 per product                              |
| Unit-based     | $5 per kilogram                              |
| Time-based     | $20 per hour                                 |
| Distance-based | $0.80 per kilometre                          |
| Graduated      | Different rates for successive usage bands   |
| Volume-based   | One applicable rate based on total quantity  |
| Recurring      | $30 per month                                |
| Milestone      | Price associated with a defined deliverable  |
| Composite      | Base price plus measured usage               |
| Negotiated     | Customer-specific agreed price               |
| Open price     | Price supplied at transaction time           |
| Free           | Explicit zero monetary consideration         |
| Formula        | Validated expression using authorised inputs |

Free, unknown and unavailable prices must remain distinct.

### 26\. Interactive commercial pricing example

### Transport service pricing

Industry-neutral composite pricing example

Base fare (USD)

Price per km (USD)

Distance

15 km

Waiting time

10 minutes

Waiting charge per minute (USD)

Resolved illustrative commercial price

### $15.00

Before taxes and discounts. This demonstration uses ordinary numerical arithmetic; production Vimbai must use exact monetary primitives.

The same composite pricing mechanism can support freight, consulting, equipment hire, utilities and other measured services.

No transport-specific pricing engine is required.

### 27\. Price resolution contract

Every price resolution must establish:

* Authoritative offering identity and revision.

* Applicable pricing model and revision.

* Quantity, measurement unit and currency.

* Commercial context and eligibility.

* Effective time and recorded time.

* Applicable price-list precedence.

* Required formula inputs.

* Rounding policy.

* Tax-inclusive or tax-exclusive designation.

* Applicable commercial restrictions.

* Result provenance and validity.

Resolution shall return an explicit outcome such as:

```text
Resolved
Free
NegotiationRequired
QuotationRequired
MissingInputs
Unavailable
Expired
Ambiguous
Unauthorised
Unsupported
Indeterminate
```

An ambiguous result must not silently select the first matching price.

### 28\. Commercial versus financial amounts

| Amount                 | Authority                                    |
| ---------------------- | -------------------------------------------- |
| Declared price         | Catalogue                                    |
| Applicable price       | Catalogue                                    |
| Quoted price           | Catalogue or authoritative quotation service |
| Agreed price           | Commercial transaction or Contracts          |
| Applied discount       | Invoicing                                    |
| Invoiced amount        | Invoicing                                    |
| Recognised revenue     | Accounting                                   |
| Outstanding receivable | Receivables and ledger-backed services       |
| Settled amount         | Payments and authoritative financial records |

These amounts must never be treated as automatically equivalent.

### PART XIV — Composite offerings

### 29\. Bundles and packages

```text
src/bundles/
├── mod.rs
├── bundle_definition.rs
├── bundle_component.rs
├── component_quantity.rs
├── optional_component.rs
├── substitution_condition.rs
├── bundle_constraint.rs
├── bundle_configuration.rs
├── bundle_pricing_reference.rs
│
├── resolution/
│   ├── mod.rs
│   ├── component_resolution.rs
│   ├── nested_resolution.rs
│   ├── cycle_detection.rs
│   └── expansion_budget.rs
│
└── validation/
    ├── mod.rs
    ├── composition_validation.rs
    ├── quantity_validation.rs
    └── compatibility_validation.rs
```

Products, service packages and mixed offerings shall reuse the same composition mechanism.

A bundle may contain other bundles, subject to cycle detection and resource budgets.

Catalogue shall not perform inventory assembly or accounting revenue allocation.

### PART XV — Availability

### 30\. Commercial availability

```text
src/availability/
├── mod.rs
├── availability_definition.rs
├── availability_context.rs
├── availability_period.rs
├── availability_condition.rs
├── seasonal_availability.rs
├── location_availability.rs
├── channel_availability.rs
├── operational_availability_reference.rs
├── reservation_reference.rs
├── availability_snapshot.rs
├── freshness.rs
└── resolution.rs
```

Three concepts must remain independent.

Published

Offering is visible.

Available

Operational capacity is confirmed.

Reserved

Authoritative allocation exists.

Catalogue may declare commercial availability conditions.

Actual stock, seat availability, production capacity and resource reservations shall come from their respective operational owners.

### PART XVI — Sourcing

### 31\. Supplier and manufacturer associations

```text
src/sourcing/
├── mod.rs
├── source_association.rs
├── source_identity_reference.rs
├── source_authority.rs
│
├── suppliers/
│   ├── mod.rs
│   ├── supplier_reference.rs
│   ├── supplier_item_mapping.rs
│   ├── supplier_catalogue_reference.rs
│   ├── supplier_price_reference.rs
│   ├── order_quantity_condition.rs
│   ├── lead_time_specification.rs
│   └── sourcing_conditions.rs
│
├── manufacturers/
│   ├── mod.rs
│   ├── manufacturer_reference.rs
│   ├── manufacturer_item_mapping.rs
│   ├── manufacturer_specification.rs
│   ├── origin_reference.rs
│   └── manufacturer_relationship.rs
│
└── comparison/
    ├── mod.rs
    ├── comparison_context.rs
    ├── comparable_offering.rs
    ├── measurement_alignment.rs
    └── comparison_result.rs
```

Catalogue shall not create a competing supplier or manufacturer identity registry.

Supplier comparison must preserve currency, measurement, quantity and commercial conditions. Different offers shall not be treated as directly comparable when essential inputs are missing.

### PART XVII — Packaging and traceability

### 32\. Packaging

```text
src/packaging/
├── mod.rs
├── packaging_definition.rs
├── packaging_hierarchy.rs
├── packaging_quantity.rs
├── packaging_dimensions.rs
├── packaging_material.rs
├── packaging_identifier.rs
├── reusable_packaging.rs
├── conversion_binding.rs
└── packaging_validation.rs
```

### Illustrative packaging hierarchy

Total bottles

### 480

Total volume

### 240 L

Catalogue defines the packaging relationship. Inventory determines the actual quantities held.

### 33\. Traceability specifications

```text
src/traceability/
├── mod.rs
├── traceability_definition.rs
├── serialisation_requirement.rs
├── batch_requirement.rs
├── lot_requirement.rs
├── expiration_requirement.rs
├── origin_requirement.rs
├── certification_requirement.rs
├── chain_of_custody_reference.rs
├── recall_reference.rs
└── traceability_validation.rs
```

Catalogue declares traceability requirements.

Individual serial numbers, physical batches, stock movements and recall execution belong to their authoritative operational owners.

### PART XVIII — Warranties and compatibility

### 34\. Warranties

```text
src/warranties/
├── mod.rs
├── warranty_definition.rs
├── warranty_provider_reference.rs
├── warranty_duration.rs
├── warranty_coverage.rs
├── warranty_exclusion.rs
├── warranty_condition.rs
├── guarantee_definition.rs
├── service_level_reference.rs
├── contract_reference.rs
└── warranty_validation.rs
```

Catalogue publishes warranty terms but shall not recognise warranty provisions, process claims or determine insurance liabilities.

### 35\. Relationships

```text
src/relationships/
├── mod.rs
├── relationship_definition.rs
├── relationship_type.rs
├── relationship_direction.rs
├── relationship_constraint.rs
├── alternative.rs
├── substitute.rs
├── complementary.rs
├── accessory.rs
├── replacement.rs
├── replacement_chain.rs
├── component_reference.rs
├── service_dependency.rs
└── relationship_validation.rs
```

### 36\. Compatibility rules

```text
src/compatibility_rules/
├── mod.rs
├── compatibility_definition.rs
├── compatibility_context.rs
├── required_characteristic.rs
├── excluded_characteristic.rs
├── compatibility_constraint.rs
├── compatibility_resolution.rs
├── compatibility_evidence.rs
└── compatibility_result.rs
```

Compatibility claims shall be distinguishable from independently verified compatibility evidence.

### PART XIX — Markets, locations and channels

### 37\. Markets

```text
src/markets/
├── mod.rs
├── market_definition.rs
├── market_offering.rs
├── market_currency.rs
├── market_price_reference.rs
├── market_condition.rs
├── jurisdiction_reference.rs
├── market_eligibility.rs
└── market_validation.rs
```

### 38\. Locations

```text
src/locations/
├── mod.rs
├── location_reference.rs
├── branch_reference.rs
├── service_area.rs
├── distribution_area.rs
├── location_offering.rs
└── location_validation.rs
```

Catalogue shall not implement geographic routing, vehicle navigation or an independent organisation registry.

### 39\. Commercial channels

```text
src/channels/
├── mod.rs
├── channel_definition.rs
├── channel_offering.rs
├── channel_price_reference.rs
├── channel_visibility.rs
├── channel_availability_reference.rs
├── channel_publication_reference.rs
└── channel_validation.rs
```

Channels may include physical stores, websites, mobile applications, marketplaces, wholesale networks and contractual sales.

External marketplace communication belongs to Integrations.

### PART XX — Localisation and media

### 40\. Localisation

```text
src/localisation/
├── mod.rs
├── locale_binding.rs
├── translated_name.rs
├── translated_description.rs
├── translated_attribute.rs
├── locale_fallback.rs
├── regional_specification.rs
├── regional_offering.rs
├── currency_display_binding.rs
├── unit_display_binding.rs
└── localisation_validation.rs
```

Localisation must not alter the authoritative meaning of quantities, prices or commercial conditions.

### 41\. Media associations

```text
src/media/
├── mod.rs
├── media_reference.rs
├── image_reference.rs
├── video_reference.rs
├── technical_drawing_reference.rs
├── manual_reference.rs
├── specification_document_reference.rs
├── certification_document_reference.rs
├── accessibility_description.rs
├── media_ordering.rs
└── media_validation.rs
```

Platform Documents shall own authoritative content storage, document revisions, encryption bindings and document lifecycle.

Catalogue shall own only the association of those documents with its commercial definitions.

### PART XXI — Publication and lifecycle

### 42\. Publication

```text
src/publication/
├── mod.rs
├── publication_request.rs
├── publication_scope.rs
├── publication_context.rs
├── publication_validation.rs
├── approval_reference.rs
├── publication_snapshot.rs
├── publication_schedule.rs
├── publication_receipt.rs
├── withdrawal.rs
├── replacement.rs
└── external_publication_binding.rs
```

Local publication and external publication must have separate outcomes.

A locally published offering must not be reported as successfully published to an external marketplace without confirmation.

### 43\. Canonical lifecycle

```text
src/lifecycle/
├── mod.rs
├── lifecycle_state.rs
├── lifecycle_transition.rs
├── transition_requirements.rs
├── transition_validation.rs
├── activation.rs
├── suspension.rs
├── discontinuation.rs
├── retirement.rs
├── archival.rs
├── restoration.rs
└── lifecycle_evidence.rs
```

Draft

Validated

Approved where required

Active

Suspended

Discontinued

Retired / Archived

Publication and availability are separate state dimensions. Suspension may be reversible through an authorised transition.

Individual subsystems shall define their business-specific transition requirements but reuse the canonical lifecycle mechanism.

### PART XXII — Historical integrity

### 44\. Versioning and bitemporal history

```text
src/versioning/
├── mod.rs
├── version_identity.rs
├── revision_metadata.rs
├── revision_parent.rs
├── revision_snapshot.rs
├── revision_comparison.rs
├── revision_history.rs
│
├── temporal/
│   ├── mod.rs
│   ├── effective_time.rs
│   ├── recorded_time.rs
│   ├── temporal_interval.rs
│   ├── future_amendment.rs
│   └── historical_resolution.rs
│
└── verification/
    ├── mod.rs
    ├── revision_integrity.rs
    ├── snapshot_integrity.rs
    └── history_validation.rs
```

Catalogue shall distinguish:

| Temporal concept | Meaning                              |
| ---------------- | ------------------------------------ |
| Effective time   | When a commercial definition applies |
| Recorded time    | When Vimbai recorded the definition  |
| Publication time | When the definition became published |
| Observation time | When external evidence was observed  |

### Historical price preservation

An invoice issued in January at $10 retains that price even after the current catalogue price becomes $20.

Historical commercial facts must remain independently interpretable.

A historical invoice shall not depend exclusively on a mutable current product record.

### PART XXIII — Governance and confidentiality

### 45\. Commercial governance

```text
src/governance/
├── mod.rs
├── commercial_policy.rs
├── commercial_authority_reference.rs
├── publication_requirements.rs
├── price_change_requirements.rs
├── regulated_offering_reference.rs
├── exception_request.rs
├── approval_binding.rs
├── policy_revision.rs
└── governance_evidence.rs
```

Catalogue owns commercial requirements, not general security policy or approval execution.

Security and Workflow shall provide authoritative protective and approval mechanisms.

### 46\. Confidential commercial information

```text
src/privacy/
├── mod.rs
├── commercial_visibility.rs
├── public_projection.rs
├── customer_specific_projection.rs
├── confidential_price_reference.rs
├── confidential_supplier_reference.rs
├── internal_specification_projection.rs
├── disclosure_decision_binding.rs
└── retention_policy_binding.rs
```

Public catalogue publication shall not automatically disclose:

* Acquisition costs.

* Confidential supplier prices.

* Negotiated customer prices.

* Internal product specifications.

* Commercial contracts.

* Restricted identities.

* Security or access-control information.

Catalogue shall consume authoritative disclosure decisions from Security and Access Control.

### PART XXIV — Quality and discovery

### 47\. Catalogue quality

```text
src/quality/
├── mod.rs
├── quality_requirement.rs
├── quality_issue.rs
├── completeness_validation.rs
├── consistency_validation.rs
├── duplicate_detection.rs
├── conflicting_identifier.rs
├── invalid_attribute.rs
├── ambiguous_price.rs
├── orphaned_relationship.rs
├── stale_reference.rs
├── resolution_request.rs
├── merge_validation.rs
└── quality_result.rs
```

Duplicate detection shall be implemented once and reused by import, registration and quality operations.

Potential duplicates must not be automatically merged without appropriate authority.

### 48\. Search

```text
src/search/
├── mod.rs
├── search_request.rs
├── search_context.rs
├── search_result.rs
├── search_filter.rs
├── search_facet.rs
├── search_sort.rs
├── identifier_search.rs
├── attribute_search.rs
├── category_search.rs
├── multilingual_search.rs
├── similarity_binding.rs
├── index_requirements.rs
└── search_projection.rs
```

Physical search indexing and query execution shall use authoritative storage or search infrastructure.

Catalogue shall define commercial query semantics and authorisation requirements.

### 49\. Queries

```text
src/queries/
├── mod.rs
├── catalogue_query.rs
├── product_query.rs
├── service_query.rs
├── offering_query.rs
├── variant_query.rs
├── price_query.rs
├── classification_query.rs
├── relationship_query.rs
├── historical_query.rs
├── comparison_query.rs
├── snapshot_query.rs
└── pagination_contract.rs
```

### 50\. Operational statistics

```text
src/statistics/
├── mod.rs
├── catalogue_counts.rs
├── product_counts.rs
├── service_counts.rs
├── variant_counts.rs
├── active_offering_counts.rs
├── classification_counts.rs
├── completeness_statistics.rs
└── statistics_snapshot.rs
```

Catalogue shall provide operational statistics, not duplicate financial analysis, demand forecasting or profitability reporting.

### PART XXV — Import, export and bulk operations

### 51\. Catalogue import

```text
src/import/
├── mod.rs
├── import_request.rs
├── import_manifest.rs
├── import_context.rs
├── source_authority.rs
│
├── sources/
│   ├── mod.rs
│   ├── structured_data_binding.rs
│   ├── spreadsheet_binding.rs
│   ├── external_catalogue_binding.rs
│   └── extraction_result_binding.rs
│
├── processing/
│   ├── mod.rs
│   ├── catalogue_mapping.rs
│   ├── identity_resolution.rs
│   ├── duplicate_detection_binding.rs
│   ├── conflict_detection.rs
│   ├── staged_validation.rs
│   ├── import_checkpoint.rs
│   └── import_commitment.rs
│
└── outcomes/
    ├── mod.rs
    ├── import_receipt.rs
    ├── accepted_record.rs
    ├── rejected_record.rs
    ├── unresolved_record.rs
    └── import_summary.rs
```

Integrations shall handle external communication and generic exchange formats.

Multimodal and OCR shall extract information from physical catalogues, photographs and documents.

Catalogue shall validate and commit authorised commercial definitions.

### 52\. Import workflow

1

Receive source

Spreadsheet, document, API or existing system

2

Extract and transform

Multimodal or Integrations

3

Map commercial facts

Catalogue-specific semantic mapping

4

Validate and stage

Schema, identity, duplicates and authority

5

Review exceptions

Resolve missing or conflicting information

6

Commit authorised definitions

Durable catalogue records

7

Return import receipt

Accepted, rejected, unresolved and pending records

An interrupted import shall be resumable or return an explicit partial outcome.

### 53\. Export

```text
src/export/
├── mod.rs
├── export_request.rs
├── export_scope.rs
├── export_manifest.rs
├── export_snapshot.rs
├── field_selection.rs
├── disclosure_binding.rs
├── format_binding.rs
├── streaming_export.rs
├── export_checkpoint.rs
├── export_verification.rs
└── export_receipt.rs
```

Users shall be able to export authorised commercial information without mandatory dependence on Vimbai.

Encrypted whole-Book export and restoration shall remain with the Books infrastructure.

### 54\. Bulk operations

```text
src/bulk/
├── mod.rs
├── bulk_request.rs
├── bulk_selection.rs
├── bulk_plan.rs
├── bulk_validation.rs
├── bulk_checkpoint.rs
├── bulk_cancellation.rs
│
├── operations/
│   ├── mod.rs
│   ├── create.rs
│   ├── amend.rs
│   ├── update_prices.rs
│   ├── classify.rs
│   ├── publish.rs
│   └── retire.rs
│
└── outcomes/
    ├── mod.rs
    ├── item_outcome.rs
    ├── partial_outcome.rs
    ├── bulk_summary.rs
    └── bulk_receipt.rs
```

Bulk operations shall reuse ordinary domain commands rather than introduce alternative paths that bypass validation or authorisation.

### PART XXVI — Persistence and concurrency

### 55\. Persistence contracts

```text
src/persistence/
├── mod.rs
├── repository_contract.rs
├── transaction_requirements.rs
├── uniqueness_requirements.rs
├── index_requirements.rs
├── snapshot_requirements.rs
├── historical_storage_requirements.rs
├── pagination_requirements.rs
├── persistence_receipt.rs
└── storage_conformance.rs
```

Catalogue shall remain database-neutral.

Database adapters shall implement physical storage, indexing, transaction isolation and durability.

The crate must not require a complete catalogue scan to resolve a known item identity.

### 56\. Concurrency

```text
src/concurrency/
├── mod.rs
├── expected_revision.rs
├── conditional_mutation.rs
├── uniqueness_guard.rs
├── publication_consistency.rs
├── price_snapshot_consistency.rs
├── concurrent_import.rs
├── revision_conflict.rs
├── merge_conflict.rs
├── transaction_binding.rs
└── concurrency_verification.rs
```

| Concurrent scenario                    | Required behaviour                            |
| -------------------------------------- | --------------------------------------------- |
| Two users create the same scoped SKU   | Enforce applicable uniqueness                 |
| Two users change the same price        | Detect conflicting revisions                  |
| Invoice created during price amendment | Preserve consistent authorised price facts    |
| Offering retired during sale           | Apply explicit eligibility and snapshot rules |
| Two imports contain the same item      | Resolve identity or return conflict           |
| Variant changes during publication     | Publish a consistent validated revision       |
| Worker loses execution authority       | Prevent stale worker commitment               |
| Concurrent Book access                 | Preserve isolation                            |

Catalogue shall define domain-specific concurrency invariants while reusing Database and Runtime coordination mechanisms.

### 57\. Idempotency

```text
src/idempotency/
├── mod.rs
├── operation_identity_binding.rs
├── request_fingerprint.rs
├── idempotency_scope.rs
├── previous_outcome.rs
├── conflicting_request.rs
├── commitment_binding.rs
└── idempotency_verification.rs
```

Repeated delivery of an identical authorised operation shall not create unintended duplicates.

Reusing an operation identity with a different payload shall produce an explicit conflict.

Where the idempotency receipt and mutation cannot be committed atomically, the operation shall use an authoritative recoverable coordination mechanism.

### PART XXVII — Offline, distributed and federated operation

### 58\. Offline Catalogue

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_operation.rs
├── local_revision.rs
├── provisional_identifier.rs
├── deferred_validation.rs
├── deferred_publication.rs
├── conflict_semantics.rs
├── reconciliation_binding.rs
└── offline_outcome.rs
```

A user shall be able to manage permitted products and services without internet connectivity.

| Operation                                  | Offline behaviour                          |
| ------------------------------------------ | ------------------------------------------ |
| Create local product                       | Allowed when authorised                    |
| Create local service                       | Allowed when authorised                    |
| Amend local price                          | Allowed under applicable policy            |
| View local catalogue                       | Allowed                                    |
| Import local spreadsheet                   | Allowed with local resources               |
| Publish to external marketplace            | Deferred until confirmed                   |
| Confirm remote stock availability          | Unknown unless supported by valid evidence |
| Verify globally unique external identifier | Provisional or deferred                    |
| Synchronise remote changes                 | Deferred until connectivity exists         |

Offline Sync owns replication, checkpoints, synchronisation transport and general conflict coordination.

Catalogue owns the semantic rules for resolving commercial conflicts.

### 59\. Distributed operation

Distributed execution shall not require a separate Catalogue infrastructure engine.

Catalogue shall supply:

* Scoped operation descriptors.

* Required transaction boundaries.

* Consistency requirements.

* Workload partitioning hints.

* Checkpoint semantics.

* Resource estimates.

* Recovery requirements.

* Authoritative revision constraints.

Runtime and Database shall execute these requirements through their established contracts.

### 60\. Federation

```text
src/federation/
├── mod.rs
├── external_catalogue_reference.rs
├── external_offering_reference.rs
├── exchange_agreement_reference.rs
├── source_authority_binding.rs
├── classification_mapping.rs
├── external_revision_reference.rs
├── federated_price_reference.rs
├── disclosure_binding.rs
├── reconciliation.rs
└── federation_verification.rs
```

Independent Vimbai installations may exchange authorised commercial definitions without relying on a mandatory central catalogue database.

Installation A

Independent organisation

Installation B

Independent organisation

Authorised catalogue exchange

Versioned definitions · Provenance · Disclosure constraints

Installation C

Self-hosted deployment

Federated discovery shall not imply authority to purchase, reserve or financially commit an operation.

### PART XXVIII — Consolidated cross-component integration

### 61\. Integration directory

All Catalogue-specific cross-component contracts shall be consolidated.

```text
src/integration/
├── mod.rs
│
├── accounting/
│   ├── mod.rs
│   ├── economic_offering_reference.rs
│   ├── accounting_classification_reference.rs
│   └── commercial_snapshot_binding.rs
│
├── invoicing/
│   ├── mod.rs
│   ├── invoice_item_reference.rs
│   ├── offering_snapshot_binding.rs
│   ├── discount_eligibility_binding.rs
│   ├── billing_plan_reference.rs
│   └── price_resolution_binding.rs
│
├── costing/
│   ├── mod.rs
│   ├── cost_reference.rs
│   ├── cost_snapshot_binding.rs
│   ├── contribution_result_binding.rs
│   └── profitability_result_binding.rs
│
├── taxation/
│   ├── mod.rs
│   ├── tax_category_reference.rs
│   ├── tax_treatment_reference.rs
│   ├── exemption_reference.rs
│   └── tax_result_binding.rs
│
├── inventory/
│   ├── mod.rs
│   ├── inventory_item_reference.rs
│   ├── tracking_requirements_binding.rs
│   ├── stock_availability_binding.rs
│   └── reservation_reference.rs
│
├── assets/
│   ├── mod.rs
│   ├── asset_reference.rs
│   └── asset_classification_binding.rs
│
├── contracts/
│   ├── mod.rs
│   ├── contractual_offering_reference.rs
│   └── agreed_terms_binding.rs
│
├── procurement/
│   ├── mod.rs
│   ├── supplier_offering_reference.rs
│   └── purchasing_snapshot_binding.rs
│
├── operations/
│   ├── mod.rs
│   ├── fulfilment_reference.rs
│   ├── capacity_reference.rs
│   └── operational_outcome_binding.rs
│
├── identity/
│   ├── mod.rs
│   ├── participant_reference.rs
│   └── commercial_relationship_binding.rs
│
├── books/
│   ├── mod.rs
│   ├── book_scope_binding.rs
│   ├── book_capability_binding.rs
│   └── snapshot_component_binding.rs
│
├── tenancy/
│   ├── mod.rs
│   ├── organisation_reference.rs
│   └── scope_binding.rs
│
├── security/
│   ├── mod.rs
│   ├── security_context_binding.rs
│   ├── operation_authority_binding.rs
│   ├── protective_decision_binding.rs
│   ├── disclosure_binding.rs
│   ├── obligation_binding.rs
│   └── evidence_reference.rs
│
├── access_control/
│   ├── mod.rs
│   ├── resource_descriptor.rs
│   ├── action_descriptor.rs
│   └── authorisation_binding.rs
│
├── documents/
│   ├── mod.rs
│   ├── document_reference.rs
│   └── document_revision_binding.rs
│
├── multimodal/
│   ├── mod.rs
│   ├── extraction_result_binding.rs
│   └── extraction_provenance.rs
│
├── intelligence/
│   ├── mod.rs
│   ├── classification_recommendation.rs
│   ├── duplicate_signal_binding.rs
│   ├── price_recommendation_binding.rs
│   └── recommendation_feedback.rs
│
├── workflow/
│   ├── mod.rs
│   ├── approval_request_binding.rs
│   └── approval_outcome_binding.rs
│
├── runtime/
│   ├── mod.rs
│   ├── workload_descriptor.rs
│   ├── resource_requirement.rs
│   └── execution_outcome_binding.rs
│
├── cache/
│   ├── mod.rs
│   ├── revision_descriptor.rs
│   ├── invalidation_dependency.rs
│   └── freshness_binding.rs
│
├── events/
│   ├── mod.rs
│   └── publication_binding.rs
│
├── offline_sync/
│   ├── mod.rs
│   ├── revision_exchange_binding.rs
│   └── conflict_outcome_binding.rs
│
├── external_integrations/
│   ├── mod.rs
│   ├── external_catalogue_binding.rs
│   └── exchange_receipt_binding.rs
│
└── audit/
    ├── mod.rs
    ├── operation_evidence_binding.rs
    └── verification_evidence_binding.rs
```

These are candidate logical contracts. A file shall only be created if it owns a distinct Catalogue-specific responsibility not already provided by an existing authoritative contract.

Application shall coordinate cross-domain operations without creating circular crate dependencies.

### PART XXIX — Financial integrity

### 62\. Ledger Core boundary

Catalogue shall not contain:

* Journal posting engines.

* Debit and credit engines.

* Financial balance registers.

* Trial balance calculation engines.

* Revenue recognition engines.

* Inventory valuation engines.

* Financial period closing engines.

* Ledger hash chains.

* Financial transaction reversal engines.

### 63\. Financial consequences

| Operation                      | Ledger consequence                                   |
| ------------------------------ | ---------------------------------------------------- |
| Create product                 | None by itself                                       |
| Create service                 | None by itself                                       |
| Change declared price          | None by itself                                       |
| Add product variant            | None                                                 |
| Publish catalogue              | None by itself                                       |
| Create price list              | None                                                 |
| Generate commercial quotation  | None by itself                                       |
| Retire product                 | None by itself                                       |
| Complete sale                  | Accounting determines recognition                    |
| Deliver service                | Accounting determines recognition                    |
| Receive payment                | Authoritative financial services determine treatment |
| Recognise warranty provision   | Accounting determines recognition                    |
| Recognise inventory impairment | Accounting determines recognition                    |

A Catalogue operation must not report a financial transaction as committed.

### 64\. Monetary integrity

All commercial monetary values shall use authoritative exact monetary primitives.

The established six-decimal wire boundary shall be respected, subject to verification of the current authoritative monetary contract.

Catalogue shall not:

* Use binary floating-point arithmetic for authoritative monetary values.

* Assume every currency has two decimal places.

* Silently substitute zero for unknown prices.

* Substitute an exchange rate of one for missing currency conversions.

* Perform currency conversion without authoritative rate evidence.

* Round prematurely at intermediate calculation stages.

* Treat commercial prices as recognised accounting values.

### PART XXX — Security architecture

### 65\. Zero-trust security

Catalogue shall consume the existing Security, RBAC and ABAC infrastructure.

It shall not implement a competing security policy engine.

Catalogue operation request

Identity

Authenticated actor

Tenancy / Books

Authoritative scope

RBAC · ABAC · Security

Permissions, protective decisions and obligations

Catalogue domain validation

Commercial invariants, revision checks and operation conditions

Authorised durable commitment

Catalogue shall distinguish security decisions from domain validation results.

An authorised user may still submit an invalid commercial definition, which must be rejected.

### 66\. Candidate permission resources

| Resource            | Candidate actions                      |
| ------------------- | -------------------------------------- |
| Catalogue           | Read, create, amend, retire            |
| Product             | Read, create, amend, discontinue       |
| Service             | Read, create, amend, discontinue       |
| Offering            | Read, create, amend, publish, withdraw |
| Price               | Read, propose, amend, publish          |
| Price list          | Read, create, amend, publish           |
| Confidential price  | Read, disclose                         |
| Import              | Prepare, validate, commit, cancel      |
| Export              | Prepare, disclose, execute             |
| Bulk operation      | Prepare, execute, cancel               |
| Historical revision | Read, verify                           |
| Federation exchange | Discover, receive, publish             |

These identifiers must be reconciled with the authoritative service and permission registries before implementation.

### PART XXXI — Books and encrypted portability

### 67\. Support for all Book types

Catalogue shall be available wherever the applicable Book capabilities and entitlements permit it.

| Book type                  | Example use                                            |
| -------------------------- | ------------------------------------------------------ |
| Personal                   | Personal economic offerings and item references        |
| Household                  | Household purchasing and shared commercial definitions |
| Community                  | Community products and services                        |
| Sole trader                | Goods and services sold by an individual               |
| Partnership                | Shared commercial catalogue                            |
| Company                    | Enterprise products and services                       |
| Cooperative                | Member-produced goods and services                     |
| Nonprofit                  | Services, programmes and fundraising offerings         |
| Government                 | Public services and applicable charges                 |
| International organisation | Multi-jurisdictional commercial definitions            |
| Custom Book                | Configured applicable offerings                        |

Book types shall not be hardcoded independently inside Catalogue.

The existing or proposed authoritative Books capability registry shall determine applicability.

### 68\. Encrypted Book integration

Catalogue shall support participation in the previously discussed encrypted Book formats.

| Format     | Catalogue participation                                  |
| ---------- | -------------------------------------------------------- |
| .vbook     | Complete authorised Catalogue component snapshot         |
| .vbooks    | Independent Catalogue components within encrypted Books  |
| .vbackup   | Catalogue backup data and revision history               |
| .vdelta    | Authorised incremental commercial changes                |
| .vdoc      | References to associated encrypted documents             |
| .vtemplate | Portable commercial definition templates where supported |

Catalogue shall not implement encryption, key management, encrypted container parsing or whole-Book restoration.

Those responsibilities remain with their authoritative owners.

### 69\. Monetization separation

Catalogue manages what Vimbai users sell.

Monetization manages what Vimbai itself sells.

Catalogue shall not determine Vimbai subscription prices, free-tier restrictions, trial periods or feature entitlements.

### PART XXXII — Events and intelligence

### 70\. Catalogue events

```text
src/events/
├── mod.rs
├── event_descriptor.rs
├── catalogue_created.rs
├── product_created.rs
├── product_revised.rs
├── service_created.rs
├── service_revised.rs
├── variant_created.rs
├── offering_published.rs
├── offering_withdrawn.rs
├── price_changed.rs
├── price_list_published.rs
├── classification_changed.rs
├── product_discontinued.rs
├── catalogue_imported.rs
└── catalogue_retired.rs
```

Catalogue owns event meaning and payload requirements.

Platform Events owns publication, distribution, subscriptions and replay.

Events representing committed changes shall not be published as committed before the authoritative operation succeeds.

### 71\. Intelligence integration

Vimbai Intelligence may assist users with:

* Product classification.

* Duplicate detection recommendations.

* Missing specification identification.

* Attribute recommendations.

* Commercial price recommendations.

* Product similarity.

* Catalogue quality evaluation.

* Demand-related signals.

* Commercial anomaly identification.

Catalogue must remain fully functional without AI.

Recommendations shall never automatically become authorised prices, published offerings or committed commercial definitions.

### PART XXXIII — Resilience and recovery

### 72\. Domain-specific recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── incomplete_creation.rs
├── incomplete_amendment.rs
├── incomplete_publication.rs
├── interrupted_import.rs
├── interrupted_export.rs
├── incomplete_bulk_operation.rs
├── identifier_reconciliation.rs
├── revision_reconciliation.rs
├── uncertain_outcome.rs
├── reference_reconciliation.rs
└── recovery_verification.rs
```

General crash recovery, worker restart, database restoration and distributed failover shall remain with Runtime, Database and Books.

Catalogue shall define how interrupted commercial operations are reconciled.

A failed catalogue import in one organisation must not corrupt another organisation's commercial records or committed ledger transactions.

### 73\. Resource management

```text
src/resources/
├── mod.rs
├── workload_descriptor.rs
├── resource_requirements.rs
├── query_budget.rs
├── expansion_budget.rs
├── formula_budget.rs
├── import_budget.rs
├── export_budget.rs
├── streaming_requirements.rs
└── resource_outcome.rs
```

Catalogue shall support resource-constrained mobile devices and large distributed deployments.

No artificial business capacity ceiling shall be permanently embedded in the engine.

However, configurable resource budgets, bounded processing and protection against resource exhaustion are mandatory.

### 74\. Illustrative scalability test workloads

### Proposed catalogue scalability workloads

Logarithmic illustration of engineering test targets, not measured capacity.

Individual deployment

10,000

Small enterprise

100,000

Large enterprise

1 million

Enterprise deployment

10 million

Distributed deployment

100 million

Federated ecosystem

1 billion

The actual supported scale must be established through benchmarks, deployment profiles and verification evidence.

### PART XXXIV — Migration and compatibility

### 75\. Migration

```text
src/migration/
├── mod.rs
├── migration_descriptor.rs
├── legacy_item_mapping.rs
├── legacy_service_mapping.rs
├── legacy_price_mapping.rs
├── legacy_identifier_mapping.rs
├── source_authority_resolution.rs
├── historical_reference_preservation.rs
├── staged_migration.rs
├── migration_checkpoint.rs
├── migration_receipt.rs
└── migration_verification.rs
```

Before introducing Catalogue, existing product references and commercial data throughout Vimbai must be identified.

Migration shall preserve existing invoice, costing and accounting references.

It shall not silently create duplicate product identities or reinterpret historical prices.

### 76\. Technical compatibility

```text
src/compatibility/
├── mod.rs
├── contract_version.rs
├── schema_compatibility.rs
├── legacy_reference.rs
├── forward_compatibility.rs
├── backward_compatibility.rs
├── unsupported_definition.rs
└── compatibility_verification.rs
```

This subsystem concerns software and schema compatibility.

It remains separate from `compatibility_rules/`, which concerns commercial compatibility between products and services.

### PART XXXV — Declarative configuration

### 77\. Industry-neutral catalog

The earlier proposal for dedicated sector profiles shall be replaced with reusable commercial capabilities.

This respects Vimbai's previously established restriction against industry-specific implementations and profiles.

```text
catalog/
├── item_types/
│   ├── item-type.schema.json
│   ├── physical.json
│   ├── digital.json
│   ├── service.json
│   ├── composite.json
│   └── custom/
│
├── attributes/
│   ├── attribute.schema.json
│   ├── physical/
│   ├── temporal/
│   ├── dimensional/
│   ├── qualitative/
│   └── custom/
│
├── specifications/
│   ├── specification.schema.json
│   ├── technical/
│   ├── commercial/
│   ├── performance/
│   └── custom/
│
├── offering_templates/
│   ├── offering-template.schema.json
│   ├── direct_sale.json
│   ├── rental.json
│   ├── recurring.json
│   ├── usage_based.json
│   ├── configurable.json
│   ├── composite.json
│   └── custom/
│
├── pricing_models/
│   ├── pricing-model.schema.json
│   ├── fixed.json
│   ├── per_unit.json
│   ├── graduated.json
│   ├── volume.json
│   ├── time_based.json
│   ├── distance_based.json
│   ├── usage_based.json
│   ├── composite.json
│   └── custom/
│
├── relationship_types/
├── measurement_templates/
├── packaging_templates/
├── commercial_conditions/
├── visibility_definitions/
├── policies/
├── locales/
└── migrations/
```

These declarative assets shall configure the canonical implementation rather than introduce competing engines.

### 78\. Industry support through composition

| User               | Configurable capabilities                                    |
| ------------------ | ------------------------------------------------------------ |
| Transport operator | Distance, passenger, trip, time, recurring price             |
| Farmer             | Weight, grade, packaging, origin, batch requirements         |
| Retailer           | Variants, SKU, price lists, bundles                          |
| Manufacturer       | Components, specifications, material characteristics         |
| Miner              | Weight, purity, grade, origin                                |
| Consultant         | Time-based pricing, deliverables, milestones                 |
| School             | Recurring offerings, service duration, eligibility           |
| Hospital           | Service descriptions, commercial restrictions, service units |
| Property owner     | Area, duration, rental conditions                            |
| Utility provider   | Usage-based prices, graduated tariffs                        |
| Government         | Public service descriptions and applicable charges           |
| Software company   | Digital offerings, licences and recurring billing references |

No dedicated industry engine is required inside Catalogue.

### PART XXXVI — International standards

### 79\. Standards interoperability

| Standard          | Intended binding                    |
| ----------------- | ----------------------------------- |
| GS1 GTIN          | Commercial product identifiers      |
| EAN / UPC         | Barcode identifier references       |
| ISBN              | Publication identifiers             |
| UNSPSC            | Product and service classifications |
| GS1 GPC           | Product classifications             |
| CPC               | Product and service classifications |
| Harmonized System | Commodity classifications           |
| SI                | Measurement references              |
| UN/CEFACT units   | Commercial measurement exchange     |
| UBL               | Commercial document exchange        |
| GS1 GDSN          | Product data exchange               |
| Schema.org        | External commercial metadata        |

These are proposed interoperability targets.

Catalogue shall not duplicate authoritative classification datasets, universal measurement libraries or exchange-format codecs.

Standards versions, licensing conditions and actual conformance must be verified before implementation.

### PART XXXVII — Machine-readable contracts

### 80\. Contract structure

```text
contracts/
├── definitions/
│   ├── catalogue.schema.json
│   ├── product.schema.json
│   ├── service.schema.json
│   ├── offering.schema.json
│   ├── variant.schema.json
│   ├── category.schema.json
│   ├── attribute.schema.json
│   ├── specification.schema.json
│   ├── identifier.schema.json
│   └── measurement.schema.json
│
├── pricing/
│   ├── price.schema.json
│   ├── price-list.schema.json
│   ├── price-context.schema.json
│   ├── pricing-model.schema.json
│   ├── price-quote.schema.json
│   ├── price-resolution.schema.json
│   └── price-snapshot.schema.json
│
├── commercial/
│   ├── commercial-terms.schema.json
│   ├── bundle.schema.json
│   ├── availability.schema.json
│   ├── sourcing.schema.json
│   ├── packaging.schema.json
│   ├── warranty.schema.json
│   ├── relationship.schema.json
│   ├── market.schema.json
│   └── channel.schema.json
│
├── operations/
│   ├── command.schema.json
│   ├── query.schema.json
│   ├── publication.schema.json
│   ├── import-manifest.schema.json
│   ├── export-manifest.schema.json
│   ├── bulk-operation.schema.json
│   └── operation-receipt.schema.json
│
└── history/
    ├── revision.schema.json
    ├── snapshot.schema.json
    ├── provenance.schema.json
    └── migration-receipt.schema.json
```

Each contract shall specify identity, scope, version, required fields, validation, ownership, invariants and compatibility rules.

Canonical Rust types and published schemas shall remain traceable to the same semantic authority.

### 81\. Formal specifications

```text
specifications/
├── identity/
│   ├── canonical-identity.md
│   └── identifier-namespaces.md
├── pricing/
│   ├── applicability.md
│   ├── precedence.md
│   ├── formula-semantics.md
│   ├── rounding-boundaries.md
│   └── resolution-outcomes.md
├── lifecycle/
│   ├── state-machine.md
│   ├── publication.md
│   └── retirement.md
├── consistency/
│   ├── concurrency.md
│   ├── idempotency.md
│   ├── temporal-history.md
│   └── snapshot-consistency.md
├── interoperability/
│   ├── external-identity.md
│   ├── exchange-semantics.md
│   └── provenance.md
└── recovery/
    ├── interrupted-operations.md
    └── uncertain-outcomes.md
```

### PART XXXVIII — Canonical data model

### 82\. Entity relationships

Simplified conceptual relationships. Catalogue membership and composite offerings may reference multiple canonical definitions.

### 83\. Minimum canonical entity requirements

| Entity     | Required semantic information                                   |
| ---------- | --------------------------------------------------------------- |
| Catalogue  | Identity, scope, membership, revision, lifecycle                |
| Product    | Identity, characteristics, attributes, specifications, revision |
| Service    | Identity, deliverable, conditions, specifications, revision     |
| Offering   | Identity, referenced items, commercial terms, revision          |
| Variant    | Identity, parent definition, selected dimensions                |
| Price      | Amount or price state, currency, model, applicability, revision |
| Price list | Scope, entries, precedence, effective period                    |
| Identifier | Scheme, namespace, value, assigned entity                       |
| Snapshot   | Source revisions, resolved facts, time, provenance              |
| Receipt    | Operation identity, scope, outcome, commitment evidence         |

### 84\. Operation receipt semantics

Every durable mutation shall return an authoritative receipt or an explicit failure outcome.

Candidate receipt information includes:

```text
operation_id
operation_type
book_reference
organisation_reference
authenticated_actor_reference
target_reference
expected_revision
resulting_revision
request_fingerprint
outcome
effective_time
recorded_time
commitment_reference
evidence_reference
pending_obligations
reconciliation_reference
```

Exact field types must be reconciled with existing Common, Database and Security contracts.

### PART XXXIX — Normative Catalogue contract

### 85\. Mandatory invariants

The following shall form the basis of `CATALOGUE-CONTRACT.md`.

| Requirement ID | Mandatory invariant                                                     |
| -------------- | ----------------------------------------------------------------------- |
| CAT-INV-001    | Every item has a stable canonical identity.                             |
| CAT-INV-002    | Every operation belongs to an authorised scope.                         |
| CAT-INV-003    | Published historical versions preserve their meaning.                   |
| CAT-INV-004    | Authoritative monetary arithmetic is exact.                             |
| CAT-INV-005    | Unknown prices never silently become zero.                              |
| CAT-INV-006    | Equivalent pricing contexts resolve deterministically.                  |
| CAT-INV-007    | Ambiguous prices produce explicit conflicts.                            |
| CAT-INV-008    | Invalid recursive bundle cycles are rejected.                           |
| CAT-INV-009    | Repeated operations are idempotent.                                     |
| CAT-INV-010    | Concurrent changes preserve revision integrity.                         |
| CAT-INV-011    | Cross-Book access requires authoritative permission.                    |
| CAT-INV-012    | Publication does not imply operational availability.                    |
| CAT-INV-013    | Publication does not imply regulatory certification.                    |
| CAT-INV-014    | Catalogue changes cannot rewrite historical invoices.                   |
| CAT-INV-015    | Catalogue definition changes do not themselves cause financial posting. |
| CAT-INV-016    | Offline operations never fabricate remote confirmation.                 |
| CAT-INV-017    | Confidential information cannot enter unauthorised exports.             |
| CAT-INV-018    | Derived caches are not authoritative records.                           |
| CAT-INV-019    | Resource consumption is bounded and configurable.                       |
| CAT-INV-020    | No competing financial or security engine is permitted.                 |
| CAT-INV-021    | New commercial categories ordinarily require no engine rewrite.         |
| CAT-INV-022    | Recovery preserves committed commercial history.                        |
| CAT-INV-023    | Externally sourced facts retain provenance.                             |
| CAT-INV-024    | Commercial operations have verifiable outcomes.                         |
| CAT-INV-025    | External identifiers are resolved within applicable namespaces.         |
| CAT-INV-026    | Product definitions remain separate from physical stock.                |
| CAT-INV-027    | Commercial prices remain separate from recognised revenue.              |
| CAT-INV-028    | Missing formula inputs produce explicit outcomes.                       |
| CAT-INV-029    | Unsupported currency conversion cannot fabricate a rate.                |
| CAT-INV-030    | Commercial claims remain distinguishable from verified evidence.        |
| CAT-INV-031    | Historical effective and recorded times remain distinguishable.         |
| CAT-INV-032    | Reused operation identities cannot change their request meaning.        |
| CAT-INV-033    | External publication requires appropriate confirmation.                 |
| CAT-INV-034    | Attribute schema evolution preserves historical semantics.              |
| CAT-INV-035    | Retirement cannot silently destroy required historical references.      |
| CAT-INV-036    | Recommendations cannot bypass authorisation.                            |
| CAT-INV-037    | Bulk operations disclose partial outcomes.                              |
| CAT-INV-038    | Tenant failures remain appropriately isolated.                          |
| CAT-INV-039    | Unknown availability is not confirmed availability.                     |
| CAT-INV-040    | Unsafe Rust is prohibited within the crate.                             |

### 86\. Failure semantics

Candidate Catalogue-specific error categories shall include:

```text
InvalidDefinition
InvalidAttribute
InvalidSpecification
InvalidMeasurement
InvalidCommercialCondition
InvalidLifecycleTransition
DuplicateIdentifier
IdentityConflict
RevisionConflict
IdempotencyConflict
AmbiguousPrice
MissingPrice
MissingFormulaInput
UnsupportedCurrency
UnsupportedConversion
InvalidBundleCycle
UnavailableOffering
ExpiredOffering
StaleAvailability
UnresolvedExternalReference
UnauthorisedOperation
UnsatisfiedObligation
ResourceBudgetExceeded
UnsupportedContractVersion
PartialOperation
DeferredOperation
IndeterminateOutcome
ReconciliationRequired
PersistenceFailure
```

Shared error mechanisms shall be reused where available.

Errors must not expose confidential commercial data or internal security evidence to unauthorised callers.

### PART XL — Verification architecture

### 87\. Verification subsystem

```text
src/verification/
├── mod.rs
├── definition_verification.rs
├── price_verification.rs
├── revision_verification.rs
├── snapshot_verification.rs
├── provenance_verification.rs
├── export_verification.rs
├── receipt_verification.rs
└── verification_result.rs
```

Catalogue shall support independent semantic verification of its commercial snapshots.

Cryptographic verification mechanisms shall be consumed from their authoritative providers.

### 88\. Testing structure

```text
tests/
├── conformance/
│   ├── contracts/
│   ├── invariants/
│   └── schemas/
│
├── unit/
│   ├── foundation/
│   ├── catalogues/
│   ├── products/
│   ├── services/
│   ├── offerings/
│   ├── attributes/
│   ├── specifications/
│   ├── variants/
│   ├── identifiers/
│   ├── measurement/
│   ├── pricing/
│   │   ├── definitions/
│   │   ├── models/
│   │   ├── formulas/
│   │   ├── resolution/
│   │   └── snapshots/
│   ├── bundles/
│   ├── availability/
│   ├── sourcing/
│   ├── packaging/
│   ├── relationships/
│   ├── publication/
│   ├── lifecycle/
│   └── versioning/
│
├── integration/
│   ├── accounting/
│   ├── invoicing/
│   ├── costing/
│   ├── taxation/
│   ├── inventory/
│   ├── books/
│   ├── tenancy/
│   ├── security/
│   ├── access_control/
│   ├── documents/
│   ├── runtime/
│   ├── offline_sync/
│   └── database/
│
├── scenarios/
│   ├── measured_service/
│   ├── physical_product/
│   ├── digital_offering/
│   ├── recurring_offering/
│   ├── rental_offering/
│   ├── composite_offering/
│   └── custom_definition/
│
├── security/
├── privacy/
├── concurrency/
├── idempotency/
├── offline/
├── distributed/
├── federation/
├── interoperability/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fuzz/
├── fault_injection/
├── recovery/
└── scale/
```

Scenario tests shall demonstrate industry-neutral capabilities without introducing dedicated production industry implementations.

### 89\. Mandatory acceptance tests

| Test                                       | Expected result                          |
| ------------------------------------------ | ---------------------------------------- |
| Create physical product                    | Valid canonical identity                 |
| Create transport offering                  | Valid configurable service               |
| Define new commercial category             | No core rewrite required                 |
| Generate excessive variants                | Resource-controlled processing           |
| Duplicate scoped SKU                       | Explicit conflict                        |
| Same supplier code in different namespaces | Correct separation                       |
| Amend published price                      | Historical price preserved               |
| Retire previously invoiced product         | Historical invoice remains interpretable |
| Resolve unknown price                      | Explicit unknown outcome                 |
| Resolve free offering                      | Explicit zero price                      |
| Resolve negotiated offering                | Negotiation required                     |
| Missing formula input                      | Explicit failure                         |
| Conflicting price lists                    | Deterministic resolution or conflict     |
| Recursive bundle cycle                     | Rejected                                 |
| Stale stock evidence                       | Not confirmed available                  |
| Concurrent price amendment                 | Revision conflict detected               |
| Repeated import                            | No unintended duplicates                 |
| Interrupted import                         | Recoverable or explicit partial outcome  |
| Cross-Book operation                       | Unauthorised access rejected             |
| Confidential price export                  | Disclosure policy enforced               |
| Offline publication                        | External confirmation deferred           |
| Schema evolution                           | Historical meaning preserved             |
| Worker failure during commitment           | Recoverable authoritative outcome        |
| Catalogue retirement                       | Financial records unaffected             |
| Large distributed workload                 | Verified resource-aware processing       |
| Unsafe Rust introduced                     | Build or governance check rejects it     |

### 90\. Property-based verification

Property tests shall establish, among other requirements, that:

* Equivalent valid pricing contexts produce equivalent outcomes.

* Reordering irrelevant inputs does not change price resolution.

* Idempotent replay preserves the original committed outcome.

* Valid unit conversions preserve dimensional meaning.

* Bundle resolution terminates within configured budgets.

* Historical snapshots remain stable after later amendments.

* Namespace resolution cannot incorrectly merge independent identities.

* Authorisation scope cannot be expanded by user-supplied references.

### 91\. Fault-injection verification

Failures shall be introduced before and after validation, persistence, receipt creation, event publication, checkpoint advancement and external publication.

Tests must distinguish:

```text
Not committed
Committed
Partially completed
Deferred
Indeterminate
Reconciled
```

A process crash must never be interpreted automatically as proof that an operation failed to commit.

### PART XLI — Benchmarks and fixtures

### 92\. Benchmarks

```text
benches/
├── product_creation.rs
├── service_creation.rs
├── identifier_lookup.rs
├── attribute_validation.rs
├── sparse_variant_generation.rs
├── category_traversal.rs
├── price_resolution.rs
├── price_list_resolution.rs
├── formula_evaluation.rs
├── bundle_resolution.rs
├── historical_lookup.rs
├── catalogue_search.rs
├── bulk_import.rs
├── streaming_export.rs
├── concurrent_updates.rs
├── tenant_isolation.rs
├── offline_operations.rs
├── distributed_workloads.rs
└── large_catalogue_workload.rs
```

### 93\. Fixtures

```text
fixtures/
├── valid/
│   ├── definitions/
│   ├── attributes/
│   ├── variants/
│   ├── prices/
│   ├── bundles/
│   └── snapshots/
├── invalid/
├── ambiguous/
├── historical/
├── multi_currency/
├── multilingual/
├── concurrency/
├── offline/
├── migration/
├── interoperability/
├── security/
└── scale_generators/
```

Large-scale fixtures should be generated deterministically rather than requiring enormous static files in the repository.

### 94\. Examples

```text
examples/
├── create_catalogue.rs
├── create_product.rs
├── create_service.rs
├── configure_measured_offering.rs
├── configure_variants.rs
├── resolve_price.rs
├── create_composite_offering.rs
├── historical_price_lookup.rs
├── import_catalogue.rs
├── export_catalogue.rs
└── verify_snapshot.rs
```

Examples shall use actual public contracts and must compile when included in the implementation.

### PART XLII — Complete engineering documentation

### 95\. Root documents

| Document              | Required purpose                                         |
| --------------------- | -------------------------------------------------------- |
| AGENTS.md             | Crate-specific engineering and contribution requirements |
| README.md             | Purpose, usage, boundaries and actual capability status  |
| CATALOGUE-DESIGN.md   | Comprehensive master architecture                        |
| CATALOGUE-CONTRACT.md | Normative requirements and invariants                    |
| CHANGELOG.md          | Versioned design and implementation changes              |
| Cargo.toml            | Authoritative package and dependency configuration       |

The master design shall not substitute for the normative contract.

### 96\. Specialist design documents

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── CATALOGUE_MODEL.md
├── PRODUCT_MODEL.md
├── SERVICE_MODEL.md
├── OFFERING_MODEL.md
├── ATTRIBUTE_MODEL.md
├── SPECIFICATION_MODEL.md
├── VARIANT_MODEL.md
├── IDENTIFIER_MODEL.md
├── MEASUREMENT_MODEL.md
├── CLASSIFICATION_MODEL.md
├── PRICING_MODEL.md
├── PRICE_RESOLUTION.md
├── PRICE_LIST_MODEL.md
├── FORMULA_CONTRACT.md
├── COMMERCIAL_TERMS.md
├── BUNDLE_MODEL.md
├── AVAILABILITY_MODEL.md
├── SOURCING_MODEL.md
├── PACKAGING_MODEL.md
├── TRACEABILITY_MODEL.md
├── WARRANTY_MODEL.md
├── RELATIONSHIP_MODEL.md
├── COMPATIBILITY_RULES.md
├── PUBLICATION_MODEL.md
├── LIFECYCLE_MODEL.md
├── VERSIONING_MODEL.md
├── TEMPORAL_HISTORY.md
├── MONETARY_INTEGRITY.md
├── SECURITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── LEDGER_BOUNDARIES.md
├── INVOICING_INTEGRATION.md
├── COSTING_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── TAXATION_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── WORKFLOW_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
├── CACHE_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── INTEGRATIONS_CONTRACT.md
├── OFFLINE_INTEGRATION.md
├── FEDERATION.md
├── PRIVACY.md
├── GOVERNANCE.md
├── PERSISTENCE.md
├── CONCURRENCY.md
├── IDEMPOTENCY.md
├── RECOVERY.md
├── PORTABILITY.md
├── INTEROPERABILITY.md
├── RESOURCE_MANAGEMENT.md
├── PERFORMANCE.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

These documents shall provide distinct information and cross-reference canonical requirements rather than duplicate normative definitions.

### 97\. Architecture documentation

```text
docs/architecture/
├── OVERVIEW.md
├── CONTEXT.md
├── COMPONENT_MODEL.md
├── DEPENDENCY_GRAPH.md
├── TRUST_BOUNDARIES.md
├── DOMAIN_OWNERSHIP.md
├── CANONICAL_IDENTITY.md
├── COMMERCIAL_DEFINITION_MODEL.md
├── PRICING_ARCHITECTURE.md
├── PUBLICATION_ARCHITECTURE.md
├── TEMPORAL_ARCHITECTURE.md
├── STORAGE_ARCHITECTURE.md
├── TRANSACTION_BOUNDARIES.md
├── OFFLINE_ARCHITECTURE.md
├── DISTRIBUTED_ARCHITECTURE.md
├── FEDERATION_ARCHITECTURE.md
├── SECURITY_ARCHITECTURE.md
├── RESOURCE_ARCHITECTURE.md
├── RECOVERY_ARCHITECTURE.md
└── EXTENSIBILITY_ARCHITECTURE.md
```

### 98\. Subsystem documentation

```text
docs/subsystems/
├── FOUNDATION.md
├── CONTRACTS.md
├── REGISTRY.md
├── CATALOGUES.md
├── PRODUCTS.md
├── SERVICES.md
├── OFFERINGS.md
├── CATEGORIES.md
├── CLASSIFICATION.md
├── ATTRIBUTES.md
├── SPECIFICATIONS.md
├── VARIANTS.md
├── IDENTIFIERS.md
├── MEASUREMENT.md
├── PRICING.md
├── COMMERCIAL_TERMS.md
├── BUNDLES.md
├── AVAILABILITY.md
├── SOURCING.md
├── PACKAGING.md
├── TRACEABILITY.md
├── WARRANTIES.md
├── RELATIONSHIPS.md
├── COMPATIBILITY_RULES.md
├── CHANNELS.md
├── MARKETS.md
├── LOCATIONS.md
├── LOCALISATION.md
├── MEDIA.md
├── PUBLICATION.md
├── LIFECYCLE.md
├── VERSIONING.md
├── GOVERNANCE.md
├── PRIVACY.md
├── QUALITY.md
├── SEARCH.md
├── QUERIES.md
├── STATISTICS.md
├── IMPORT.md
├── EXPORT.md
├── BULK.md
├── PERSISTENCE.md
├── CONCURRENCY.md
├── IDEMPOTENCY.md
├── OFFLINE.md
├── FEDERATION.md
├── INTEGRATION.md
├── EVENTS.md
├── RECOVERY.md
├── VERIFICATION.md
├── RESOURCES.md
├── MIGRATION.md
├── COMPATIBILITY.md
└── DIAGNOSTICS.md
```

Each subsystem document shall define its architecture, ownership, dependencies, public contracts, state models and verification requirements.

### 99\. Independent per-file documentation

The `components/` directory shall recursively mirror the implementation structure.

```text
docs/components/
├── src/
│   ├── lib.rs.md
│   ├── error.rs.md
│   ├── result.rs.md
│   │
│   ├── foundation/
│   │   ├── mod.rs.md
│   │   ├── identifiers.rs.md
│   │   ├── scope.rs.md
│   │   ├── revision.rs.md
│   │   └── provenance.rs.md
│   │
│   ├── products/
│   │   ├── mod.rs.md
│   │   ├── product_definition.rs.md
│   │   ├── product_descriptor.rs.md
│   │   └── characteristics/
│   │       ├── mod.rs.md
│   │       ├── dimensions.rs.md
│   │       └── composition.rs.md
│   │
│   └── pricing/
│       ├── mod.rs.md
│       ├── definitions/
│       │   ├── price_definition.rs.md
│       │   └── price_amount.rs.md
│       ├── models/
│       │   ├── fixed.rs.md
│       │   ├── per_unit.rs.md
│       │   └── composite.rs.md
│       └── resolution/
│           ├── candidate_selection.rs.md
│           ├── precedence.rs.md
│           └── resolution_result.rs.md
│
├── catalog/
├── contracts/
├── specifications/
├── tests/
├── benches/
└── examples/
```

The tree above illustrates the required mirroring convention. The complete implementation inventory shall have corresponding documentation, including all nested modules.

### 100\. Mandatory per-file design contract

Every implementation file shall have a design contract containing:

| Section                     | Required content                          |
| --------------------------- | ----------------------------------------- |
| 1. Identity                 | Exact path and component identifier       |
| 2. Status                   | Proposed, implemented, verified or frozen |
| 3. Purpose                  | Why the file exists                       |
| 4. Scope                    | What it covers                            |
| 5. Responsibilities         | Authoritative functions                   |
| 6. Non-responsibilities     | Explicit exclusions                       |
| 7. Dependencies             | Required authoritative components         |
| 8. Consumers                | Components using its contracts            |
| 9. Public interface         | Types, functions and semantics            |
| 10. Inputs                  | Required and optional inputs              |
| 11. Outputs                 | Successful and unsuccessful outcomes      |
| 12. Preconditions           | Requirements before execution             |
| 13. Postconditions          | Guarantees after execution                |
| 14. Invariants              | Stable requirement references             |
| 15. Algorithms              | Required processing semantics             |
| 16. State model             | Applicable states                         |
| 17. State transitions       | Permitted changes                         |
| 18. Persistence             | Storage and transaction requirements      |
| 19. Monetary integrity      | Exact arithmetic requirements             |
| 20. Atomicity               | Commitment boundaries                     |
| 21. Concurrency             | Isolation and revision requirements       |
| 22. Idempotency             | Duplicate-safe processing                 |
| 23. Determinism             | Reproducibility requirements              |
| 24. Security                | Authority and protective requirements     |
| 25. Privacy                 | Confidentiality and disclosure            |
| 26. Offline behaviour       | Local and deferred operation              |
| 27. Resource requirements   | Memory, processing and scale              |
| 28. Failure semantics       | Explicit error outcomes                   |
| 29. Recovery                | Interrupted-operation handling            |
| 30. Compatibility           | Version and migration requirements        |
| 31. Verification            | Tests and acceptance criteria             |
| 32. Freeze and traceability | Evidence required for readiness           |

A file shall not be considered D4-ready merely because a documentation file with these headings exists.

Every applicable section must contain substantive, verifiable requirements.

### 101\. Operational documentation

```text
docs/operations/
├── CATALOGUE_CREATION.md
├── PRODUCT_MANAGEMENT.md
├── SERVICE_MANAGEMENT.md
├── OFFERING_MANAGEMENT.md
├── PRICE_PUBLICATION.md
├── PRICE_AMENDMENT.md
├── BULK_OPERATIONS.md
├── IMPORT_OPERATIONS.md
├── EXPORT_OPERATIONS.md
├── OFFLINE_OPERATIONS.md
├── FEDERATED_EXCHANGE.md
├── CONFLICT_RESOLUTION.md
├── INCIDENT_HANDLING.md
├── RECOVERY_OPERATIONS.md
├── BACKUP_INTEGRATION.md
├── RESTORATION_INTEGRATION.md
├── MIGRATION_OPERATIONS.md
└── RESOURCE_CONFIGURATION.md
```

### 102\. Verification evidence

```text
docs/evidence/
├── REPOSITORY_BASELINE.md
├── OWNERSHIP_RECONCILIATION.md
├── REQUIREMENTS_TRACEABILITY.md
├── CONTRACT_VERIFICATION.md
├── INVARIANT_VERIFICATION.md
├── SECURITY_VERIFICATION.md
├── MONETARY_VERIFICATION.md
├── CONCURRENCY_VERIFICATION.md
├── IDEMPOTENCY_VERIFICATION.md
├── OFFLINE_VERIFICATION.md
├── RECOVERY_VERIFICATION.md
├── INTEROPERABILITY_VERIFICATION.md
├── PERFORMANCE_RESULTS.md
├── MIGRATION_VERIFICATION.md
├── KNOWN_LIMITATIONS.md
└── READINESS_EVIDENCE.md
```

Evidence documents must record actual verification results rather than anticipated successes.

### 103\. Requirements traceability

Repository governance and ADRs

Master Catalogue design

Normative Catalogue contract

Subsystem design

Independent per-file contract

Implementation

Tests and benchmarks

Verification evidence and commit

Readiness assessment

A requirement shall remain traceable from architectural intent through implementation and verification.

Conflicts between documents must be resolved explicitly rather than silently selecting the most convenient interpretation.

### PART XLIII — Diagnostics

### 104\. Diagnostics subsystem

```text
src/diagnostics/
├── mod.rs
├── diagnostic_context.rs
├── diagnostic_code.rs
├── validation_diagnostic.rs
├── price_resolution_diagnostic.rs
├── import_diagnostic.rs
├── publication_diagnostic.rs
├── consistency_diagnostic.rs
├── resource_diagnostic.rs
└── diagnostic_projection.rs
```

Catalogue diagnostics shall provide actionable commercial information without exposing confidential values, security credentials or restricted identities.

Runtime shall own general telemetry collection and operational monitoring.

### PART XLIV — User experience

### 105\. Illustrative Catalogue interface

The following demonstrates how the underlying Catalogue architecture could be presented inside an applicable Book.

Company Book

### Catalogue

 New item

All items

### 6

Products

### 3

Services

### 3

AllProductsServices

Passenger transportation

Transport

$1.00 / passenger

Diesel fuel

Fuel

$1.60 / litre

Professional consultation

Professional services

$25.00 / hour

Maize meal

Food

$8.00 / 10 kg bag

Vehicle hire

Rental

$500.00 / month

Laptop

Electronics

$450.00 / unit

Interactive design concept with illustrative commercial data, not a running Vimbai application.

The presentation layer owns the actual user interface.

Catalogue supplies authorised commands, queries, snapshots and commercial operation outcomes.

### PART XLV — Consolidated crate structure

### 106\. Complete proposed root and subsystem inventory

```text
rust/crates/domains/catalogue/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CATALOGUE-DESIGN.md
├── CATALOGUE-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── registry/
│   ├── catalogues/
│   ├── products/
│   ├── services/
│   ├── offerings/
│   │   ├── configuration/
│   │   ├── recurring/
│   │   ├── rental/
│   │   ├── digital/
│   │   ├── management/
│   │   └── validation/
│   ├── categories/
│   ├── classification/
│   ├── attributes/
│   ├── specifications/
│   ├── variants/
│   ├── identifiers/
│   ├── measurement/
│   │
│   ├── pricing/
│   │   ├── definitions/
│   │   ├── models/
│   │   ├── conditions/
│   │   ├── price_lists/
│   │   ├── formulas/
│   │   ├── resolution/
│   │   ├── quotations/
│   │   ├── snapshots/
│   │   ├── simulation/
│   │   └── governance/
│   │
│   ├── commercial_terms/
│   ├── bundles/
│   ├── availability/
│   ├── sourcing/
│   ├── packaging/
│   ├── traceability/
│   ├── warranties/
│   ├── relationships/
│   ├── compatibility_rules/
│   ├── channels/
│   ├── markets/
│   ├── locations/
│   ├── localisation/
│   ├── media/
│   ├── publication/
│   ├── lifecycle/
│   ├── versioning/
│   ├── governance/
│   ├── privacy/
│   ├── quality/
│   ├── search/
│   ├── queries/
│   ├── statistics/
│   ├── import/
│   ├── export/
│   ├── bulk/
│   ├── persistence/
│   ├── concurrency/
│   ├── idempotency/
│   ├── offline/
│   ├── federation/
│   │
│   ├── integration/
│   │   ├── accounting/
│   │   ├── invoicing/
│   │   ├── costing/
│   │   ├── taxation/
│   │   ├── inventory/
│   │   ├── assets/
│   │   ├── contracts/
│   │   ├── procurement/
│   │   ├── operations/
│   │   ├── identity/
│   │   ├── books/
│   │   ├── tenancy/
│   │   ├── security/
│   │   ├── access_control/
│   │   ├── documents/
│   │   ├── multimodal/
│   │   ├── intelligence/
│   │   ├── workflow/
│   │   ├── runtime/
│   │   ├── cache/
│   │   ├── events/
│   │   ├── offline_sync/
│   │   ├── external_integrations/
│   │   └── audit/
│   │
│   ├── events/
│   ├── recovery/
│   ├── verification/
│   ├── resources/
│   ├── migration/
│   ├── compatibility/
│   └── diagnostics/
│
├── catalog/
├── contracts/
├── specifications/
│
├── docs/
│   ├── architecture/
│   ├── subsystems/
│   ├── components/
│   ├── operations/
│   └── evidence/
│
├── tests/
├── benches/
├── fixtures/
└── examples/
```

This consolidated structure replaces the previous proposal's overlapping standalone model, monetary, distributed, security, sector-profile and individual binding engines.

Their legitimate Catalogue-specific responsibilities are preserved within canonical subsystems or authoritative integration contracts.

### PART XLVI — Implementation roadmap

### 107\. Dependency-first implementation sequence

| Phase | Required work                                            |
| ----- | -------------------------------------------------------- |
| 1     | Complete repository-wide discovery                       |
| 2     | Locate existing product and service representations      |
| 3     | Reconcile Invoicing and Costing ownership                |
| 4     | Reconcile applicable ADRs and governance                 |
| 5     | Establish canonical Catalogue responsibility boundaries  |
| 6     | Freeze dependency contracts                              |
| 7     | Establish canonical identities and data models           |
| 8     | Define normative invariants and operation outcomes       |
| 9     | Complete foundational per-file contracts                 |
| 10    | Implement persistence and security bindings              |
| 11    | Implement catalogue, product and service management      |
| 12    | Implement attributes, classifications and specifications |
| 13    | Implement variants and identifiers                       |
| 14    | Implement measurement bindings                           |
| 15    | Implement commercial offerings and conditions            |
| 16    | Implement canonical pricing                              |
| 17    | Implement price lists and deterministic resolution       |
| 18    | Implement temporal history and snapshots                 |
| 19    | Implement publication and lifecycle                      |
| 20    | Implement bundles, packaging and relationships           |
| 21    | Implement sourcing and availability bindings             |
| 22    | Integrate Invoicing, Costing and Accounting              |
| 23    | Integrate applicable operational domains                 |
| 24    | Implement search and commercial queries                  |
| 25    | Implement streaming import and export                    |
| 26    | Implement bulk operations                                |
| 27    | Implement offline reconciliation                         |
| 28    | Implement federated exchange bindings                    |
| 29    | Complete concurrency and idempotency verification        |
| 30    | Complete migration and compatibility verification        |
| 31    | Complete fault-injection and recovery testing            |
| 32    | Complete security and privacy verification               |
| 33    | Complete scalability benchmarks                          |
| 34    | Complete documentation and traceability                  |
| 35    | Assess readiness using repository-defined criteria       |

Implementation must not begin by generating empty modules merely to satisfy the directory tree.

Every implemented component must provide substantive behaviour.

### PART XLVII — Fundamental guarantees

### 108\. Engineering guarantees

| Guarantee             | Catalogue requirement                                     |
| --------------------- | --------------------------------------------------------- |
| Atomicity             | Commercial mutations commit within appropriate boundaries |
| Consistency           | Definitions and relationships remain valid                |
| Isolation             | Independent Books and organisations remain protected      |
| Durability            | Committed commercial records survive applicable failures  |
| Immutability          | Historical published facts retain their meaning           |
| Determinism           | Equivalent contexts produce consistent outcomes           |
| Idempotency           | Repeated operations avoid unintended duplicates           |
| Traceability          | Commercial facts retain identifiable provenance           |
| Recoverability        | Interrupted operations can be reconciled                  |
| Extensibility         | New offerings require minimal or no engine changes        |
| Monetary integrity    | Exact amounts and currencies are preserved                |
| Sovereignty           | Organisations retain control of their information         |
| Portability           | Authorised information can be independently exported      |
| Interoperability      | External systems can exchange versioned definitions       |
| Privacy               | Confidential commercial information remains protected     |
| Security              | Authoritative zero-trust controls are respected           |
| Scalability           | No arbitrary business catalogue ceiling                   |
| Resource adaptability | Processing adapts to deployment capabilities              |
| Non-duplication       | Existing authoritative owners remain intact               |
| Independence          | Catalogue remains functional without mandatory AI         |

### PART XLVIII — D4 readiness

### 109\. Readiness checklist

### Catalogue design readiness checklist

0/17

Complete repository discovery

Applicable governance and ADR reconciliation

Existing product and service functionality reconciliation

Authoritative ownership boundaries approved

Canonical dependency contracts approved

Canonical data model frozen

Normative Catalogue contract completed

Machine-readable contracts completed

Security contract integration verified

Books and tenancy integration verified

Pricing semantics formally specified

Historical and temporal semantics specified

Persistence and concurrency contracts specified

Offline and recovery semantics specified

All implementation files independently designed

Requirement-to-test traceability established

Repository-defined D4 criteria independently assessed

Manual review checklist. Checking an item records your assessment in this interface; it does not independently verify the repository or certify D4.

### 110\. Current repository assessment

| Requirement                              | Status                        |
| ---------------------------------------- | ----------------------------- |
| Current repository commit                | Verified                      |
| Requested Catalogue directory            | Verified absent               |
| Workspace membership                     | Verified absent               |
| Existing Invoicing module ownership      | Verified                      |
| Existing discount implementation         | Partially inspected           |
| Existing Costing price analysis          | Partially inspected           |
| Root governance                          | Partially inspected           |
| Revised master architecture              | Specified                     |
| Internal duplication corrections         | Incorporated                  |
| Industry-neutral configuration           | Incorporated                  |
| Normative invariant proposal             | Specified                     |
| Complete documentation inventory         | Specified                     |
| Individual per-file documents            | Not yet written independently |
| Repository-wide ownership reconciliation | Outstanding                   |
| Exact Security contract reconciliation   | Outstanding                   |
| Implementation                           | Not performed                 |
| Compilation                              | Not performed                 |
| Testing                                  | Not performed                 |
| D4 readiness certification               | Outstanding                   |

### PART XLIX — Ultimate architectural position

### 111\. Vimbai Catalogue

Transport

Agriculture

Retail

Mining

Manufacturing

Healthcare

Education

Construction

Other industries

### VIMBAI CATALOGUE

Universal commercial definition infrastructure

Products

Services

Offerings

Variants

Specifications

Commercial terms

Prices

Historical snapshots

Authoritative operational domains

Fulfilment · Inventory · Contracts · Invoicing · Costing · Payments

Accounting

Financial recognition and measurement

### Ledger Core

Authoritative financial truth

Catalogue should enable a street vendor to manage one product, a transport operator to manage thousands of commercial offerings and a multinational organisation to manage extensive distributed catalogues using the same underlying architecture.

The difference between these users should primarily be configuration, permissions, resources, applicable capabilities and deployment scale—not separate Catalogue engines.

### 112\. Final design decision and verification limitations

This revised design preserves the previous Catalogue proposal's legitimate capabilities while introducing:

* Consolidated canonical models.

* Industry-neutral declarative configuration.

* Stronger commercial pricing contracts.

* Bitemporal history.

* Configurable offerings.

* Explicit commercial conditions.

* Independent snapshot verification.

* Consolidated cross-component integrations.

* Forty normative invariants.

* Comprehensive engineering documentation requirements.

* Dependency-first implementation and verification.

I inspected the repository afresh at commit `f1c986c3db58cab7b3984a85fa336ecb95f750d6`. The Catalogue directory does not exist, and it is not registered in the current workspace.

The Repository Manager imposed output-budget restrictions on larger inspection requests. Consequently, repository-wide discovery, complete governance inspection, neighbouring component inspection and verification of the expanded local Security contract remain outstanding.

The proposed package name, new directories, contracts, standards support and scalability workloads are architectural decisions, not claims of existing implementation.

This response contains the master design, proposed normative requirements and the required documentation inventory. It does not yet constitute every independent design document in that inventory. No repository files have been modified, and no compilation or testing has been performed.

Final architectural rule: Vimbai Catalogue shall define virtually any commercial product, service or economic offering without duplicating the operational, security, accounting or ledger infrastructure that gives those offerings their authoritative meaning.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 090 implementation handoff reconciliation.** Preserve original unit allocation and prohibit replacing original credited consideration with current price. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Pin sale offer/item/unit revisions; catalogue amount does not prove layer cost or quantity. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Use pinned item/unit revisions for reservation and scans; latest price does not change accepted source terms. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Pin unit and item identifiers and conversion revisions throughout relocation. Matching names do not qualify item, site, lot or serial substitution. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Resolve count item and units under pinned catalogue aliases, independent of display labels or latest pack sizes. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Version catalog identity and unit aliases; measure exact order and receipt quantities against original unit/price revisions, not display or current values. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Catalogue identity and unit revisions support eligibility; no current price or cost may replace historical issued values. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Pin item, offer, quantity unit and pack revision at sale capture. Historical display changes or new offer rules do not mutate a prepared/accepted legacy sale or cost result. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Stable product, variant and pack revision stay discoverable through historical lookup even if labels and later pack factors change. A present-day Catalogue value cannot reprice old Invoice, alter Inventory identity or originate a cost-layer mutation. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 113 reconciliation.** Catalogue stays a proposed domain here; retain historical line identity and product/price revision without reinterpreting through current aliases. See [depth review](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md).


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [CATALOGUE-DESIGN.md](CATALOGUE-DESIGN.md) line 273. The owner-local master lists its own canonical document, and its proposed archive text distinguishes stable item identity and versioned descriptive records; historical coverage counts refer to the earlier archive rather than this preview.

Required invariant: An unchanged item identity with a revised display label shall remain the same item; two distinct item identities sharing one label shall remain distinct. No descriptive record proves availability, reservation or commercial effect.

Proposed acceptance (NotRun): Construct inert catalogue descriptors item-A revision 1 label Blue and revision 2 label Green, then item-B label Green. Expect item-A history of two revisions and two distinct current identities with the same label; no inventory or financial result is produced.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns stable product identity, units and versioned descriptors.

#### Does not own

This file does not own independent stock, settlement or ledger effects outside its declared authority.

#### Invariants

Revision 67 source evidence: Pinned source rust/crates/domains/catalogue/CATALOGUE-DESIGN.md (blob a2a01fc9ec9915dfdbeb9f2a411ba05d361d83dd): Only the Catalogue designs are present under this owner, not a Cargo package or src tree at the current pin. The master explicitly separates published, available and reserved.

Required behavior: Keep one versioned price-definition source; deterministic selection rejects ambiguous candidates rather than creating a competing price engine in Sales or POS.

Revision 61 source observation at 2187ba166dcc (blob a2a01fc9ec9915dfdbeb9f2a411ba05d361d83dd): Catalogue has a design but no implemented crate manifest at the pinned path.

Proposed qualified behavior: Product and packaging revisions qualify conversion, not actual quantity/custody, and never silently merge identities or replace stored stock measurements.

Revision 47 source observation at 2187ba166dcc (blob a2a01fc9ec9915dfdbeb9f2a411ba05d361d83dd): Catalogue directory is design-only at the pin.
Proposed protected behavior: Pin SKU, pack conversion and pricing revision; rename does not change quantity or issued invoice.

#### Integration

```text
authorized commerce evidence and original operation
   ↓
stable product identity, units and versioned descriptors
   ↓
qualified operations and accounting consumers
```

#### Scalability

No semantic limit is imposed on eligible documents, parties or stock movements. Apply explicit bounded work budgets.

#### Determinism

Freeze policy, source cut and exact ordering.

#### Resource safety

Use bounded Safe Rust; never hold store locks during external I/O.

#### Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

#### Serialization

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

#### Testing

Proposed acceptance IDs STX07, STX14, STX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OS01, OS02, OS05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

CSX01 (NotRun): Two Books use SKU A; one Book replaces its item while old invoices still point to the original. Expected: Lookup remains Book- and revision-scoped. Old invoices open against the archived identity; no collision or remapping across Books. CSX02 (NotRun): Two published effective price rules have equal priority and scope but different amounts. Expected: Return price conflict, not whichever was loaded first. Sorting changes do not change the result. CSX05 (NotRun): An offering is visible, but warehouse evidence is stale; two cashiers request the last unit. Expected: Show stale or unknown until rechecked. Exactly one reservation wins; neither visibility nor a quote is allocation.


---



### Revision 67: Recovery evidence

Pinned source rust/crates/domains/catalogue/CATALOGUE-DESIGN.md (blob a2a01fc9ec9915dfdbeb9f2a411ba05d361d83dd): Only the Catalogue designs are present under this owner, not a Cargo package or src tree at the current pin. The master explicitly separates published, available and reserved.

Proposed: Keep one versioned price-definition source; deterministic selection rejects ambiguous candidates rather than creating a competing price engine in Sales or POS.

Acceptance: CSX01 (NotRun): Two Books use SKU A; one Book replaces its item while old invoices still point to the original. Expected: Lookup remains Book- and revision-scoped. Old invoices open against the archived identity; no collision or remapping across Books. CSX02 (NotRun): Two published effective price rules have equal priority and scope but different amounts. Expected: Return price conflict, not whichever was loaded first. Sorting changes do not change the result. CSX05 (NotRun): An offering is visible, but warehouse evidence is stale; two cashiers request the last unit. Expected: Show stale or unknown until rechecked. Exactly one reservation wins; neither visibility nor a quote is allocation.

### Revision 67: Catalogue pricing and availability protocol

**Input and ownership.** A price request binds `(tenant, book, catalogue_id, offering_revision, configuration_id, quantity, unit, currency, effective_cut, recorded_cut, channel, buyer_context_reference)`. The offering revision identifies commercial terms; Inventory separately owns real stock and authoritative allocation. Use versioned Common Money/Quantity primitives and exact conversion where a versioned factor exists. Invoicing supplies the independent discount result and Taxation supplies the applicable tax reference; do not calculate either again in Catalogue.

**Resolution.** Validate scope, unit and currency; enumerate published candidates at both cuts; reject missing facts where they could change the winner; apply approved precedence. If equally ranked candidates differ semantically, return PriceConflict. Equivalent candidates with identical monetary and applicability semantics may share the result with all supporting rule identities. Require dedicated evidence for an explicit free amount. Keep float arithmetic, synthetic exchange rates and silent rounding out of the contract.

**Publication and capacity.** Visible, available and reserved are three distinct facts. Publication records the exact version and audience or puts the external channel into AwaitingConfirmation. A capacity observation names owner, revision, quantity, unit, location and freshness; it does not grant stock. The Inventory authority must confirm one reservation with original order scope, quantity and expiry before Sales can rely on it. On request timeout, resolve with the original operation ID, and never assume the unit is still available.

**Persistence and rollout.** Append offering revisions and alias histories without rewriting historic quotes or invoices. Price receipts bind selected policy and exact Money to the request digest and scope. Keep legacy identifiers and original definitions during migration; detect equal labels resolving to different records before publication. A design-only module marker does not assert the compiled crate exists.

## Rev160: Catalogue file-level implementation readiness

The pinned map contains 924 Rust paths. This overlay adds the remaining 826 colocated contracts and preserves original source and design content. [Acceptance and compatibility](CATALOGUE-ACCEPTANCE-160.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
