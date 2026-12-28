**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Logistics and Distribution Infrastructure

### LOGISTICS-DESIGN.md

| Specification                  | Definition                                                          |
| ------------------------------ | ------------------------------------------------------------------- |
| Repository                     | Benwellonedge28/Vimbai                                              |
| Target directory               | rust/crates/domains/logistics/                                      |
| Proposed package               | vimbai_service_logistics                                            |
| Architectural layer            | Business domain                                                     |
| Implementation                 | Safe Rust                                                           |
| Target design readiness        | D4                                                                  |
| Architecture                   | Modular, concurrent, deterministic and resilient                    |
| Deployment                     | Offline-first, local, self-hosted, cloud, distributed and federated |
| Operational authority          | Logistics planning, shipment coordination and fulfilment            |
| Financial commitment authority | Ledger Core                                                         |
| Scalability                    | Individuals to international logistics networks                     |
| Business limits                | No arbitrary hardcoded capacity ceilings                            |
| Design status                  | Proposed architecture                                               |

Vimbai Logistics shall become universal infrastructure for planning, coordinating, monitoring, controlling and verifying the movement, handling, distribution and delivery of goods, materials, commodities, equipment, documents and other physical resources.

It shall support everything from an individual sending a parcel to multinational organisations coordinating millions of shipments across warehouses, factories, ports, airports, railway networks, distribution centres and independent logistics providers.

Logistics shall not become another Transport, Inventory, Manufacturing, Procurement, Sales, Costing, Accounting or Ledger Core implementation.

### Part I — Repository verification

### 1\. Actual repository inspection

I accessed the Vimbai repository through the Mukandara Repository Manager and inspected all four pages of the business domains directory inventory.

The inspection is pinned to commit:

```text
dc21322e467056b1b5ea58178c823fc19519c4cd
```

[View the inspected repository](https://github.com/Benwellonedge28/Vimbai/tree/dc21322e467056b1b5ea58178c823fc19519c4cd/rust/crates/domains).

| Property                 | Verified result                   |
| ------------------------ | --------------------------------- |
| Domain directory entries | 335                               |
| domains/logistics/       | Not present                       |
| domains/transport/       | Design document present           |
| domains/inventory/       | Design document present           |
| domains/manufacturing/   | Design document present           |
| domains/procurement/     | Design document present           |
| domains/sales/           | Design document present           |
| domains/contracts/       | Design document present           |
| domains/projects/        | Design document present           |
| domains/catalogue/       | Design document present           |
| domains/costing/         | Implementation and design present |
| domains/accounting/      | Implementation and design present |
| domains/assets/          | Implementation and design present |
| domains/environmental/   | Design document present           |
| domains/compliance/      | Implementation and design present |

The previously designed Manufacturing domain is now present in the repository as `MANUFACTURING-DESIGN.md`.

The Logistics directory is absent. Consequently, this document proposes a new domain integrated with the existing repository structure rather than claiming to expand nonexistent Logistics source files.

The existence of a neighbouring design document does not establish that its proposed capabilities are already implemented.

### 2\. Existing functionality requiring reconciliation

### 2.1 Transport

The most important finding is that the existing `TRANSPORT-DESIGN.md` already describes Transport as a transportation, mobility, fleet and logistics operations domain.

Its proposed scope includes service planning, reservations, dispatch, transportation execution, delivery and reconciliation.

Introducing Logistics without narrowing these overlapping responsibilities would create architectural duplication.

I propose the following distinction:

| Logistics                                   | Transport                                          |
| ------------------------------------------- | -------------------------------------------------- |
| Plans what needs to move                    | Plans how transport resources perform the movement |
| Manages consignments and shipments          | Manages trips and journeys                         |
| Coordinates multiple carriers               | Manages carrier operations                         |
| Plans distribution networks                 | Manages transport networks                         |
| Coordinates shipment handovers              | Records transport execution                        |
| Manages shipment-level delivery obligations | Supplies transport delivery evidence               |
| Coordinates multimodal freight              | Executes individual transport legs                 |
| Manages logistics service levels            | Manages transport service performance              |

A manufacturer, retailer or humanitarian organisation may use Logistics without operating any vehicles.

A passenger transport operator may use Transport without requiring Logistics.

A courier company may use both, with Logistics coordinating consignments and Transport managing vehicles, drivers and trips.

The existing Transport design must be reconciled with this boundary before both crates are implemented.

### 2.2 Inventory

The existing `INVENTORY-DESIGN.md` establishes Inventory as the authority for physical stock, acquisition, storage, reservations, movement, consumption, transformation, returns and disposal.

Logistics shall coordinate these operations without maintaining competing stock balances.

For example, Logistics can request that 500 units be transferred from one warehouse to another. Inventory must authoritatively record the issue, goods in transit and receipt.

### 2.3 Manufacturing

The recently added `MANUFACTURING-DESIGN.md` establishes Manufacturing as the authority for production definitions, material requirements, production execution, quality and production traceability.

Logistics shall coordinate inbound materials, production supply, inter-factory shipments and outbound finished goods without duplicating manufacturing operations.

### 2.4 Sales and Procurement

Sales owns customer orders and commercial fulfilment obligations.

Procurement owns purchasing and supplier fulfilment obligations.

Logistics owns the physical shipment coordination necessary to satisfy those obligations.

A delivered shipment must not automatically mean that a sales order has been financially settled or that a supplier invoice has been approved.

### 2.5 Existing trade finance implementation

I inspected the opening portion of:

```text
rust/crates/domains/finance/src/trade_finance.rs
```

It already handles trade finance instruments, including letters of credit, documentary collections, bank guarantees, advance payments and factoring.

It also identifies documents such as commercial invoices, bills of lading, certificates of origin and packing lists.

Existing limitations visible in the inspected source include:

* Fixed instrument fee rates.

* Fixed monetary risk thresholds.

* A fixed document requirement list.

* Invalid stored monetary amounts potentially becoming zero.

* Fee estimates rounded to two decimal places.

These must be addressed within the appropriate financial authority.

Logistics shall supply shipment and documentary evidence to Finance, but must not implement another trade finance system.

### 2.6 Existing stock adjustment implementation

I inspected the opening portion of:

```text
rust/crates/domains/accounting/src/stock_adjustments.rs
```

This already provides financial stock adjustment functionality and checks accounting periods.

Logistics shall provide evidence of damaged, missing, spoiled or otherwise affected goods. Inventory and Accounting must determine the corresponding stock and financial treatment.

Logistics must not directly post a loss journal.

### 2.7 Existing Costing implementation

The inspected `costing/src/job_costing.rs` already manages job costs using `vimbai_common::Money` and delegates settlement arithmetic to the calculation infrastructure.

Logistics shall reuse this authority for freight costs, handling costs, shipment profitability and logistics cost allocation.

The existing fixed 500-record job retrieval and lossy margin conversion require reconciliation within Costing.

### Part II — Vision and scope

### 3\. Universal logistics infrastructure

Logistics shall support the complete movement and distribution lifecycle.

Demand and fulfilment requirements

Logistics network and shipment planning

Consolidation and carrier coordination

Warehouse preparation and dispatch

Transportation and custody handovers

Tracking and exception management

Delivery and recipient acceptance

Cost and financial reconciliation

Returns and reverse logistics

### 4\. Supported logistics environments

| Category                 | Examples                                        |
| ------------------------ | ----------------------------------------------- |
| Personal logistics       | Parcels, household relocation                   |
| Household logistics      | Shopping collection and deliveries              |
| Informal commerce        | Market goods and local distribution             |
| Retail logistics         | Shop replenishment and customer deliveries      |
| Wholesale logistics      | Bulk distribution                               |
| Manufacturing logistics  | Raw materials and finished goods                |
| Agricultural logistics   | Produce, livestock and agricultural inputs      |
| Mining logistics         | Minerals, equipment and bulk commodities        |
| Construction logistics   | Building materials and equipment                |
| E-commerce logistics     | Order fulfilment and returns                    |
| Courier logistics        | Documents, parcels and packages                 |
| Postal logistics         | Mail and parcel distribution                    |
| Healthcare logistics     | Medical supplies and equipment                  |
| Pharmaceutical logistics | Controlled and temperature-sensitive products   |
| Humanitarian logistics   | Emergency relief and aid distribution           |
| Government logistics     | Public supplies and infrastructure              |
| International logistics  | Cross-border freight                            |
| Maritime logistics       | Containers and bulk cargo                       |
| Aviation logistics       | Air freight                                     |
| Railway logistics        | Rail freight coordination                       |
| Project logistics        | Oversized and specialised cargo                 |
| Reverse logistics        | Returns, repairs and recycling                  |
| Third-party logistics    | Outsourced fulfilment and distribution          |
| Fourth-party logistics   | Coordination of multiple logistics providers    |
| Multimodal logistics     | Combined road, rail, air and maritime movements |

New industries shall be supported through versioned profiles and policies rather than rewriting the Logistics engine.

### 5\. Fundamental engineering requirements

Logistics shall be deterministic, independently verifiable, secure, resilient, offline-first, self-hostable, distributed, federated, concurrent, internationally adaptable and resource-aware.

It shall preserve atomic local state transitions, durable records, idempotent operations, historical reproducibility, traceability, recoverability and explicit authority boundaries.

There shall be no arbitrary hardcoded maximum number of shipments, carriers, warehouses, packages, organisations, countries or delivery destinations.

Configurable resource protection and legally required operational limits shall nevertheless be enforced.

### Part III — Architectural ownership

### 6\. Authoritative responsibilities

| Component             | Responsibility                                       |
| --------------------- | ---------------------------------------------------- |
| Logistics             | Shipment coordination and physical fulfilment        |
| Transport             | Vehicles, trips, drivers and transport execution     |
| Inventory             | Physical stock and stock movements                   |
| Catalogue             | Product and service definitions                      |
| Manufacturing         | Production execution                                 |
| Sales                 | Commercial sales and customer obligations            |
| Procurement           | Purchasing and supplier obligations                  |
| Contracts             | Contractual terms and obligations                    |
| Projects              | Project execution and administration                 |
| Costing               | Freight and logistics cost determination             |
| Accounting            | Financial recognition                                |
| Ledger Core           | Financial commitments                                |
| Ledger Services       | Ledger queries and reconciliation                    |
| Finance               | Trade finance instruments                            |
| Insurance             | Insurance coverage and claims                        |
| Assets                | Equipment and fixed asset records                    |
| Taxation              | Tax and duty treatment                               |
| Environmental         | Environmental accounting                             |
| Compliance            | Regulatory requirements                              |
| Risk                  | Enterprise risk assessment                           |
| Audit                 | Independent assurance                                |
| Workflow              | General-purpose workflows                            |
| Platform Documents    | Document management                                  |
| Platform Integrations | External connectivity                                |
| Platform Events       | Event delivery                                       |
| Runtime               | Execution and infrastructure resilience              |
| Database adapters     | Persistence and transaction isolation                |
| Common                | Shared monetary, measurement and temporal primitives |

### 7\. Logical architecture

Sales

Procurement

Manufacturing

Application orchestration

### Logistics

Shipments · Distribution · Custody · Fulfilment · Tracking

Transport

Inventory

Contracts

Costing

Finance

Compliance

Accounting

### Ledger Core

Sole financial commitment authority

This represents logical collaboration through application orchestration, not direct dependencies between sibling business domains.

### 8\. Mandatory dependency rules

I also read the complete current `docs/architecture/dependency-rules.md`.

The repository's R5 dependency rule explicitly prohibits one business domain from importing another business domain.

Logistics may depend on approved components from:

```text
common/
kernel/
calculations/
platform/
adapters/
```

Cross-domain operations involving Transport, Inventory, Sales, Procurement, Manufacturing and Accounting must be composed through Application.

The existing repository verification command shall be reused:

```bash
cargo run -p xtask -- boundaries
```

Logistics shall not introduce competing implementations of ledger validation, journal hashing, monetary validation or reversal integrity.

### 9\. Explicitly prohibited duplication

Logistics shall not implement its own financial ledger, inventory valuation engine, stock balance authority, fleet management system, vehicle routing engine, general-purpose workflow engine, procurement engine, sales engine, accounting engine, insurance engine, tax engine, database engine, authentication system, cryptographic infrastructure or distributed consensus protocol.

It shall own logistics-specific business decisions and coordinate the authoritative services responsible for their execution.

### Part IV — Comprehensive directory architecture

### 10\. Proposed complete crate structure

```text
rust/crates/domains/logistics/
├── Cargo.toml
├── README.md
├── LOGISTICS-DESIGN.md
├── LOGISTICS-CONTRACT.md
├── LOGISTICS-INVARIANTS.md
├── LOGISTICS-INTEGRATION.md
├── LOGISTICS-SECURITY.md
├── LOGISTICS-VERIFICATION.md
├── LOGISTICS-MIGRATION.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── policies/
│   ├── profiles/
│   ├── networks/
│   ├── locations/
│   ├── demand/
│   ├── logistics_orders/
│   ├── consignments/
│   ├── shipments/
│   ├── cargo/
│   ├── packaging/
│   ├── handling_units/
│   ├── containers/
│   ├── planning/
│   ├── optimisation/
│   ├── consolidation/
│   ├── distribution/
│   ├── fulfilment/
│   ├── inbound/
│   ├── outbound/
│   ├── internal/
│   ├── warehousing/
│   ├── cross_docking/
│   ├── terminals/
│   ├── carriers/
│   ├── freight_forwarding/
│   ├── bookings/
│   ├── freight_services/
│   ├── multimodal/
│   ├── dispatch/
│   ├── custody/
│   ├── tracking/
│   ├── visibility/
│   ├── delivery/
│   ├── proof_of_delivery/
│   ├── reverse_logistics/
│   ├── specialised_cargo/
│   ├── cold_chain/
│   ├── international/
│   ├── customs_coordination/
│   ├── trade_documents/
│   ├── service_levels/
│   ├── exceptions/
│   ├── damage/
│   ├── losses/
│   ├── claims_coordination/
│   ├── freight_charges/
│   ├── costing_integration/
│   ├── accounting_integration/
│   ├── environmental_integration/
│   ├── safety/
│   ├── compliance/
│   ├── risk/
│   ├── performance/
│   ├── intelligence/
│   ├── simulation/
│   ├── lifecycle/
│   ├── approvals/
│   ├── evidence/
│   ├── reconciliation/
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
│   ├── interoperability/
│   ├── migration/
│   ├── diagnostics/
│   └── verification/
│
├── config/
├── schemas/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

All Logistics directories and files in this proposal are new. Existing functionality belonging to neighbouring domains must be reused or explicitly reconciled.

The structure represents the intended mature architecture. Empty directories and placeholder implementations shall not be created merely to satisfy the directory tree.

### Part V — Logistics foundations

### 11\. Foundation

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── errors.rs
├── results.rs
├── revisions.rs
├── invariants.rs
├── quantities.rs
├── lifecycle.rs
├── effective_dates.rs
├── provenance.rs
└── validation.rs
```

Responsibilities include logistics-specific identifiers, references, validated domain types, revision semantics, lifecycle constraints and errors.

Shared monetary, temporal, measurement and identifier primitives must come from Common.

### 12\. Context

```text
src/context/
├── mod.rs
├── book.rs
├── organisation.rs
├── facility.rs
├── participant.rs
├── actor.rs
├── jurisdiction.rs
├── logistics_context.rs
├── execution_context.rs
├── authority_evidence.rs
└── validation.rs
```

Every authoritative logistics operation must have an explicit Book, organisation, actor and applicable authority context.

Client-supplied organisation identifiers shall not constitute proof of authorisation.

### 13\. Logistics policies

```text
src/policies/
├── mod.rs
├── planning_policy.rs
├── consolidation_policy.rs
├── shipment_policy.rs
├── packaging_policy.rs
├── handling_policy.rs
├── carrier_selection_policy.rs
├── dispatch_policy.rs
├── custody_policy.rs
├── delivery_policy.rs
├── returns_policy.rs
├── cold_chain_policy.rs
├── exception_policy.rs
├── approval_policy.rs
├── offline_policy.rs
├── retention_policy.rs
├── effective_policy.rs
└── validation.rs
```

Policies shall be versioned, configurable, effective-dated and independently verifiable.

Changing a policy shall not silently alter previously completed shipments.

### 14\. Logistics profiles

```text
src/profiles/
├── mod.rs
├── definition.rs
├── registry.rs
├── applicability.rs
├── compatibility.rs
├── resolution.rs
├── extensions.rs
├── distribution/
│   ├── mod.rs
│   ├── retail.rs
│   ├── wholesale.rs
│   └── direct_to_customer.rs
├── freight/
│   ├── mod.rs
│   ├── parcel.rs
│   ├── bulk.rs
│   ├── containerised.rs
│   └── project_cargo.rs
├── industrial/
│   ├── mod.rs
│   ├── manufacturing.rs
│   ├── agriculture.rs
│   └── mining.rs
├── specialised/
│   ├── mod.rs
│   ├── humanitarian.rs
│   ├── medical.rs
│   ├── perishable.rs
│   └── regulated.rs
└── outsourced/
    ├── mod.rs
    ├── third_party.rs
    └── fourth_party.rs
```

These modules shall provide generic profile composition and validation. Industry-specific rules must be represented through authorised configuration rather than hardcoded business behaviour.

### Part VI — Logistics networks

### 15\. Network management

```text
src/networks/
├── mod.rs
├── network.rs
├── topology.rs
├── nodes/
│   ├── mod.rs
│   ├── origin.rs
│   ├── destination.rs
│   ├── distribution_centre.rs
│   ├── consolidation_centre.rs
│   ├── transfer_hub.rs
│   └── terminal_reference.rs
├── connections/
│   ├── mod.rs
│   ├── service_lane.rs
│   ├── connection.rs
│   ├── transfer_relationship.rs
│   └── restrictions.rs
├── structures/
│   ├── mod.rs
│   ├── direct_distribution.rs
│   ├── hub_and_spoke.rs
│   ├── multi_echelon.rs
│   └── distributed_network.rs
├── capacity_evidence.rs
├── network_constraints.rs
├── network_revision.rs
└── validation.rs
```

Logistics networks shall describe how goods flow between operational nodes.

They must not duplicate Transport's physical route networks or Inventory's warehouse location records.

Supplier A

Supplier B

Factory

### Distribution centre

Consolidation and allocation

Retailers

Customers

Regional hubs

Illustrative multi-origin distribution network.

### 16\. Logistics locations

```text
src/locations/
├── mod.rs
├── location_reference.rs
├── address_reference.rs
├── facility_reference.rs
├── warehouse_reference.rs
├── loading_point.rs
├── unloading_point.rs
├── delivery_point.rs
├── collection_point.rs
├── service_area.rs
├── accessibility_constraints.rs
├── operating_window.rs
└── validation.rs
```

Location modules shall contain logistics-specific operating information and references to authoritative locations.

Shared geography, addresses, coordinates and jurisdiction definitions must be reused.

### Part VII — Logistics demand and orders

### 17\. Demand management

```text
src/demand/
├── mod.rs
├── demand_reference.rs
├── sales_demand.rs
├── procurement_demand.rs
├── manufacturing_demand.rs
├── inventory_transfer_demand.rs
├── project_demand.rs
├── return_demand.rs
├── humanitarian_demand.rs
├── independent_demand.rs
├── aggregation.rs
├── prioritisation.rs
├── allocation.rs
└── reconciliation.rs
```

Logistics demand may originate from other business domains or independent requests to move physical resources.

Forecasting algorithms shall remain with the appropriate analytical infrastructure.

### 18\. Logistics orders

```text
src/logistics_orders/
├── mod.rs
├── order.rs
├── order_line.rs
├── order_type.rs
├── origin.rs
├── destination.rs
├── cargo_requirements.rs
├── service_requirements.rs
├── collection_requirements.rs
├── delivery_requirements.rs
├── constraints.rs
├── approval.rs
├── release.rs
├── allocation.rs
├── amendment.rs
├── suspension.rs
├── cancellation.rs
├── completion.rs
└── validation.rs
```

A logistics order expresses an authorised requirement to move goods.

It must remain distinct from a sales order, purchase order, production order, transport booking and financial transaction.

### 19\. Consignments

```text
src/consignments/
├── mod.rs
├── consignment.rs
├── consignment_line.rs
├── consignor.rs
├── consignee.rs
├── notify_party.rs
├── cargo_reference.rs
├── origin.rs
├── destination.rs
├── service_requirements.rs
├── shipment_assignment.rs
├── split.rs
├── merge.rs
├── amendment.rs
├── cancellation.rs
├── completion.rs
└── validation.rs
```

A consignment represents an identifiable collection of goods intended for delivery under defined logistics requirements.

One consignment may be divided across several shipments. A shipment may consolidate several consignments.

These relationships must preserve quantities, identities and traceability.

### Part VIII — Shipment management

### 20\. Shipments

```text
src/shipments/
├── mod.rs
├── shipment.rs
├── shipment_line.rs
├── shipment_type.rs
├── shipment_reference.rs
├── lifecycle.rs
├── participants.rs
├── itinerary/
│   ├── mod.rs
│   ├── itinerary.rs
│   ├── leg.rs
│   ├── milestone.rs
│   ├── transfer.rs
│   └── revision.rs
├── allocation/
│   ├── mod.rs
│   ├── consignment_allocation.rs
│   ├── cargo_allocation.rs
│   ├── handling_unit_allocation.rs
│   └── capacity_reference.rs
├── preparation/
│   ├── mod.rs
│   ├── readiness.rs
│   ├── document_requirements.rs
│   ├── inspection_evidence.rs
│   └── release.rs
├── amendments/
│   ├── mod.rs
│   ├── quantity_change.rs
│   ├── destination_change.rs
│   ├── carrier_change.rs
│   └── schedule_change.rs
├── split.rs
├── merge.rs
├── cancellation.rs
├── completion.rs
├── closure.rs
└── validation.rs
```

### 21\. Shipment lifecycle

1

Requested

2

Planned

3

Approved

4

Allocated

5

Prepared

6

Dispatched

7

In transit

8

Arrived

9

Delivered

10

Reconciled

11

Closed

Alternative controlled states include held, partially dispatched, partially delivered, delayed, rejected, lost, damaged, returned, cancelled and recovery required.

Shipment status shall not be represented by one overloaded field.

The following dimensions must remain separately identifiable:

| Status dimension  | Example                     |
| ----------------- | --------------------------- |
| Planning          | Approved                    |
| Physical movement | In transit                  |
| Custody           | Carrier accepted            |
| Delivery          | Partially delivered         |
| Quality           | Inspection required         |
| Regulatory        | Customs clearance pending   |
| Inventory         | Receipt confirmed           |
| Commercial        | Customer acceptance pending |
| Financial         | Cost recognition pending    |
| Reconciliation    | Discrepancy outstanding     |

A shipment may be physically delivered while its financial processing remains incomplete.

### Part IX — Cargo and physical handling

### 22\. Cargo

```text
src/cargo/
├── mod.rs
├── cargo.rs
├── cargo_line.rs
├── product_reference.rs
├── inventory_reference.rs
├── lot_reference.rs
├── serial_reference.rs
├── commodity_reference.rs
├── classification_reference.rs
├── physical_characteristics.rs
├── weight.rs
├── volume.rs
├── dimensions.rs
├── quantity.rs
├── condition.rs
├── handling_requirements.rs
├── compatibility.rs
└── validation.rs
```

Cargo describes the physical resources involved in a shipment without creating new product or stock identities.

### 23\. Packaging

```text
src/packaging/
├── mod.rs
├── packaging_specification.rs
├── packaging_requirement.rs
├── packaging_configuration.rs
├── packaging_material_reference.rs
├── package.rs
├── package_contents.rs
├── protective_requirements.rs
├── stacking_constraints.rs
├── orientation_constraints.rs
├── labelling_requirements.rs
├── packaging_confirmation.rs
├── repackaging.rs
└── validation.rs
```

Packaging shall support cartons, bags, crates, pallets, drums, sacks, reusable packaging and specialised protective containers.

### 24\. Handling units

```text
src/handling_units/
├── mod.rs
├── handling_unit.rs
├── hierarchy.rs
├── package_reference.rs
├── pallet_reference.rs
├── container_reference.rs
├── contents.rs
├── identification.rs
├── aggregation.rs
├── disaggregation.rs
├── sealing.rs
├── inspection.rs
├── transfer.rs
└── validation.rs
```

### Shipping container

Pallet A

Pallet B

Carton 1

Carton 2

Carton 3

Carton 4

Nested handling units preserve relationships between cargo, packages, pallets and containers.

Handling units shall support arbitrary valid nesting, with cycle detection and configurable traversal resource limits.

A package must not be counted twice because it appears inside multiple levels of a hierarchy.

### 25\. Containers and reusable equipment

```text
src/containers/
├── mod.rs
├── container_reference.rs
├── container_assignment.rs
├── equipment_reference.rs
├── capacity_evidence.rs
├── container_contents.rs
├── seal_reference.rs
├── inspection_evidence.rs
├── loading_confirmation.rs
├── unloading_confirmation.rs
├── empty_container_return.rs
├── detention_evidence.rs
├── demurrage_evidence.rs
└── reconciliation.rs
```

Logistics owns shipment assignments and container contents.

Transport or Assets shall own the underlying equipment records according to their approved boundaries.

### Part X — Planning and optimisation

### 26\. Logistics planning

```text
src/planning/
├── mod.rs
├── planning_context.rs
├── planning_horizon.rs
├── shipment_planning/
│   ├── mod.rs
│   ├── shipment_plan.rs
│   ├── demand_allocation.rs
│   ├── origin_selection.rs
│   ├── destination_selection.rs
│   └── departure_requirements.rs
├── capacity_planning/
│   ├── mod.rs
│   ├── required_capacity.rs
│   ├── available_capacity.rs
│   ├── carrier_capacity.rs
│   ├── facility_capacity.rs
│   └── shortage.rs
├── service_planning/
│   ├── mod.rs
│   ├── service_level.rs
│   ├── collection_window.rs
│   ├── delivery_window.rs
│   └── transfer_window.rs
├── distribution_planning/
│   ├── mod.rs
│   ├── distribution_requirements.rs
│   ├── replenishment_requirements.rs
│   ├── regional_allocation.rs
│   └── network_assignment.rs
├── scenario.rs
├── approval.rs
├── publication.rs
├── revision.rs
└── validation.rs
```

### 27\. Logistics optimisation

```text
src/optimisation/
├── mod.rs
├── objectives/
│   ├── mod.rs
│   ├── cost.rs
│   ├── delivery_time.rs
│   ├── reliability.rs
│   ├── resource_utilisation.rs
│   └── environmental_impact.rs
├── constraints/
│   ├── mod.rs
│   ├── capacity.rs
│   ├── compatibility.rs
│   ├── time_windows.rs
│   ├── service_requirements.rs
│   └── regulatory_restrictions.rs
├── problems/
│   ├── mod.rs
│   ├── shipment_assignment.rs
│   ├── consolidation.rs
│   ├── facility_selection.rs
│   ├── carrier_selection.rs
│   └── multimodal_selection.rs
├── solver_request.rs
├── feasible_solution.rs
├── infeasibility.rs
├── solution_validation.rs
├── explanation.rs
└── comparison.rs
```

Logistics shall define shipment-level optimisation objectives and constraints.

Transport owns vehicle-level route planning. Shared calculation infrastructure owns reusable mathematical optimisation algorithms.

An optimiser's recommendation must not automatically become an authorised shipment or financial commitment.

### 28\. Consolidation

```text
src/consolidation/
├── mod.rs
├── consolidation_plan.rs
├── candidate_shipments.rs
├── compatibility.rs
├── destination_grouping.rs
├── time_window_grouping.rs
├── capacity_grouping.rs
├── mixed_cargo.rs
├── load_assignment.rs
├── partial_load.rs
├── full_load.rs
├── deconsolidation.rs
├── allocation_evidence.rs
└── validation.rs
```

### 28.1 Illustrative capacity assessment

### Shipment consolidation calculator

Available weight capacity

### 10,000 kg

Existing cargo

### 7,200 kg

Additional cargo

### 1,800 kg

Total utilisation

### 90.0%

Total cargo

### 9,000 kg

Remaining capacity

### 1,000 kg

The proposed consolidation fits the supplied weight capacity.

This illustration checks weight only. Actual load acceptance also requires volume, dimensions, load distribution, cargo compatibility and applicable safety evidence.

### Part XI — Distribution and fulfilment

### 29\. Distribution

```text
src/distribution/
├── mod.rs
├── distribution_plan.rs
├── distribution_order.rs
├── regional_distribution.rs
├── centralised_distribution.rs
├── decentralised_distribution.rs
├── direct_distribution.rs
├── multi_echelon_distribution.rs
├── replenishment_coordination.rs
├── allocation.rs
├── redistribution.rs
├── delivery_assignment.rs
└── reconciliation.rs
```

Distribution shall coordinate goods across retail stores, wholesalers, regional facilities, customers and independent organisations.

Inventory remains responsible for actual replenishment and stock movements.

### 30\. Fulfilment

```text
src/fulfilment/
├── mod.rs
├── fulfilment_requirement.rs
├── fulfilment_plan.rs
├── fulfilment_assignment.rs
├── preparation_status.rs
├── shipment_status.rs
├── delivery_status.rs
├── partial_fulfilment.rs
├── split_fulfilment.rs
├── backorder_reference.rs
├── substitution_reference.rs
├── acceptance_evidence.rs
├── completion.rs
└── reconciliation.rs
```

Logistics owns physical fulfilment coordination.

Sales and Procurement retain authority over commercial fulfilment and contractual obligations.

### 31\. Inbound logistics

```text
src/inbound/
├── mod.rs
├── inbound_requirement.rs
├── supplier_dispatch_reference.rs
├── advance_shipping_notice.rs
├── expected_arrival.rs
├── receiving_appointment.rs
├── unloading_coordination.rs
├── receiving_inspection.rs
├── receipt_request.rs
├── receipt_confirmation.rs
├── discrepancy.rs
└── reconciliation.rs
```

Inbound logistics shall coordinate incoming supplies, materials, merchandise and equipment.

### 32\. Outbound logistics

```text
src/outbound/
├── mod.rs
├── outbound_requirement.rs
├── shipment_preparation.rs
├── picking_request.rs
├── packing_confirmation.rs
├── staging.rs
├── loading_appointment.rs
├── loading_confirmation.rs
├── dispatch_readiness.rs
├── dispatch_confirmation.rs
├── customer_notification_request.rs
└── reconciliation.rs
```

### 33\. Internal logistics

```text
src/internal/
├── mod.rs
├── internal_transfer_requirement.rs
├── inter_warehouse.rs
├── inter_factory.rs
├── inter_department.rs
├── production_supply.rs
├── line_side_delivery.rs
├── internal_collection.rs
├── transfer_coordination.rs
└── reconciliation.rs
```

Internal logistics must distinguish movement within one Book from transfers between independent organisations.

Cross-organisation movement shall not imply a transfer of ownership without appropriate evidence.

### Part XII — Warehousing and logistics facilities

### 34\. Warehouse coordination

```text
src/warehousing/
├── mod.rs
├── warehouse_reference.rs
├── operating_requirements.rs
├── appointments/
│   ├── mod.rs
│   ├── receiving_appointment.rs
│   ├── dispatch_appointment.rs
│   ├── dock_assignment.rs
│   └── rescheduling.rs
├── preparation/
│   ├── mod.rs
│   ├── picking_request.rs
│   ├── picking_wave.rs
│   ├── packing_request.rs
│   ├── staging_request.rs
│   └── readiness.rs
├── handling/
│   ├── mod.rs
│   ├── loading.rs
│   ├── unloading.rs
│   ├── handling_confirmation.rs
│   └── exception.rs
├── throughput.rs
├── congestion.rs
├── service_status.rs
└── reconciliation.rs
```

Logistics owns the coordination of warehouse activities required for shipments.

Inventory must own stock locations, bin balances, put-away, reservations, picking effects, stock adjustments and physical stock records.

### 35\. Cross-docking

```text
src/cross_docking/
├── mod.rs
├── cross_dock_plan.rs
├── inbound_assignment.rs
├── outbound_assignment.rs
├── transfer_window.rs
├── sorting.rs
├── temporary_staging.rs
├── direct_transfer.rs
├── missed_connection.rs
├── transfer_evidence.rs
└── reconciliation.rs
```

Cross-docking shall support goods transferred directly from inbound to outbound operations with minimal storage.

### 36\. Terminals and yards

```text
src/terminals/
├── mod.rs
├── terminal_reference.rs
├── yard_reference.rs
├── gate_appointment.rs
├── gate_in_evidence.rs
├── gate_out_evidence.rs
├── cargo_staging.rs
├── equipment_assignment.rs
├── transfer_coordination.rs
├── dwell_time.rs
├── congestion_evidence.rs
└── reconciliation.rs
```

The domain shall coordinate cargo handling at ports, airports, rail terminals, yards and other transfer facilities without duplicating facility ownership or transport infrastructure.

### Part XIII — Carriers and freight services

### 37\. Carrier coordination

```text
src/carriers/
├── mod.rs
├── carrier_reference.rs
├── carrier_capability.rs
├── service_area.rs
├── service_availability.rs
├── qualification_evidence.rs
├── insurance_evidence.rs
├── regulatory_evidence.rs
├── selection/
│   ├── mod.rs
│   ├── candidate.rs
│   ├── eligibility.rs
│   ├── comparison.rs
│   └── selection_result.rs
├── allocation.rs
├── acceptance.rs
├── performance_reference.rs
├── suspension_reference.rs
└── validation.rs
```

Carrier identities shall be referenced from the appropriate organisation and counterparty authorities.

Logistics owns carrier eligibility and selection for a particular shipment.

### 38\. Freight forwarding

```text
src/freight_forwarding/
├── mod.rs
├── forwarding_instruction.rs
├── forwarding_order.rs
├── agent_reference.rs
├── principal_reference.rs
├── carrier_coordination.rs
├── consolidation_reference.rs
├── booking_reference.rs
├── transfer_coordination.rs
├── documentation_status.rs
├── delivery_coordination.rs
├── service_completion.rs
└── reconciliation.rs
```

Freight forwarding shall support independent intermediaries coordinating transport services without necessarily owning transport assets.

### 39\. Freight bookings

```text
src/bookings/
├── mod.rs
├── booking_request.rs
├── capacity_request.rs
├── carrier_offer_reference.rs
├── booking_confirmation.rs
├── transport_booking_reference.rs
├── allocation.rs
├── amendment.rs
├── cancellation.rs
├── expiry.rs
├── missed_booking.rs
└── reconciliation.rs
```

Logistics shall manage shipment booking requests and their confirmed references.

Transport retains authority over its own transport reservations and capacity commitments.

### 40\. Freight service coordination

```text
src/freight_services/
├── mod.rs
├── service_reference.rs
├── service_requirement.rs
├── service_lane.rs
├── service_schedule.rs
├── service_restrictions.rs
├── service_quote_reference.rs
├── service_contract_reference.rs
├── service_acceptance.rs
├── service_execution_evidence.rs
└── service_completion.rs
```

Catalogue shall remain authoritative for commercial service offerings and price definitions.

### Part XIV — Multimodal logistics

### 41\. Multimodal coordination

```text
src/multimodal/
├── mod.rs
├── itinerary.rs
├── leg.rs
├── connection.rs
├── mode_reference.rs
├── mode_selection.rs
├── road/
│   ├── mod.rs
│   ├── freight_requirements.rs
│   └── transport_evidence.rs
├── rail/
│   ├── mod.rs
│   ├── freight_requirements.rs
│   └── terminal_evidence.rs
├── maritime/
│   ├── mod.rs
│   ├── cargo_requirements.rs
│   └── port_evidence.rs
├── aviation/
│   ├── mod.rs
│   ├── cargo_requirements.rs
│   └── airport_evidence.rs
├── waterways/
│   ├── mod.rs
│   └── transfer_requirements.rs
├── intermodal/
│   ├── mod.rs
│   ├── container_transfer.rs
│   ├── mode_transfer.rs
│   └── connection_validation.rs
├── connection_failure.rs
├── alternative_itinerary.rs
└── reconciliation.rs
```

These modules define shipment-level requirements for each mode, not independent transportation engines.

Illustrative international shipment

Factory

Cargo prepared

Road freight

First transport leg

Export terminal

Custody transfer

Maritime freight

International transport leg

Import terminal

Clearance and handover

Final road delivery

Last transport leg

Customer

Delivery acceptance

Logistics coordinates the complete itinerary. Transport authorities execute the individual legs.

A multimodal shipment must retain its identity across mode changes, custody transfers and carrier changes.

### Part XV — Dispatch and custody

### 42\. Dispatch coordination

```text
src/dispatch/
├── mod.rs
├── dispatch_requirement.rs
├── dispatch_plan.rs
├── shipment_readiness.rs
├── cargo_readiness.rs
├── documentation_readiness.rs
├── carrier_readiness.rs
├── loading_confirmation.rs
├── transport_dispatch_reference.rs
├── departure_confirmation.rs
├── dispatch_exception.rs
└── reconciliation.rs
```

Logistics shall determine whether a shipment is ready for dispatch.

Transport shall determine whether the assigned vehicle, driver or transport service is authorised and ready to depart.

### 43\. Custody management

```text
src/custody/
├── mod.rs
├── custody_reference.rs
├── custody_state.rs
├── custodian.rs
├── transfer/
│   ├── mod.rs
│   ├── transfer_request.rs
│   ├── transfer_offer.rs
│   ├── transfer_acceptance.rs
│   ├── transfer_rejection.rs
│   └── transfer_confirmation.rs
├── evidence/
│   ├── mod.rs
│   ├── quantity_evidence.rs
│   ├── condition_evidence.rs
│   ├── seal_evidence.rs
│   ├── signature_reference.rs
│   └── timestamp_evidence.rs
├── discrepancy.rs
├── disputed_custody.rs
├── missing_custody.rs
└── reconciliation.rs
```

Custody shall describe responsibility for the physical handling of goods during logistics operations.

The following concepts must never be conflated:

| Concept               | Meaning                                  |
| --------------------- | ---------------------------------------- |
| Custody               | Who physically controls or handles goods |
| Possession            | Actual possession of goods               |
| Ownership             | Legal or beneficial ownership            |
| Risk transfer         | Contractual allocation of loss risk      |
| Inventory recognition | Whether goods are recognised as stock    |
| Financial recognition | Accounting treatment of the transaction  |

Contracts and the applicable legal authorities determine contractual rights and obligations. Inventory and Accounting determine stock and financial recognition.

A custody handover alone shall not transfer legal ownership.

### Part XVI — Tracking and visibility

### 44\. Shipment tracking

```text
src/tracking/
├── mod.rs
├── tracking_reference.rs
├── tracking_event.rs
├── tracking_source.rs
├── observations/
│   ├── mod.rs
│   ├── location_observation.rs
│   ├── arrival_observation.rs
│   ├── departure_observation.rs
│   ├── condition_observation.rs
│   └── sensor_observation.rs
├── milestones/
│   ├── mod.rs
│   ├── expected_milestone.rs
│   ├── actual_milestone.rs
│   ├── missed_milestone.rs
│   └── milestone_validation.rs
├── freshness.rs
├── source_confidence.rs
├── duplicate_detection.rs
├── chronology.rs
└── reconciliation.rs
```

Tracking shall support manual updates, barcode scans, external carrier observations and equipment-generated evidence.

Platform Integrations shall own external connectivity. Transport shall own authoritative vehicle movement information.

### 45\. Logistics visibility

```text
src/visibility/
├── mod.rs
├── shipment_visibility.rs
├── consignment_visibility.rs
├── network_visibility.rs
├── inventory_reference_visibility.rs
├── carrier_visibility.rs
├── expected_arrival.rs
├── estimated_arrival_reference.rs
├── delay_prediction_reference.rs
├── milestone_status.rs
├── data_freshness.rs
├── participant_disclosure.rs
└── validation.rs
```

Estimated arrival times must remain distinguishable from actual arrivals.

Stale or unavailable tracking information must never be presented as a verified current location.

### Part XVII — Delivery and acceptance

### 46\. Delivery management

```text
src/delivery/
├── mod.rs
├── delivery_requirement.rs
├── delivery_assignment.rs
├── delivery_window.rs
├── delivery_attempt.rs
├── arrival_confirmation.rs
├── recipient_reference.rs
├── unloading_confirmation.rs
├── quantity_confirmation.rs
├── condition_confirmation.rs
├── partial_delivery.rs
├── refused_delivery.rs
├── failed_delivery.rs
├── redelivery.rs
├── alternative_delivery.rs
├── collection_point_delivery.rs
├── acceptance.rs
└── reconciliation.rs
```

### 47\. Proof of delivery

```text
src/proof_of_delivery/
├── mod.rs
├── delivery_evidence.rs
├── recipient_confirmation.rs
├── signature_reference.rs
├── photograph_reference.rs
├── document_reference.rs
├── location_evidence.rs
├── timestamp_evidence.rs
├── quantity_evidence.rs
├── condition_evidence.rs
├── partial_acceptance.rs
├── exception_evidence.rs
├── verification.rs
└── reconciliation.rs
```

Proof of delivery may include authorised recipient confirmation, signature evidence, photographs, documents, quantities, conditions and timestamps.

Document storage and cryptographic verification must reuse existing infrastructure.

A photograph or location observation alone must not be treated as sufficient proof of delivery where the applicable policy requires additional evidence.

### Part XVIII — Reverse logistics

### 48\. Returns and reverse logistics

```text
src/reverse_logistics/
├── mod.rs
├── return_requirement.rs
├── return_authorisation_reference.rs
├── collection_request.rs
├── return_shipment.rs
├── return_destination.rs
├── return_condition.rs
├── inspection_reference.rs
├── disposition/
│   ├── mod.rs
│   ├── restocking_request.rs
│   ├── repair_request.rs
│   ├── refurbishment_request.rs
│   ├── recycling_request.rs
│   └── disposal_request.rs
├── reusable_packaging_return.rs
├── recall_coordination.rs
├── supplier_return.rs
├── customer_return.rs
├── completion.rs
└── reconciliation.rs
```

Reverse logistics shall support customer returns, supplier returns, damaged goods, recalls, repairs, reusable packaging, recycling and disposal.

It must not automatically create refunds, credit notes, inventory adjustments or financial reversals.

Those operations belong to the appropriate authorities.

### Part XIX — Specialised logistics

### 49\. Specialised cargo

```text
src/specialised_cargo/
├── mod.rs
├── requirements.rs
├── compatibility.rs
├── fragile/
│   ├── mod.rs
│   ├── handling_requirements.rs
│   └── condition_evidence.rs
├── oversized/
│   ├── mod.rs
│   ├── dimensional_constraints.rs
│   ├── equipment_requirements.rs
│   └── permit_reference.rs
├── bulk/
│   ├── mod.rs
│   ├── bulk_quantity.rs
│   ├── loading_evidence.rs
│   └── unloading_evidence.rs
├── livestock/
│   ├── mod.rs
│   ├── welfare_requirements.rs
│   └── inspection_evidence.rs
├── regulated/
│   ├── mod.rs
│   ├── classification_reference.rs
│   ├── compatibility_requirements.rs
│   ├── permit_evidence.rs
│   └── qualified_handler_evidence.rs
├── high_value/
│   ├── mod.rs
│   ├── custody_requirements.rs
│   ├── insurance_reference.rs
│   └── security_requirements.rs
└── validation.rs
```

Specialised cargo requirements shall come from approved specifications and regulatory authorities.

Logistics must not claim to certify the safety or legality of specialised cargo transportation.

### 50\. Cold-chain logistics

```text
src/cold_chain/
├── mod.rs
├── temperature_profile.rs
├── humidity_profile.rs
├── handling_requirements.rs
├── equipment_evidence.rs
├── sensor_reference.rs
├── observations/
│   ├── mod.rs
│   ├── temperature_observation.rs
│   ├── humidity_observation.rs
│   ├── exposure_duration.rs
│   └── observation_gap.rs
├── excursions/
│   ├── mod.rs
│   ├── excursion_detection.rs
│   ├── excursion_duration.rs
│   ├── affected_cargo.rs
│   └── assessment_request.rs
├── quality_hold.rs
├── quarantine_request.rs
├── release_evidence.rs
├── condition_history.rs
└── verification.rs
```

### Cold-chain monitoring example

Illustrative shipment with an approved temperature range of 2–8°C.

Approved range

Temperature excursion

Quality assessment required

An excursion triggers an assessment or hold under applicable policy. It does not automatically establish that the cargo is unusable.

Cold-chain requirements must be product-specific, effective-dated and validated.

Missing sensor observations must remain distinguishable from observations confirming acceptable conditions.

### Part XX — International logistics and customs

### 51\. International logistics

```text
src/international/
├── mod.rs
├── international_shipment.rs
├── origin_jurisdiction.rs
├── destination_jurisdiction.rs
├── transit_jurisdictions.rs
├── border_crossing.rs
├── trade_term_reference.rs
├── contractual_delivery_point.rs
├── responsibility_evidence.rs
├── export_requirements.rs
├── import_requirements.rs
├── transit_requirements.rs
├── international_transfer.rs
├── restrictions_reference.rs
└── reconciliation.rs
```

International logistics shall support multiple jurisdictions, currencies, languages, measurement systems and commercial arrangements.

Incoterms and other commercial trade terms must be versioned references supplied through the appropriate Contracts and Standards authorities.

### 52\. Customs coordination

```text
src/customs_coordination/
├── mod.rs
├── customs_reference.rs
├── declaration_reference.rs
├── commodity_classification_reference.rs
├── broker_reference.rs
├── export_clearance.rs
├── import_clearance.rs
├── transit_clearance.rs
├── bonded_cargo_reference.rs
├── inspection_evidence.rs
├── duty_reference.rs
├── restriction_evidence.rs
├── customs_hold.rs
├── release_evidence.rs
└── reconciliation.rs
```

Logistics shall coordinate customs-related shipment requirements and retain authoritative clearance evidence.

It shall not implement a second customs tariff, tax calculation, commodity classification or international trade compliance engine.

If a dedicated Trade domain is subsequently approved, customs-related authority boundaries must be reconciled with that domain.

### 53\. Trade documents

```text
src/trade_documents/
├── mod.rs
├── document_requirement.rs
├── document_reference.rs
├── document_status.rs
├── commercial_invoice_reference.rs
├── packing_list_reference.rs
├── bill_of_lading_reference.rs
├── air_waybill_reference.rs
├── consignment_note_reference.rs
├── certificate_of_origin_reference.rs
├── customs_document_reference.rs
├── insurance_certificate_reference.rs
├── inspection_certificate_reference.rs
├── delivery_document_reference.rs
├── document_presentation.rs
├── discrepancy.rs
└── verification.rs
```

Logistics shall maintain shipment-specific document requirements and relationships.

Platform Documents owns document storage and lifecycle infrastructure. Finance owns trade finance documentary conditions. Contracts owns contractual document obligations.

Electronic transport documents with legal title or negotiability effects must not be treated as ordinary attachments without applicable legal and technical verification.

### Part XXI — Service levels and exception management

### 54\. Service levels

```text
src/service_levels/
├── mod.rs
├── service_level_reference.rs
├── service_commitment.rs
├── collection_commitment.rs
├── delivery_commitment.rs
├── transit_commitment.rs
├── condition_commitment.rs
├── availability_commitment.rs
├── performance_measurement.rs
├── breach_evidence.rs
├── remedy_reference.rs
└── reconciliation.rs
```

Service-level commitments shall reference applicable contractual terms rather than independently creating enforceable obligations.

### 55\. Exceptions

```text
src/exceptions/
├── mod.rs
├── exception.rs
├── classification.rs
├── severity.rs
├── ownership.rs
├── detection/
│   ├── mod.rs
│   ├── delay.rs
│   ├── missed_collection.rs
│   ├── missed_connection.rs
│   ├── failed_delivery.rs
│   ├── missing_documents.rs
│   └── capacity_shortage.rs
├── response/
│   ├── mod.rs
│   ├── hold.rs
│   ├── escalation.rs
│   ├── replanning.rs
│   ├── alternative_carrier.rs
│   └── notification_request.rs
├── resolution.rs
├── closure.rs
└── verification.rs
```

Exceptions shall remain visible until resolved or formally accepted by an authorised actor.

### 56\. Damage management

```text
src/damage/
├── mod.rs
├── damage_record.rs
├── affected_cargo.rs
├── condition_evidence.rs
├── inspection_reference.rs
├── custody_reference.rs
├── suspected_cause.rs
├── responsibility_evidence.rs
├── quarantine_request.rs
├── disposition_request.rs
├── financial_assessment_request.rs
└── reconciliation.rs
```

### 57\. Loss management

```text
src/losses/
├── mod.rs
├── shortage_record.rs
├── missing_cargo.rs
├── suspected_theft.rs
├── quantity_discrepancy.rs
├── custody_discrepancy.rs
├── investigation_reference.rs
├── recovery_evidence.rs
├── confirmed_loss.rs
├── inventory_adjustment_request.rs
├── financial_assessment_request.rs
└── reconciliation.rs
```

Suspected loss must remain distinguishable from confirmed loss.

Logistics must not automatically write off inventory or recognise a financial expense based solely on a missing tracking event.

### 58\. Claims coordination

```text
src/claims_coordination/
├── mod.rs
├── claim_requirement.rs
├── incident_reference.rs
├── affected_shipment.rs
├── evidence_package.rs
├── insurer_reference.rs
├── carrier_claim_reference.rs
├── contract_claim_reference.rs
├── claim_status.rs
├── settlement_reference.rs
└── reconciliation.rs
```

Insurance owns insurance claims and coverage determination. Contracts owns contractual claims and remedies.

Logistics supplies the operational evidence supporting those claims.

### Part XXII — Freight charges and financial integration

### 59\. Freight charges

```text
src/freight_charges/
├── mod.rs
├── charge_reference.rs
├── charge_basis.rs
├── tariff_reference.rs
├── quotation_reference.rs
├── contracted_charge_reference.rs
├── charge_inputs/
│   ├── mod.rs
│   ├── weight_basis.rs
│   ├── volume_basis.rs
│   ├── distance_basis.rs
│   ├── shipment_basis.rs
│   ├── handling_basis.rs
│   └── time_basis.rs
├── supplementary_charges/
│   ├── mod.rs
│   ├── fuel_surcharge_reference.rs
│   ├── handling_charge_reference.rs
│   ├── storage_charge_reference.rs
│   ├── detention_reference.rs
│   ├── demurrage_reference.rs
│   └── insurance_charge_reference.rs
├── estimated_charge_reference.rs
├── actual_charge_reference.rs
├── invoice_reference.rs
├── discrepancy.rs
└── reconciliation.rs
```

Logistics shall own the operational inputs used to determine freight charges.

Catalogue and Contracts supply commercial pricing terms. Costing and approved calculation components determine applicable costs and calculations.

No universal volumetric weight divisor, freight rate, fuel surcharge or demurrage rate shall be hardcoded.

### 60\. Costing integration

```text
src/costing_integration/
├── mod.rs
├── shipment_cost_reference.rs
├── consignment_cost_reference.rs
├── logistics_cost_object.rs
├── cost_centre_reference.rs
├── freight_cost_evidence.rs
├── handling_cost_evidence.rs
├── warehousing_cost_evidence.rs
├── packaging_cost_evidence.rs
├── customs_cost_evidence.rs
├── insurance_cost_evidence.rs
├── distribution_cost_evidence.rs
├── reverse_logistics_cost_evidence.rs
├── allocation_driver_evidence.rs
├── landed_cost_request.rs
├── cost_to_serve_request.rs
├── variance_reference.rs
└── reconciliation.rs
```

Costing shall support the financial determination of:

| Cost category           | Logistics evidence                    |
| ----------------------- | ------------------------------------- |
| Freight costs           | Shipment and carrier charges          |
| Handling costs          | Loading and unloading activities      |
| Warehouse costs         | Storage and handling requirements     |
| Packaging costs         | Packaging materials and usage         |
| Landed costs            | Acquisition-related logistics charges |
| Distribution costs      | Outbound fulfilment activities        |
| Cost to serve           | Customer and shipment activity        |
| Return costs            | Reverse logistics operations          |
| Joint shipment costs    | Consolidated cargo allocation drivers |
| Logistics profitability | Revenue and cost references           |

Logistics shall not duplicate allocation, absorption, profitability or monetary calculation engines.

### 61\. Landed cost example

Consider an imported shipment of 1,000 units.

Illustrative landed cost

### $13,500.00

Purchase cost

$10,000.00

Freight

$1,500.00

Non-recoverable import duties

$1,200.00

Transit insurance

$300.00

Eligible handling costs

$500.00

Units received

### 1,000

Landed cost per unit

### $13.50

Assumes all listed costs qualify for inclusion in inventory under the applicable accounting policy. Actual eligibility is determined outside Logistics.

Recoverable taxes, abnormal losses and ordinary selling or distribution expenses must not be capitalised merely because they relate to a shipment.

### 62\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── recognition_evidence.rs
├── goods_in_transit_reference.rs
├── inventory_transfer_reference.rs
├── freight_expense_reference.rs
├── landed_cost_reference.rs
├── accrued_cost_reference.rs
├── logistics_revenue_reference.rs
├── damage_reference.rs
├── loss_reference.rs
├── insurance_recovery_reference.rs
├── adjustment_reference.rs
├── reversal_reference.rs
├── commitment_receipt.rs
├── financial_status.rs
└── reconciliation.rs
```

Logistics shall provide complete operational evidence for Accounting to determine financial recognition.

It must never independently select debit and credit accounts or create journal entries.

### 63\. Continuous financial processing

1

Logistics records an authorised shipment event

2

Inventory confirms applicable stock movements

3

Costing determines eligible costs

4

Accounting determines financial recognition

5

Ledger Core commits the financial transaction

6

Ledger Services and Reporting expose the recognised outcome

Users must be able to view recognised logistics costs, inventory in transit, accrued freight expenses and shipment-related financial outcomes continuously without waiting for month-end.

Provisional estimates must remain distinguishable from committed financial amounts.

### Part XXIII — Environmental, safety and regulatory integration

### 64\. Environmental integration

```text
src/environmental_integration/
├── mod.rs
├── shipment_activity_evidence.rs
├── distance_evidence.rs
├── cargo_weight_evidence.rs
├── transport_mode_evidence.rs
├── energy_usage_reference.rs
├── fuel_usage_reference.rs
├── packaging_usage.rs
├── packaging_recovery.rs
├── waste_evidence.rs
├── emissions_allocation_input.rs
└── environmental_report_reference.rs
```

Environmental owns emissions calculations, environmental accounting and reporting methodologies.

Logistics provides shipment-specific activity evidence, including tonne-distance measurements where applicable.

### 65\. Safety coordination

```text
src/safety/
├── mod.rs
├── cargo_safety_requirements.rs
├── handling_requirements.rs
├── loading_requirements.rs
├── compatibility_evidence.rs
├── equipment_readiness_reference.rs
├── qualified_handler_reference.rs
├── safety_inspection_reference.rs
├── safety_hold.rs
├── incident_reference.rs
└── release_validation.rs
```

Logistics shall support administrative safety controls without replacing certified transport, industrial or equipment safety systems.

### 66\. Compliance coordination

```text
src/compliance/
├── mod.rs
├── jurisdiction_reference.rs
├── requirement_reference.rs
├── carrier_qualification.rs
├── cargo_restrictions.rs
├── permit_reference.rs
├── inspection_requirements.rs
├── documentation_requirements.rs
├── retention_requirements.rs
├── regulatory_hold.rs
├── regulatory_release.rs
└── compliance_evidence.rs
```

Applicable requirements shall be effective-dated, jurisdiction-aware and sourced from approved authorities.

### 67\. Logistics risk

```text
src/risk/
├── mod.rs
├── risk_context.rs
├── disruption_signals.rs
├── carrier_risk_evidence.rs
├── cargo_risk_evidence.rs
├── custody_risk_evidence.rs
├── concentration_risk_evidence.rs
├── delivery_risk_evidence.rs
├── environmental_risk_evidence.rs
├── risk_assessment_request.rs
├── mitigation_requirement.rs
└── monitoring.rs
```

The Risk domain owns general risk models, aggregation and enterprise risk assessment.

Logistics owns operational risk signals and logistics-specific mitigation requirements.

### Part XXIV — Performance and intelligence

### 68\. Logistics performance

```text
src/performance/
├── mod.rs
├── metric_definition.rs
├── metric_evidence.rs
├── delivery/
│   ├── mod.rs
│   ├── on_time_delivery.rs
│   ├── in_full_delivery.rs
│   ├── otif.rs
│   ├── first_attempt_delivery.rs
│   └── delivery_lead_time.rs
├── utilisation/
│   ├── mod.rs
│   ├── weight_utilisation.rs
│   ├── volume_utilisation.rs
│   ├── shipment_capacity.rs
│   └── consolidation_efficiency.rs
├── facilities/
│   ├── mod.rs
│   ├── dock_turnaround.rs
│   ├── dwell_time.rs
│   ├── handling_throughput.rs
│   └── congestion.rs
├── reliability/
│   ├── mod.rs
│   ├── damage_rate.rs
│   ├── loss_rate.rs
│   ├── exception_rate.rs
│   └── return_rate.rs
├── cost_reference.rs
├── service_level_performance.rs
└── verification.rs
```

### 68.1 On-time, in-full delivery

OTIF measures the proportion of eligible orders or shipments that satisfy both their on-time and in-full delivery criteria.

### OTIF performance calculator

Eligible shipments

### 1,000

On-time and in-full shipments

### 940

Successful shipments

### 940

Shipments not meeting both criteria

### 60

Illustrative metric. Production calculations must use a documented eligibility population, reporting window and applicable service commitments.

### 69\. Logistics intelligence

```text
src/intelligence/
├── mod.rs
├── shipment_signals.rs
├── delay_signals.rs
├── shortage_signals.rs
├── capacity_signals.rs
├── consolidation_signals.rs
├── carrier_performance_signals.rs
├── delivery_failure_signals.rs
├── damage_signals.rs
├── cost_anomaly_signals.rs
├── cold_chain_signals.rs
├── recommendation_context.rs
├── recommendation_validation.rs
└── explanation.rs
```

Vimbai Logistics shall be capable of intelligent operational behaviour without requiring artificial intelligence.

It should identify consolidation opportunities, recurring delays, underutilised capacity, frequent delivery failures, abnormal freight charges, missing custody evidence and emerging network disruptions.

The general intelligence engine belongs to Platform Intelligence.

Recommendations shall be explainable and validated before execution.

### 70\. Logistics simulation

```text
src/simulation/
├── mod.rs
├── scenario.rs
├── assumptions.rs
├── network_model.rs
├── shipment_flow_model.rs
├── capacity_model.rs
├── demand_model.rs
├── carrier_model.rs
├── disruption_model.rs
├── cost_reference_model.rs
├── simulation_request.rs
├── results.rs
├── comparison.rs
└── validation.rs
```

Simulation shall support facility expansion, carrier changes, network redesign, demand increases, border delays, infrastructure disruptions and alternative distribution strategies.

Simulated results must never be recorded as actual shipments or financial commitments.

### Part XXV — Lifecycle, approvals and evidence

### 71\. Lifecycle management

```text
src/lifecycle/
├── mod.rs
├── order_lifecycle.rs
├── consignment_lifecycle.rs
├── shipment_lifecycle.rs
├── booking_lifecycle.rs
├── custody_lifecycle.rs
├── delivery_lifecycle.rs
├── return_lifecycle.rs
├── exception_lifecycle.rs
├── transition.rs
├── transition_guard.rs
├── terminal_state.rs
└── validation.rs
```

### 72\. Approvals

```text
src/approvals/
├── mod.rs
├── shipment_approval.rs
├── carrier_approval.rs
├── consolidation_approval.rs
├── dispatch_approval.rs
├── destination_change_approval.rs
├── custody_exception_approval.rs
├── quality_release_approval.rs
├── loss_confirmation_approval.rs
├── cancellation_approval.rs
├── approval_evidence.rs
└── validation.rs
```

Manufacturing, Inventory, Transport and Logistics must not independently approve the same authoritative decision.

Logistics shall define its approval requirements while reusing Workflow and Security infrastructure.

### 73\. Evidence management

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── shipment_evidence.rs
├── cargo_evidence.rs
├── handling_evidence.rs
├── dispatch_evidence.rs
├── custody_evidence.rs
├── tracking_evidence.rs
├── delivery_evidence.rs
├── regulatory_evidence.rs
├── external_evidence.rs
├── correction_evidence.rs
├── provenance.rs
├── integrity_reference.rs
└── verification.rs
```

Every authoritative logistics event shall preserve its original observation, source, actor, Book, organisation, relevant shipment, applicable policy revision, effective time, recording time, quantities, units, approval evidence and associated authority receipts.

Historical evidence must not be silently overwritten.

### 74\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── order_reconciliation.rs
├── consignment_reconciliation.rs
├── shipment_reconciliation.rs
├── quantity_reconciliation.rs
├── package_reconciliation.rs
├── custody_reconciliation.rs
├── transport_reconciliation.rs
├── inventory_reconciliation.rs
├── delivery_reconciliation.rs
├── carrier_reconciliation.rs
├── document_reconciliation.rs
├── freight_charge_reconciliation.rs
├── costing_reconciliation.rs
├── accounting_reconciliation.rs
├── return_reconciliation.rs
├── discrepancy.rs
├── resolution.rs
└── verification.rs
```

Reconciliation must establish agreement between expected quantities, dispatched quantities, custody evidence, delivered quantities, inventory receipts and financial outcomes.

A shipment shall not be represented as fully reconciled while material discrepancies remain unresolved.

### Part XXVI — Integration architecture

### 75\. Integration contracts

```text
src/integration/
├── mod.rs
├── contracts/
│   ├── mod.rs
│   ├── transport.rs
│   ├── inventory.rs
│   ├── catalogue.rs
│   ├── procurement.rs
│   ├── sales.rs
│   ├── manufacturing.rs
│   ├── projects.rs
│   ├── contracts.rs
│   ├── costing.rs
│   ├── accounting.rs
│   ├── finance.rs
│   ├── insurance.rs
│   ├── taxation.rs
│   ├── environmental.rs
│   ├── compliance.rs
│   └── workflow.rs
├── requests.rs
├── responses.rs
├── operation_reference.rs
├── authority_receipts.rs
├── failure_semantics.rs
├── compatibility.rs
└── validation.rs
```

These modules contain logistics-facing requests, requirements and evidence contracts.

They must not contain sibling domain implementations.

### 76\. Proposed Cargo manifest

```toml
[package]
name = "vimbai_service_logistics"
version.workspace = true
edition.workspace = true

[dependencies]
serde.workspace = true
serde_json.workspace = true
```

The actual Common, calculation and approved persistence dependencies shall be reconciled with the workspace manifest before implementation.

The crate root must include:

```rust
#![forbid(unsafe_code)]
```

The manifest above is illustrative and has not been compiled.

### Part XXVII — Persistence and queries

### 77\. Persistence

```text
src/persistence/
├── mod.rs
├── repositories/
│   ├── mod.rs
│   ├── logistics_orders.rs
│   ├── consignments.rs
│   ├── shipments.rs
│   ├── handling_units.rs
│   ├── logistics_plans.rs
│   ├── custody.rs
│   ├── tracking.rs
│   ├── deliveries.rs
│   ├── exceptions.rs
│   └── reconciliation.rs
├── transaction_requirements.rs
├── revision_control.rs
├── idempotency_records.rs
├── operation_state.rs
├── pagination.rs
├── snapshot_reference.rs
└── consistency.rs
```

Logistics owns the persistence semantics of its business records.

SQLite and PostgreSQL implementations belong in the existing database adapter infrastructure.

### 78\. Queries

```text
src/queries/
├── mod.rs
├── logistics_orders.rs
├── consignments.rs
├── shipments.rs
├── shipment_history.rs
├── shipment_status.rs
├── cargo_location.rs
├── custody_history.rs
├── delivery_status.rs
├── carrier_performance.rs
├── capacity.rs
├── distribution.rs
├── exceptions.rs
├── returns.rs
├── reconciliation.rs
└── pagination.rs
```

Queries shall support consistent snapshots, cursor-based pagination, streaming, filtering and authorised historical access.

No fixed record limit shall silently truncate a result and represent it as complete.

### 79\. Operational projections

```text
src/projections/
├── mod.rs
├── logistics_dashboard.rs
├── shipment_overview.rs
├── network_status.rs
├── distribution_status.rs
├── delivery_status.rs
├── carrier_status.rs
├── exception_status.rs
├── cold_chain_status.rs
├── logistics_metrics.rs
├── reconciliation_status.rs
└── rebuild.rs
```

Projections shall be reconstructable from authoritative records.

They must not become independent stock, financial or shipment authorities.

### Part XXVIII — Events

### 80\. Logistics domain events

```text
src/events/
├── mod.rs
├── definitions.rs
├── envelope_reference.rs
├── order_events.rs
├── consignment_events.rs
├── shipment_events.rs
├── consolidation_events.rs
├── booking_events.rs
├── dispatch_events.rs
├── custody_events.rs
├── tracking_events.rs
├── delivery_events.rs
├── return_events.rs
├── exception_events.rs
├── reconciliation_events.rs
├── event_version.rs
└── validation.rs
```

Proposed event names:

```text
logistics.order.created
logistics.order.approved
logistics.consignment.created
logistics.consignment.split
logistics.shipment.planned
logistics.shipment.allocated
logistics.shipment.prepared
logistics.shipment.dispatched
logistics.shipment.arrived
logistics.shipment.delivered
logistics.custody.offered
logistics.custody.accepted
logistics.custody.disputed
logistics.delivery.attempted
logistics.delivery.partially_accepted
logistics.delivery.confirmed
logistics.cargo.damaged
logistics.cargo.loss_confirmed
logistics.cold_chain.excursion_detected
logistics.exception.raised
logistics.exception.resolved
logistics.return.requested
logistics.return.completed
logistics.shipment.reconciled
logistics.shipment.closed
```

Platform Events shall own delivery infrastructure.

Logistics consumers must tolerate duplicate delivery, delayed delivery and supported out-of-order delivery without duplicating operational effects.

### Part XXIX — Offline-first logistics

### 81\. Offline operations

```text
src/offline/
├── mod.rs
├── capabilities.rs
├── local_authority.rs
├── cached_shipments.rs
├── cached_instructions.rs
├── cached_documents.rs
├── delegated_authority.rs
├── offline_collection.rs
├── offline_dispatch.rs
├── offline_tracking.rs
├── offline_custody.rs
├── offline_delivery.rs
├── offline_evidence.rs
├── pending_operations.rs
├── restrictions.rs
├── expiry.rs
└── validation.rs
```

A delivery worker must be able to record authorised operations in areas without internet connectivity.

| Operation                           | Offline treatment                    |
| ----------------------------------- | ------------------------------------ |
| View shipment instructions          | Available with freshness indication  |
| Record collection                   | Permitted within authority           |
| Record cargo condition              | Permitted within authority           |
| Scan package identifiers            | Permitted                            |
| Capture delivery evidence           | Permitted                            |
| Confirm delegated custody           | Requires valid authority             |
| Change destination                  | Requires applicable approval         |
| Allocate shared stock               | Requires valid local stock authority |
| Release customs hold                | Requires authoritative clearance     |
| Confirm remote financial commitment | Requires authoritative receipt       |

A locally authoritative Book may commit permitted local operations without contacting a central server.

A delegated offline device must not claim remote authority that it does not possess.

### 82\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── change_evidence.rs
├── operation_exchange.rs
├── shipment_revision_exchange.rs
├── custody_exchange.rs
├── delivery_exchange.rs
├── dependency_tracking.rs
├── conflict_classification.rs
├── conflict_resolution.rs
├── duplicate_confirmation.rs
├── stale_instruction.rs
├── reconciliation.rs
└── verification.rs
```

The existing offline synchronisation infrastructure shall handle replication and transport.

Logistics shall define domain-specific conflict semantics.

Last-write-wins must not resolve conflicting custody transfers, delivery confirmations, shipment quantities or approved destination changes.

### Part XXX — Concurrency, distribution and federation

### 83\. Concurrency

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── operation_preconditions.rs
├── shipment_claims.rs
├── handling_unit_claims.rs
├── custody_claims.rs
├── allocation_claims.rs
├── duplicate_dispatch.rs
├── concurrent_delivery.rs
├── conflict_detection.rs
└── validation.rs
```

Concurrency guarantees shall prevent duplicate dispatch, conflicting cargo allocations, duplicate delivery confirmation, incompatible custody transitions and lost updates.

Database and Runtime authorities provide transaction isolation and execution primitives.

### 84\. Distributed logistics

```text
src/distributed/
├── mod.rs
├── network_partition.rs
├── facility_partition.rs
├── shipment_partition.rs
├── authority_assignment.rs
├── remote_operation.rs
├── cross_facility_coordination.rs
├── coordination_state.rs
├── partial_failure.rs
├── dependency_status.rs
└── reconciliation.rs
```

Logistics shall support independently operating facilities and regional networks.

A failure at one warehouse, terminal or organisation must not bring down unrelated logistics operations.

Dependent operations may wait for authoritative evidence, while independent operations continue.

### 85\. Federated logistics

```text
src/federation/
├── mod.rs
├── participant_reference.rs
├── federation_agreement_reference.rs
├── delegated_operation.rs
├── external_authority.rs
├── shared_shipment_reference.rs
├── shared_custody_evidence.rs
├── shared_delivery_evidence.rs
├── trust_evidence.rs
├── disclosure_policy.rs
├── dispute_reference.rs
└── reconciliation.rs
```

Federated logistics shall allow independent carriers, suppliers, customers, warehouse operators and manufacturers to collaborate without surrendering their data sovereignty.

### Organisation A

Supplier · Independent Book

Authorised shipment evidence

### Organisation B

Carrier · Independent Book

### Organisation C

Warehouse · Independent Book

Delivery and custody evidence

### Organisation D

Customer · Independent Book

Each participant retains its own records, access policies, financial commitments and operational authority.

No participant shall receive unrestricted access to another organisation's internal records simply because they share a shipment.

### Part XXXI — Resilience and recovery

### 86\. Resilience

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── carrier_failure.rs
├── facility_failure.rs
├── network_disruption.rs
├── connectivity_failure.rs
├── power_interruption.rs
├── missed_connection.rs
├── incomplete_handover.rs
├── partial_delivery.rs
├── degraded_operation.rs
├── alternative_plan.rs
├── retry_eligibility.rs
├── isolation.rs
└── continuity.rs
```

Logistics shall distinguish a confirmed failure from an operation whose outcome is unknown.

Unknown outcomes must be reconciled before potentially duplicative retries.

### 87\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_dispatch.rs
├── interrupted_handover.rs
├── incomplete_delivery.rs
├── missing_inventory_receipt.rs
├── missing_transport_receipt.rs
├── missing_cost_receipt.rs
├── missing_financial_receipt.rs
├── orphaned_operation.rs
├── reconciliation_recovery.rs
├── compensation_request.rs
├── replay_validation.rs
├── projection_rebuild.rs
└── recovery_verification.rs
```

### 87.1 Example failure scenario

A warehouse receives 500 units successfully, but the network connection fails before Logistics receives confirmation.

Logistics must not repeat the inventory receipt blindly.

It shall retain the original operation identity, query the authoritative outcome when possible, reconcile the receipt and continue the remaining workflow.

Cross-authority operations shall use durable operation identities, authoritative receipts and approved compensation where necessary.

The system must not claim distributed atomicity where the underlying authorities cannot provide it.

### Part XXXII — Security and privacy

### 88\. Logistics security

```text
src/security/
├── mod.rs
├── operation_permissions.rs
├── authority_requirements.rs
├── segregation_of_duties.rs
├── shipment_access.rs
├── carrier_access.rs
├── cargo_information_access.rs
├── custody_transfer_control.rs
├── destination_change_control.rs
├── delivery_confirmation_control.rs
├── external_evidence_validation.rs
├── replay_protection_requirements.rs
├── security_evidence.rs
└── validation.rs
```

Logistics shall define its business-specific security requirements.

The existing Security, Identity, RBAC and ABAC authorities shall supply actual authorisation decisions.

High-impact operations such as changing a delivery destination, releasing a regulatory hold or confirming a cargo loss shall require applicable authority evidence.

### 89\. Privacy

```text
src/privacy/
├── mod.rs
├── classification_reference.rs
├── customer_information.rs
├── recipient_information.rs
├── worker_information.rs
├── location_privacy.rs
├── shipment_confidentiality.rs
├── selective_disclosure.rs
├── retention_reference.rs
├── redaction_requirements.rs
└── export_validation.rs
```

Logistics shall support data minimisation, selective disclosure, protected shipment information and configurable retention.

Continuous tracking of individuals shall not be mandatory for ordinary logistics operation.

### Part XXXIII — Interoperability and global support

### 90\. Interoperability

```text
src/interoperability/
├── mod.rs
├── shipment_mapping.rs
├── consignment_mapping.rs
├── cargo_mapping.rs
├── package_mapping.rs
├── handling_unit_mapping.rs
├── carrier_mapping.rs
├── tracking_mapping.rs
├── delivery_mapping.rs
├── document_mapping.rs
├── unit_mapping.rs
├── compatibility.rs
└── validation.rs
```

Potential interoperability standards include:

| Standard or format | Application                                   |
| ------------------ | --------------------------------------------- |
| GS1                | Product and logistics identifiers             |
| SSCC               | Serial shipping container identification      |
| EPCIS              | Supply chain event exchange                   |
| UN/LOCODE          | Trade and transport location references       |
| UN/EDIFACT         | Electronic commercial and transport documents |
| ANSI X12           | Electronic business document exchange         |
| UBL                | Structured commercial documents               |
| DCSA standards     | Container shipping information exchange       |
| IATA ONE Record    | Air cargo data exchange                       |
| WCO Data Model     | Customs information exchange                  |
| CSV                | Tabular logistics data                        |
| JSON and XML       | Structured data exchange                      |
| OpenAPI            | Published service contracts                   |

These are proposed interoperability targets, not claims of existing support.

Platform Integrations owns external protocol implementations and connectivity.

### 91\. Internationalisation

Logistics shall support all applicable languages, writing systems, currencies, time zones, working calendars, measurement systems, jurisdictions and commercial practices.

It must not assume a particular postal addressing system, road network, transport mode, working week, internet availability or electricity supply.

The relevant Common components shall provide shared definitions.

### 92\. Migration

```text
src/migration/
├── mod.rs
├── source_mapping.rs
├── network_mapping.rs
├── location_mapping.rs
├── carrier_mapping.rs
├── shipment_mapping.rs
├── consignment_mapping.rs
├── cargo_mapping.rs
├── tracking_history_mapping.rs
├── custody_history_mapping.rs
├── delivery_history_mapping.rs
├── open_shipment_mapping.rs
├── validation.rs
└── reconciliation.rs
```

Migration shall support existing logistics systems, spreadsheets, paper delivery books, scanned consignment notes and external carrier records.

Multimodal handles extraction. Data handles migration pipelines. Logistics validates logistics-specific records.

Open shipments and goods in transit must be reconciled with Inventory and Accounting.

### Part XXXIV — Diagnostics and independent verification

### 93\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── health.rs
├── network_health.rs
├── shipment_health.rs
├── carrier_health.rs
├── tracking_health.rs
├── delivery_health.rs
├── integration_health.rs
├── reconciliation_health.rs
├── resource_usage.rs
└── diagnostic_report.rs
```

### 94\. Verification

```text
src/verification/
├── mod.rs
├── invariant_verification.rs
├── network_verification.rs
├── shipment_verification.rs
├── consignment_verification.rs
├── quantity_verification.rs
├── handling_unit_verification.rs
├── custody_verification.rs
├── delivery_verification.rs
├── inventory_reference_verification.rs
├── financial_reference_verification.rs
├── recovery_verification.rs
└── independent_verification.rs
```

Independent verification shall reconstruct shipment history, validate custody relationships, reconcile quantities and confirm that referenced financial and inventory outcomes agree with authoritative evidence.

### Part XXXV — Core domain model

### 95\. Proposed primary types

```text
LogisticsContext
LogisticsNetwork
LogisticsNode
ServiceLane
LogisticsDemand
LogisticsOrder
Consignment
Shipment
ShipmentLine
ShipmentItinerary
ShipmentLeg
Cargo
Package
HandlingUnit
ContainerAssignment
LogisticsPlan
ConsolidationPlan
DistributionPlan
CarrierReference
FreightBooking
CustodyTransfer
TrackingObservation
ShipmentMilestone
DeliveryAttempt
DeliveryConfirmation
ProofOfDelivery
ReturnShipment
LogisticsException
CargoDamage
CargoLoss
LogisticsEvidence
AuthorityReceipt
ReconciliationRecord
```

### 96\. Illustrative shipment model

```rust
pub struct Shipment {
    pub id: ShipmentId,
    pub book: BookReference,
    pub organisation: OrganisationReference,
    pub consignments: Vec<ConsignmentReference>,
    pub origin: LocationReference,
    pub destination: LocationReference,
    pub itinerary: ItineraryRevisionReference,
    pub movement_status: MovementStatus,
    pub custody_status: CustodyStatus,
    pub delivery_status: DeliveryStatus,
    pub financial_status: FinancialStatus,
    pub revision: Revision,
}
```

This is a conceptual model. Its shared types and persistence requirements must be reconciled with the actual repository before implementation.

Large collections shall support paginated or streamed relationships rather than requiring every related record to be loaded into memory.

### 97\. Numerical correctness

Logistics shall distinguish physical quantities, weights, volumes, dimensions, distances, time durations, environmental observations, ratios and monetary amounts.

Monetary amounts must use the authoritative exact monetary representation.

The six-decimal financial wire convention shall not become a universal precision limit for physical measurements or internal calculations.

Missing values must not silently become zero.

### Part XXXVI — Configuration and documentation

### 98\. Configuration structure

```text
config/
├── profiles/
│   ├── personal/
│   ├── commercial/
│   ├── industrial/
│   ├── humanitarian/
│   └── international/
├── policies/
│   ├── shipments/
│   ├── consolidation/
│   ├── custody/
│   ├── delivery/
│   ├── returns/
│   └── offline/
├── requirements/
│   ├── handling/
│   ├── packaging/
│   ├── cold_chain/
│   └── specialised_cargo/
├── service_profiles/
│   ├── parcel/
│   ├── freight/
│   ├── distribution/
│   └── multimodal/
└── README.md
```

These shall be validated logistics-specific configuration resources, not another general-purpose configuration or capability distribution system.

### 99\. Schema structure

```text
schemas/
├── logistics_orders/
├── consignments/
├── shipments/
├── cargo/
├── handling_units/
├── planning/
├── custody/
├── tracking/
├── delivery/
├── exceptions/
├── configuration/
└── events/
```

Public API contracts shall remain reconciled with Vimbai's existing root contract infrastructure.

### 100\. Documentation structure

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── ownership-boundaries.md
│   ├── dependency-rules.md
│   ├── domain-model.md
│   ├── lifecycle-model.md
│   └── consistency-model.md
├── planning/
│   ├── networks.md
│   ├── shipment-planning.md
│   ├── consolidation.md
│   └── optimisation.md
├── execution/
│   ├── consignments.md
│   ├── shipments.md
│   ├── warehousing.md
│   ├── dispatch.md
│   └── delivery.md
├── specialised/
│   ├── cold-chain.md
│   ├── specialised-cargo.md
│   └── international-logistics.md
├── integration/
│   ├── transport.md
│   ├── inventory.md
│   ├── manufacturing.md
│   ├── procurement.md
│   ├── sales.md
│   ├── costing.md
│   └── accounting.md
├── operations/
│   ├── offline.md
│   ├── distributed.md
│   ├── federation.md
│   ├── resilience.md
│   └── recovery.md
├── security/
├── privacy/
├── interoperability/
├── migration/
├── testing/
├── decisions/
└── components/
    └── README.md
```

Every implemented source file shall have corresponding engineering documentation covering its purpose, authority, dependencies, inputs, outputs, invariants, security implications, failure semantics and verification requirements.

Documentation shall be checked against implementation rather than maintained as an unrelated description.

### Part XXXVII — User experience

### 101\. Logistics workspace

The Logistics interface shall adapt to the user's applicable Book, industry, operational scale and authorised capabilities.

### Logistics

Illustrative company workspace

Active shipments

### 248

Delivered today

### 126

Exceptions

### 7

On-time, in-full

### 96.8%

### Active shipment distribution

Preparing

42

In transit

168

Awaiting delivery

31

Exception

7

Shipments

Planning

Carriers

Warehousing

Tracking

Delivery

Returns

Costs

Reports

Conceptual interface with synthetic data, not an existing application screenshot.

### 102\. Simplified logistics mode

An individual sending a parcel should not need to understand enterprise logistics terminology.

The simplified workflow may contain:

* What is being sent?

* Where is it being collected?

* Where is it going?

* Who is delivering it?

* What does delivery cost?

* Has it arrived?

The same underlying logistics authorities and invariants shall support both this simplified experience and multinational logistics operations.

### 103\. Enterprise logistics control tower

Large organisations shall be able to view shipment networks, carrier performance, facility congestion, international shipments, exceptions, cargo conditions, delivery performance, logistics costs and reconciliation status.

The control tower shall be a reconstructable operational projection, not a competing source of authoritative data.

### Part XXXVIII — Testing and engineering assurance

### 104\. Test directory structure

```text
tests/
├── unit/
│   ├── networks/
│   ├── logistics_orders/
│   ├── consignments/
│   ├── shipments/
│   ├── cargo/
│   ├── consolidation/
│   ├── custody/
│   ├── tracking/
│   └── delivery/
├── property/
│   ├── quantity_conservation.rs
│   ├── handling_unit_integrity.rs
│   ├── custody_consistency.rs
│   ├── shipment_lifecycle.rs
│   ├── deterministic_planning.rs
│   └── idempotency.rs
├── integration/
│   ├── transport/
│   ├── inventory/
│   ├── manufacturing/
│   ├── procurement/
│   ├── sales/
│   ├── costing/
│   └── accounting/
├── concurrency/
├── distributed/
├── federation/
├── offline/
├── synchronisation/
├── security/
├── recovery/
├── migration/
├── compatibility/
├── performance/
└── conformance/
```

Nested test suites must be explicitly registered and executed by the test harness.

### 105\. Benchmarks

```text
benches/
├── shipment_planning.rs
├── consolidation.rs
├── network_traversal.rs
├── cargo_allocation.rs
├── handling_unit_traversal.rs
├── custody_processing.rs
├── tracking_ingestion.rs
├── concurrent_delivery.rs
├── reconciliation.rs
└── large_logistics_network.rs
```

Benchmarks shall cover resource-constrained mobile devices, local installations, self-hosted servers and distributed deployments.

Performance claims must identify the hardware, workload, data size, resource consumption and consistency guarantees under which they were measured.

### 106\. Verification evidence

```text
verification/
├── requirements-matrix.md
├── invariants-matrix.md
├── integration-matrix.md
├── security-matrix.md
├── failure-matrix.md
├── compatibility-matrix.md
├── performance-matrix.md
└── readiness-assessment.md

evidence/
├── test-results/
├── conformance/
├── benchmarks/
├── security/
├── recovery/
└── release/
```

Evidence must be reproducible, commit-specific and free of confidential operational information.

### Part XXXIX — Mandatory logistics invariants

### 107\. Core invariants

| ID      | Mandatory invariant                                                |
| ------- | ------------------------------------------------------------------ |
| LOG-001 | Every authoritative logistics record has valid Book scope.         |
| LOG-002 | Organisation isolation is enforced.                                |
| LOG-003 | Shipment identities remain stable throughout their lifecycle.      |
| LOG-004 | Consignment splitting preserves quantities.                        |
| LOG-005 | Consignment merging preserves traceability.                        |
| LOG-006 | Handling-unit hierarchies cannot contain invalid cycles.           |
| LOG-007 | Cargo cannot be counted twice through nested packaging.            |
| LOG-008 | Physical quantities have valid measurement semantics.              |
| LOG-009 | Unit conversions are dimensionally valid.                          |
| LOG-010 | Logistics planning does not create stock.                          |
| LOG-011 | Logistics planning does not create financial commitments.          |
| LOG-012 | Carrier assignments require applicable authority evidence.         |
| LOG-013 | Shipment allocations respect confirmed capacity constraints.       |
| LOG-014 | Invalid lifecycle transitions are rejected.                        |
| LOG-015 | Dispatch confirmations are idempotent.                             |
| LOG-016 | Delivery confirmations are idempotent.                             |
| LOG-017 | Duplicate events cannot duplicate business effects.                |
| LOG-018 | Custody transfers require appropriate evidence.                    |
| LOG-019 | Disputed custody remains distinguishable from confirmed custody.   |
| LOG-020 | Custody does not automatically transfer ownership.                 |
| LOG-021 | Delivery does not automatically establish financial settlement.    |
| LOG-022 | Partial delivery preserves outstanding quantities.                 |
| LOG-023 | Rejected deliveries preserve original shipment evidence.           |
| LOG-024 | Returns cannot silently erase original delivery records.           |
| LOG-025 | Unknown cargo conditions are not treated as acceptable conditions. |
| LOG-026 | Missing tracking observations are not confirmed losses.            |
| LOG-027 | Estimated arrivals remain distinguishable from actual arrivals.    |
| LOG-028 | Stale tracking information is identified.                          |
| LOG-029 | Regulatory holds require authoritative release evidence.           |
| LOG-030 | Cold-chain excursions remain historically traceable.               |
| LOG-031 | Administrative release cannot override physical safety controls.   |
| LOG-032 | Monetary amounts use authoritative exact representations.          |
| LOG-033 | Logistics does not independently value inventory.                  |
| LOG-034 | Logistics does not independently post journals.                    |
| LOG-035 | Costing remains authoritative for logistics cost determination.    |
| LOG-036 | Accounting remains authoritative for financial recognition.        |
| LOG-037 | Ledger Core remains the sole financial commitment authority.       |
| LOG-038 | Unknown financial outcomes remain distinguishable.                 |
| LOG-039 | Recovery cannot duplicate committed effects.                       |
| LOG-040 | Offline operations respect delegated authority.                    |
| LOG-041 | Synchronisation cannot silently erase shipment history.            |
| LOG-042 | Concurrent updates detect conflicting revisions.                   |
| LOG-043 | Shared cargo allocations cannot be consumed twice.                 |
| LOG-044 | Facility failures do not disable independent facilities.           |
| LOG-045 | Federated participants retain independent authority.               |
| LOG-046 | External evidence must be validated.                               |
| LOG-047 | Historical policy revisions remain reproducible.                   |
| LOG-048 | Confidential shipment information requires appropriate authority.  |
| LOG-049 | Simulated shipments cannot become actual shipments implicitly.     |
| LOG-050 | Corrections preserve original evidence references.                 |
| LOG-051 | Projections remain reconstructable.                                |
| LOG-052 | Queries cannot silently omit records.                              |
| LOG-053 | No arbitrary business capacity ceilings are hardcoded.             |
| LOG-054 | Resource protection limits are configurable.                       |
| LOG-055 | Unresolved reconciliation discrepancies remain visible.            |
| LOG-056 | Independent verification is supported.                             |
| LOG-057 | Transport remains authoritative for transport execution.           |
| LOG-058 | Inventory remains authoritative for physical stock movements.      |
| LOG-059 | Logistics does not duplicate sibling domain authorities.           |
| LOG-060 | Shipment closure requires applicable reconciliation evidence.      |

### Part XL — Implementation sequence

### 108\. Recommended implementation stages

| Stage | Deliverable                                      |
| ----- | ------------------------------------------------ |
| 1     | Repository governance reconciliation             |
| 2     | Transport and Logistics ownership reconciliation |
| 3     | Inventory and Logistics ownership reconciliation |
| 4     | Normative Logistics contract                     |
| 5     | Crate registration and foundations               |
| 6     | Book-scoped context                              |
| 7     | Policies and profile infrastructure              |
| 8     | Logistics networks and location references       |
| 9     | Logistics demand                                 |
| 10    | Logistics orders                                 |
| 11    | Consignments                                     |
| 12    | Shipments                                        |
| 13    | Cargo and physical quantities                    |
| 14    | Packaging and handling units                     |
| 15    | Basic shipment planning                          |
| 16    | Inventory integration                            |
| 17    | Transport integration                            |
| 18    | Carrier coordination                             |
| 19    | Dispatch coordination                            |
| 20    | Custody management                               |
| 21    | Delivery and proof of delivery                   |
| 22    | Costing integration                              |
| 23    | Accounting integration                           |
| 24    | End-to-end financial reconciliation              |
| 25    | Operational queries                              |
| 26    | Tracking and visibility                          |
| 27    | Consolidation                                    |
| 28    | Distribution                                     |
| 29    | Inbound logistics                                |
| 30    | Outbound logistics                               |
| 31    | Internal logistics                               |
| 32    | Warehouse coordination                           |
| 33    | Cross-docking                                    |
| 34    | Terminal coordination                            |
| 35    | Freight forwarding                               |
| 36    | Freight bookings                                 |
| 37    | Multimodal logistics                             |
| 38    | Advanced planning and optimisation               |
| 39    | Reverse logistics                                |
| 40    | Specialised cargo                                |
| 41    | Cold-chain logistics                             |
| 42    | International logistics                          |
| 43    | Customs coordination                             |
| 44    | Trade document coordination                      |
| 45    | Service-level management                         |
| 46    | Exceptions and losses                            |
| 47    | Claims coordination                              |
| 48    | Environmental integration                        |
| 49    | Logistics performance                            |
| 50    | Intelligence and simulation                      |
| 51    | Offline execution                                |
| 52    | Synchronisation verification                     |
| 53    | Concurrency verification                         |
| 54    | Distributed logistics                            |
| 55    | Federated logistics                              |
| 56    | Resilience and recovery verification             |
| 57    | Security and privacy verification                |
| 58    | Migration and interoperability                   |
| 59    | User interface integration                       |
| 60    | Cross-backend conformance                        |
| 61    | Performance and scale verification               |
| 62    | Independent readiness assessment                 |

Security, idempotency, transaction correctness and recovery must be present from the first production-capable vertical slice, not postponed until the later verification stages.

### 109\. First end-to-end vertical slice

1

Create a logistics requirement

2

Reference goods from Catalogue and Inventory

3

Create a consignment and shipment

4

Reserve and prepare the goods

5

Assign an authorised transport service

6

Confirm dispatch and custody transfer

7

Record transport execution evidence

8

Confirm delivery and recipient acceptance

9

Reconcile Inventory movements

10

Determine logistics costs through Costing

11

Recognise financial consequences through Accounting

12

Commit through Ledger Core

13

Reconcile and display the completed shipment

This vertical slice must work correctly before advanced logistics functionality is expanded.

### Part XLI — D4 readiness requirements

### 110\. Proposed acceptance gates

### Logistics readiness checklist

### 0/40

0% manually marked complete. No automated repository tests are performed by this checklist.

Repository governance reconciled

Transport ownership overlap resolved

Inventory ownership overlap resolved

Logistics authority contract approved

Safe Rust enforced

Book isolation verified

Organisation isolation verified

Logistics domain types validated

Shipment lifecycle verified

Consignment quantity conservation verified

Handling-unit integrity verified

Planning and allocation verified

Carrier authority verified

Dispatch idempotency verified

Custody integrity verified

Delivery correctness verified

Inventory integration verified

Transport integration verified

Costing integration verified

Accounting integration verified

Ledger commitment references verified

Continuous financial processing verified

Tracking freshness verified

Cold-chain evidence verified

Exact monetary handling verified

Physical quantity correctness verified

Concurrency verified

Offline authority verified

Synchronisation conflicts verified

Distributed failure isolation verified

Federated authority verified

Crash recovery verified

Security and privacy verified

SQLite conformance verified

PostgreSQL conformance verified

Migration correctness verified

Performance benchmarks completed

Per-file documentation completed

Independent verification completed

D4 assessment approved

Copy checklist

Reset

### Part XLII — Final architectural requirements

### 111\. Universal scalability

| Deployment scale          | Intended operation                        |
| ------------------------- | ----------------------------------------- |
| Individual                | Sending and receiving parcels             |
| Household                 | Collections and household deliveries      |
| Sole trader               | Local customer deliveries                 |
| Community                 | Cooperative distribution                  |
| Small company             | Inventory transfers and shipments         |
| Medium enterprise         | Multiple warehouses and carriers          |
| Large enterprise          | National distribution networks            |
| Multinational             | International multimodal logistics        |
| Government                | Public resource distribution              |
| Humanitarian organisation | Relief supply coordination                |
| Federation                | Independent global logistics participants |

Scaling shall not require rewriting the logistics business logic for every deployment size.

### 112\. Logistics capabilities

The proposed crate shall provide the logistics-specific capabilities associated with:

| System category                | Proposed Logistics capability               |
| ------------------------------ | ------------------------------------------- |
| Logistics Management System    | End-to-end shipment coordination            |
| Freight Management System      | Freight and carrier coordination            |
| Distribution Management System | Distribution planning and execution         |
| Order Fulfilment System        | Physical fulfilment coordination            |
| Shipment Management System     | Shipment lifecycle management               |
| Track and Trace System         | Shipment visibility                         |
| Logistics Control Tower        | Network-wide operational projections        |
| Reverse Logistics System       | Return movement coordination                |
| Cold-chain Management System   | Condition evidence and exception management |
| Third-party Logistics System   | Outsourced logistics coordination           |
| Fourth-party Logistics System  | Multi-provider logistics orchestration      |

Warehouse stock management remains with Inventory. Vehicle and journey management remains with Transport.

### 113\. Final authority statement

Logistics coordinates what moves, where it moves, when it moves, who handles it and whether it reaches its intended destination.

Transport executes transportation.

Inventory records physical stock and movements.

Manufacturing produces goods.

Sales and Procurement manage commercial obligations.

Contracts establishes contractual terms.

Costing determines costs.

Accounting determines financial recognition.

Ledger Core preserves financial truth.

### 114\. Repository verification status and remaining work

The repository inspection confirmed that the Logistics directory is absent and that Transport's existing design already includes overlapping logistics responsibilities.

This overlap is the most important architectural issue to resolve before implementation.

I inspected the complete domain directory inventory, the complete dependency-rules document, relevant portions of six neighbouring domain designs and three existing Rust source files. I have not exhaustively reconciled every neighbouring design section, workspace consumer or governance document.

The proposed package name, directory structure, domain contracts, event names and implementation sequence are architectural proposals rather than verified existing implementations.

The intended result is one universal, secure, concurrent, resilient, offline-first and independently verifiable logistics infrastructure capable of supporting worldwide distribution without duplicating Vimbai's existing operational and financial authorities.


## Reverse shipment custody does not rewrite outbound history

### Ownership

This file owns separate reverse shipment and scope lineage.

### Does not own

This file does not own refund, restock, insurance or assigning financial treatment.

### Invariants

Missing/damage case alone does not change custody or close shipment. Reverse receipt separately names sender, receiver, original line and accepted units; preserve original outbound and incident histories and independent inventory disposition.

### Integration

~~~text
Outbound trace and qualified reverse receipt
   ↓
Reverse shipment custody does not rewrite outbound history
   ↓
Exceptions and Inventory review
~~~

### Scalability

Page recoverable partial returns and unresolved quantities.

### Determinism

Pin both original and reverse IDs plus exact cut.

### Resource safety

No automatic refunds, credits or restock.

### Errors

ReverseLineMismatch, ReturnReceiptUnqualified, ScopeDenied.

### Serialization

Original/incident/reverse IDs and exact quantity disposition.

### Testing

**Proposed; NotRun.** Missing carton opens case only. A different carton returned with authorized receipt keeps original history and no financial effect.
