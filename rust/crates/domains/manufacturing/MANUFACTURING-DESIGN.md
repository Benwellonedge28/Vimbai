**Status:** design specification. It is not evidence that anything described here is implemented.

### Vimbai Manufacturing — Comprehensive System Design

Target directory: `rust/crates/domains/manufacturing/` Proposed package: `vimbai_service_manufacturing` Design document: `MANUFACTURING-DESIGN.md` Target readiness: D4 Implementation language: Safe Rust Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai) Inspected commit: `4398e1159cc6218183dd9ba1bc0028d0d0e0c2f7` Status: Proposed architecture, subject to implementation and verification.

### Part I — Repository assessment and architectural foundation

### 1\. Existing repository structure

I accessed the Vimbai repository through the Repository Manager and checked the requested directory.

The `rust/crates/domains/manufacturing/` directory does not currently exist at the inspected repository state. Therefore, this design establishes a new manufacturing domain while extending and integrating with Vimbai's existing financial and operational architecture.

It must not introduce a second accounting engine, ledger, inventory authority, costing engine or general-purpose runtime.

The objective is to make manufacturing a fully integrated operational domain that supports everything from an individual producing goods at home to multinational manufacturing organisations operating distributed factories.

Manufacturing must own how goods are produced, transformed, assembled, processed, inspected and completed, while the existing financial authorities remain responsible for the corresponding financial consequences.

### 2\. Verified related components

I inspected all four pages of the domains directory inventory, comprising 333 entries, and read relevant portions of existing source files and neighbouring design documents.

| Component     | Verified repository state         |
| ------------- | --------------------------------- |
| Manufacturing | Not present                       |
| Inventory     | Design document present           |
| Catalogue     | Design document present           |
| Projects      | Design document present           |
| Contracts     | Design document present           |
| Procurement   | Design document present           |
| Sales         | Design document present           |
| Environmental | Design document present           |
| Costing       | Implementation and design present |
| Assets        | Implementation and design present |
| Accounting    | Implementation and design present |
| Payroll       | Implementation and design present |
| Workflow      | Implementation and design present |
| Compliance    | Implementation and design present |
| Security      | Implementation and design present |
| Audit         | Implementation and design present |
| Analytics     | Implementation and design present |

The presence of a design document does not mean that its proposed functionality has been implemented.

### 2.1 Existing Costing implementation

The repository already contains:

```text
domains/costing/
├── Cargo.toml
├── COSTING-DESIGN.md
└── src/
    ├── lib.rs
    ├── absorption.rs
    ├── basis_apportionment.rs
    ├── cost_calculations.rs
    ├── cvp.rs
    ├── job_costing.rs
    ├── overhead_absorption.rs
    ├── price_reduction.rs
    └── statement.rs
```

The inspected `job_costing.rs` already manages job records, cost entries and running cost totals using `vimbai_common::Money`. Settlement calculations are delegated to `vimbai_cost_accounting`.

Manufacturing must therefore reuse Costing for production cost accumulation, overhead absorption, allocation and financial variance calculations.

I also identified two existing limitations relevant to Manufacturing:

* Company job retrieval uses a fixed limit of 500 records.

* Job gross margins are converted to floating-point values.

These require reconciliation within Costing rather than implementing competing calculations inside Manufacturing.

### 2.2 Existing inventory valuation implementation

The repository contains:

```text
domains/assets/src/inventory.rs
```

The inspected implementation supports FIFO, LIFO and weighted-average inventory valuation using `f64` quantities and monetary values.

Manufacturing must not reproduce this implementation. The existing valuation functionality must be reconciled with the proposed Inventory authority, exact monetary arithmetic and applicable accounting standards.

For example, LIFO must not be applied under an accounting framework that prohibits it.

### 2.3 Existing Inventory design

The Inventory design already establishes responsibility for:

* Acquisition and receipt.

* Storage and reservations.

* Stock movements.

* Transformation and consumption.

* Returns and disposal.

* Inventory reconciliation.

* Operational stock authority.

Manufacturing shall determine the production requirements and record manufacturing execution. Inventory shall remain authoritative for the actual stock consumed, produced, transferred or disposed of.

### 2.4 Existing Projects and Catalogue designs

Projects owns project, programme and portfolio administration.

Catalogue owns product, service and commercial offering definitions.

Manufacturing may produce goods for a project or manufacture products registered in Catalogue, but it must not recreate either authority.

### Part II — Vision and objectives

### 3\. Universal manufacturing infrastructure

Manufacturing shall support the complete production lifecycle:

Demand and production requirements

Product engineering and production specifications

Material and capacity planning

Production order and resource allocation

Material issue and production execution

Inspection, quality control and traceability

Finished goods and production completion

Cost reconciliation and financial recognition

Continuous reporting and improvement

The crate shall support manual, mechanised, automated and externally controlled manufacturing without requiring every manufacturer to adopt the same production methodology.

### 4\. Supported manufacturing environments

| Category                  | Examples                           |
| ------------------------- | ---------------------------------- |
| Household production      | Baking, sewing, furniture          |
| Informal manufacturing    | Brickmaking, crafts, metalworking  |
| Small businesses          | Bakeries, carpentry, tailoring     |
| Discrete manufacturing    | Vehicles, electronics, appliances  |
| Process manufacturing     | Chemicals, beverages, cement       |
| Batch manufacturing       | Food, cosmetics, pharmaceuticals   |
| Continuous manufacturing  | Refineries, paper, steel           |
| Repetitive manufacturing  | Assembly lines                     |
| Custom manufacturing      | Specialised machinery              |
| Additive manufacturing    | 3D printing                        |
| Agricultural processing   | Milling, dairy, meat processing    |
| Extractive processing     | Mineral processing and refining    |
| Contract manufacturing    | Outsourced production              |
| Remanufacturing           | Equipment rebuilding               |
| Circular manufacturing    | Recycling and material recovery    |
| Distributed manufacturing | Multiple factories and contractors |
| Hybrid manufacturing      | Combined production methodologies  |

New manufacturing industries shall be supported through versioned profiles, specifications and configuration rather than rewriting the core crate.

### 5\. Fundamental engineering requirements

Manufacturing shall be:

* Deterministic and independently verifiable.

* Offline-first and self-hostable.

* Concurrent and distributed.

* Federated across independent organisations.

* Secure by design and zero-trust compatible.

* Resilient and recoverable.

* Modular and extensible.

* Resource-aware and energy-efficient.

* Internationally adaptable.

* Historically reproducible.

* Event-driven where appropriate.

* Transactionally consistent.

* Idempotent.

* Traceable and auditable.

* Capable of continuous operational processing.

No arbitrary maximum number of products, production orders, factories, operations, materials, workers or manufacturing organisations shall be hardcoded.

Configurable resource and safety limits shall nevertheless protect devices, systems and manufacturing operations.

### Part III — Ownership and non-duplication

### 6\. Architectural authority boundaries

| Component             | Authoritative responsibility                          |
| --------------------- | ----------------------------------------------------- |
| Manufacturing         | Production definitions, planning and execution        |
| Catalogue             | Product and service identities                        |
| Inventory             | Physical stock, reservations and movements            |
| Procurement           | Purchasing and supplier fulfilment                    |
| Sales                 | Customer demand and sales orders                      |
| Contracts             | Commercial and legal obligations                      |
| Projects              | Project and programme administration                  |
| Costing               | Cost accumulation, allocation and absorption          |
| Accounting            | Financial recognition and classification              |
| Ledger Core           | Authoritative financial commitments                   |
| Ledger Services       | Ledger-facing services and reconciliation             |
| Assets                | Machinery and fixed asset records                     |
| Payroll               | Employee remuneration                                 |
| Budgeting             | Financial budgets and controls                        |
| Environmental         | Environmental accounting and obligations              |
| Compliance            | Regulatory requirements and compliance                |
| Audit                 | Independent audit and assurance                       |
| Reporting             | Financial report composition                          |
| Analytics             | Cross-domain analytical processing                    |
| Workflow              | General-purpose business workflows                    |
| Security              | Security policy evaluation                            |
| Runtime               | Execution, scheduling and infrastructure resilience   |
| Database adapters     | Persistence and database transactions                 |
| Platform Events       | Event delivery infrastructure                         |
| Platform Integrations | External systems and equipment connectivity           |
| Common                | Shared primitives, units and mathematical foundations |

### 7\. Architectural relationship

Sales

Projects

Procurement

Application orchestration

### Manufacturing

Engineering · Planning · Execution · Quality · Traceability

Catalogue

Inventory

Costing

Assets

Payroll

Environmental

Accounting

### Ledger Core

Sole financial commitment authority

The diagram represents logical collaboration through application orchestration, not direct Cargo dependencies between sibling domains.

### 8\. Explicitly prohibited duplication

Manufacturing shall not implement its own:

* Double-entry ledger or journal engine.

* Monetary arithmetic primitives.

* Stock balance authority.

* Inventory valuation engine.

* General costing engine.

* Product catalogue.

* Procurement or sales order system.

* Payroll engine.

* Fixed asset register.

* General-purpose project management system.

* General-purpose workflow engine.

* Authentication or authorisation engine.

* Cryptographic primitives.

* Distributed consensus protocol.

* Database engine.

* Event broker.

* General-purpose optimisation runtime.

* Industrial hardware drivers.

* Safety-critical machine controller.

Manufacturing owns the manufacturing-specific business rules and consumes the other authorities through approved interfaces.

### Part IV — Comprehensive directory structure

### 9\. Proposed crate structure

```text
rust/crates/domains/manufacturing/
├── Cargo.toml
├── README.md
├── MANUFACTURING-DESIGN.md
├── MANUFACTURING-CONTRACT.md
├── MANUFACTURING-INVARIANTS.md
├── MANUFACTURING-SECURITY.md
├── MANUFACTURING-INTEGRATION.md
├── MANUFACTURING-VERIFICATION.md
├── MANUFACTURING-MIGRATION.md
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── policies/
│   ├── profiles/
│   ├── engineering/
│   ├── bill_of_materials/
│   ├── formulations/
│   ├── routings/
│   ├── facilities/
│   ├── work_centres/
│   ├── resources/
│   ├── capacity/
│   ├── demand/
│   ├── planning/
│   ├── scheduling/
│   ├── production_orders/
│   ├── work_orders/
│   ├── execution/
│   ├── materials/
│   ├── production/
│   ├── work_in_progress/
│   ├── output/
│   ├── quality/
│   ├── traceability/
│   ├── yield_management/
│   ├── waste/
│   ├── rework/
│   ├── subcontracting/
│   ├── tooling/
│   ├── maintenance_coordination/
│   ├── workforce/
│   ├── process_control/
│   ├── industrial_integration/
│   ├── costing_integration/
│   ├── accounting_integration/
│   ├── environmental_integration/
│   ├── safety/
│   ├── compliance/
│   ├── performance/
│   ├── improvement/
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
├── schemas/
├── config/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

All directories below are proposed additions, not claims about files that already exist. They represent logical ownership boundaries; directories shall be introduced as their functionality is implemented rather than populated with empty placeholders.

### Part V — Manufacturing foundations

### 10\. Foundation

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── errors.rs
├── results.rs
├── revisions.rs
├── references.rs
├── invariants.rs
├── lifecycle.rs
├── effective_dates.rs
├── provenance.rs
└── validation.rs
```

Responsibilities include manufacturing-specific identifiers, typed references, revision semantics, lifecycle validation and domain errors.

Shared monetary, temporal, measurement and identifier primitives shall be reused from their authoritative Common components.

### 11\. Context

```text
src/context/
├── mod.rs
├── book.rs
├── organisation.rs
├── facility.rs
├── actor.rs
├── jurisdiction.rs
├── production_context.rs
├── execution_context.rs
├── authority_evidence.rs
└── validation.rs
```

Every manufacturing operation shall have an explicit Book, organisation and authorised execution context.

Facility membership, actor identity and access permissions must come from authoritative evidence, not unverified client assertions.

### 12\. Policies

```text
src/policies/
├── mod.rs
├── production_policy.rs
├── planning_policy.rs
├── scheduling_policy.rs
├── material_policy.rs
├── substitution_policy.rs
├── quality_policy.rs
├── yield_policy.rs
├── waste_policy.rs
├── rework_policy.rs
├── subcontracting_policy.rs
├── release_policy.rs
├── completion_policy.rs
├── approval_policy.rs
├── offline_policy.rs
├── exception_policy.rs
├── effective_policy.rs
└── validation.rs
```

Manufacturing-specific policies shall be versioned, effective-dated, scoped and independently verifiable.

A policy change must not silently alter historical production records.

### 13\. Manufacturing profiles

```text
src/profiles/
├── mod.rs
├── definition.rs
├── registry.rs
├── applicability.rs
├── compatibility.rs
├── resolution.rs
├── extensions.rs
├── discrete/
│   ├── mod.rs
│   ├── assembly.rs
│   ├── fabrication.rs
│   └── repetitive.rs
├── process/
│   ├── mod.rs
│   ├── batch.rs
│   ├── continuous.rs
│   ├── blending.rs
│   └── formulation.rs
├── custom/
│   ├── mod.rs
│   ├── make_to_order.rs
│   ├── engineer_to_order.rs
│   ├── configure_to_order.rs
│   └── project_manufacturing.rs
├── stock/
│   ├── mod.rs
│   ├── make_to_stock.rs
│   └── assemble_to_stock.rs
├── circular/
│   ├── mod.rs
│   ├── recycling.rs
│   ├── remanufacturing.rs
│   └── recovery.rs
└── hybrid/
    ├── mod.rs
    └── composition.rs
```

Profiles shall compose shared manufacturing capabilities rather than duplicate entire production engines.

### Part VI — Product and manufacturing engineering

### 14\. Engineering

```text
src/engineering/
├── mod.rs
├── specifications/
│   ├── mod.rs
│   ├── product_reference.rs
│   ├── production_specification.rs
│   ├── material_specification.rs
│   ├── process_specification.rs
│   ├── tolerance.rs
│   ├── characteristics.rs
│   └── validation.rs
├── revisions/
│   ├── mod.rs
│   ├── revision.rs
│   ├── baseline.rs
│   ├── effectivity.rs
│   ├── supersession.rs
│   └── compatibility.rs
├── changes/
│   ├── mod.rs
│   ├── change_request.rs
│   ├── change_order.rs
│   ├── impact_assessment.rs
│   ├── approval.rs
│   └── implementation.rs
├── configuration/
│   ├── mod.rs
│   ├── options.rs
│   ├── variants.rs
│   ├── constraints.rs
│   └── resolution.rs
└── release/
    ├── mod.rs
    ├── readiness.rs
    ├── approval.rs
    └── production_release.rs
```

Engineering shall manage the specifications required to manufacture an existing Catalogue product.

It shall support engineering change orders, revision-controlled specifications, dimensional tolerances, manufacturing configurations, approved alternatives and production release baselines.

CAD drawings, technical manuals and supporting documents shall be referenced through the existing document infrastructure. Manufacturing shall not become a CAD application or document storage engine.

### 15\. Bill of materials

```text
src/bill_of_materials/
├── mod.rs
├── definition.rs
├── component.rs
├── quantity.rs
├── revision.rs
├── effectivity.rs
├── hierarchy/
│   ├── mod.rs
│   ├── single_level.rs
│   ├── multi_level.rs
│   ├── phantom_assembly.rs
│   ├── nested_assembly.rs
│   ├── traversal.rs
│   └── cycle_detection.rs
├── types/
│   ├── mod.rs
│   ├── engineering.rs
│   ├── manufacturing.rs
│   ├── configurable.rs
│   ├── modular.rs
│   └── packaging.rs
├── alternatives/
│   ├── mod.rs
│   ├── substitute.rs
│   ├── alternative_group.rs
│   ├── priority.rs
│   └── compatibility.rs
├── explosion/
│   ├── mod.rs
│   ├── requirements.rs
│   ├── gross_requirements.rs
│   ├── aggregation.rs
│   ├── yield_adjustment.rs
│   └── explanation.rs
├── implosion/
│   ├── mod.rs
│   ├── where_used.rs
│   └── impact_analysis.rs
├── comparison.rs
├── approval.rs
└── validation.rs
```

The bill of materials, or BOM, defines the materials and components required to manufacture an output.

### Finished wooden table

1 production unit

### 1

Tabletop

### 4

Wooden legs

### 16

Fasteners

Each component can have its own nested production specification.

The BOM engine must support arbitrary valid nesting, revision control, effective dates, unit conversions, material alternatives, scrap allowances, configurable assemblies and where-used analysis.

Recursive definitions must be detected and rejected unless represented by an explicitly supported, bounded process model.

### 16\. Formulations and recipes

```text
src/formulations/
├── mod.rs
├── recipe.rs
├── ingredient.rs
├── formula.rs
├── concentration.rs
├── composition.rs
├── potency.rs
├── scaling/
│   ├── mod.rs
│   ├── proportional.rs
│   ├── non_proportional.rs
│   ├── batch_size.rs
│   └── constraints.rs
├── balancing/
│   ├── mod.rs
│   ├── mass_balance.rs
│   ├── volume_balance.rs
│   └── material_balance.rs
├── process_parameters/
│   ├── mod.rs
│   ├── temperature.rs
│   ├── pressure.rs
│   ├── duration.rs
│   └── tolerances.rs
├── outputs/
│   ├── mod.rs
│   ├── primary_product.rs
│   ├── co_product.rs
│   └── by_product.rs
├── revision.rs
├── approval.rs
└── validation.rs
```

Formulations support process industries where production cannot be described adequately by counting discrete components.

They shall support percentage compositions, ingredient concentrations, variable batch sizes, material potency, moisture content, process losses and multiple outputs.

Shared measurement conversions shall be delegated to Common Units. Formulation scaling must not assume that every recipe scales linearly.

### 17\. Production routings

```text
src/routings/
├── mod.rs
├── routing.rs
├── operation.rs
├── sequence.rs
├── dependencies.rs
├── alternative_route.rs
├── parallel_route.rs
├── conditional_route.rs
├── transfer_batch.rs
├── setup.rs
├── teardown.rs
├── waiting_time.rs
├── processing_time.rs
├── inspection_point.rs
├── resource_requirements.rs
├── revision.rs
├── approval.rs
└── validation.rs
```

Routings define the operations necessary to transform materials into finished goods.

A routing may include sequential operations, parallel operations, subcontracted stages, inspection points, alternative machines and controlled rework loops.

Released production orders must retain the exact routing revision used.

### Part VII — Facilities and production resources

### 18\. Facilities

```text
src/facilities/
├── mod.rs
├── facility.rs
├── factory.rs
├── production_site.rs
├── production_area.rs
├── production_line.rs
├── production_cell.rs
├── station.rs
├── hierarchy.rs
├── capabilities.rs
├── restrictions.rs
└── validation.rs
```

Facilities own the manufacturing-specific organisation of production locations.

They reference existing organisation, inventory location and asset identifiers instead of creating competing records.

### 19\. Work centres

```text
src/work_centres/
├── mod.rs
├── work_centre.rs
├── machine_group.rs
├── labour_group.rs
├── capability.rs
├── availability.rs
├── efficiency.rs
├── setup_matrix.rs
├── changeover.rs
├── restrictions.rs
├── assignment.rs
└── validation.rs
```

A work centre represents a logical production resource or group of resources capable of performing manufacturing operations.

### 20\. Production resources

```text
src/resources/
├── mod.rs
├── requirements.rs
├── assignment.rs
├── allocation.rs
├── availability.rs
├── reservation_reference.rs
├── machines.rs
├── labour.rs
├── tooling.rs
├── utilities.rs
├── energy.rs
├── external_resources.rs
├── substitution.rs
└── constraints.rs
```

Resources shall reference machinery from Assets, material availability from Inventory and authorised workforce information from the appropriate identity and workforce authorities.

Manufacturing owns the assignment of those resources to production operations.

### 21\. Capacity management

```text
src/capacity/
├── mod.rs
├── definitions.rs
├── available_capacity.rs
├── required_capacity.rs
├── calendars.rs
├── shifts.rs
├── utilisation.rs
├── constraints.rs
├── bottlenecks.rs
├── finite_capacity.rs
├── infinite_capacity.rs
├── rough_cut_capacity.rs
├── capacity_requirements.rs
├── load_balancing.rs
├── expansion_scenarios.rs
└── validation.rs
```

Capacity planning shall consider equipment availability, workforce availability, planned maintenance, changeovers, energy availability and material constraints.

The calendar arithmetic itself belongs to the shared Calendar authority.

### Part VIII — Manufacturing planning

### 22\. Demand management

```text
src/demand/
├── mod.rs
├── demand_reference.rs
├── sales_demand.rs
├── project_demand.rs
├── replenishment_demand.rs
├── internal_demand.rs
├── forecast_reference.rs
├── independent_demand.rs
├── dependent_demand.rs
├── aggregation.rs
├── prioritisation.rs
├── pegging.rs
└── reconciliation.rs
```

Manufacturing shall translate demand into production requirements without duplicating sales orders or the statistical forecasting engine.

### 23\. Production planning

```text
src/planning/
├── mod.rs
├── planning_context.rs
├── planning_horizon.rs
├── master_production_schedule/
│   ├── mod.rs
│   ├── schedule.rs
│   ├── time_buckets.rs
│   ├── frozen_horizon.rs
│   ├── requirements.rs
│   └── revisions.rs
├── material_requirements/
│   ├── mod.rs
│   ├── gross_requirements.rs
│   ├── net_requirements.rs
│   ├── planned_receipts.rs
│   ├── planned_releases.rs
│   ├── lead_times.rs
│   ├── lot_sizing.rs
│   ├── safety_stock_reference.rs
│   ├── shortage.rs
│   └── pegging.rs
├── manufacturing_resource/
│   ├── mod.rs
│   ├── material_plan.rs
│   ├── labour_plan.rs
│   ├── machine_plan.rs
│   ├── tooling_plan.rs
│   └── capacity_plan.rs
├── advanced_planning/
│   ├── mod.rs
│   ├── constraints.rs
│   ├── objectives.rs
│   ├── feasible_plan.rs
│   ├── optimisation_request.rs
│   └── explanation.rs
├── replenishment/
│   ├── mod.rs
│   ├── kanban.rs
│   ├── pull_production.rs
│   ├── push_production.rs
│   └── hybrid.rs
├── scenarios/
│   ├── mod.rs
│   ├── scenario.rs
│   ├── assumptions.rs
│   ├── comparison.rs
│   └── sensitivity.rs
├── exceptions.rs
├── approval.rs
├── publication.rs
└── validation.rs
```

### 23.1 Material requirements planning

MRP shall determine:

* What materials are required.

* How much is required.

* When materials are required.

* Which production orders require them.

* Which requirements are already covered.

* Which shortages need procurement or internal production.

### Illustrative MRP calculator

Finished products required

### 100

Components per product

### 4

Available components

### 150

Confirmed incoming components

### 50

Gross requirements

### 400

Net additional requirements

### 200

Requirements covered

50%

Simplified illustration assuming all stock and receipts are eligible and available by the required date. Production MRP must also consider reservations, lead times, yield, safety stock and lot-sizing rules.

### 23.2 Planning guarantees

Planning shall never silently create stock, procurement commitments or financial transactions.

A proposed purchase requirement must be transferred to Procurement through application orchestration.

A production plan shall retain the versions of its demand, BOM, routing, capacity and inventory availability evidence.

### 24\. Production scheduling

```text
src/scheduling/
├── mod.rs
├── schedule.rs
├── operation_schedule.rs
├── forward_scheduling.rs
├── backward_scheduling.rs
├── finite_scheduling.rs
├── sequencing.rs
├── dispatch_rules.rs
├── priorities.rs
├── dependencies.rs
├── changeovers.rs
├── resource_conflicts.rs
├── critical_path.rs
├── bottlenecks.rs
├── rescheduling.rs
├── disruption_response.rs
├── schedule_baseline.rs
└── validation.rs
```

Scheduling shall support finite and infinite capacity models, forward and backward scheduling, priority rules, resource constraints, changeover optimisation and disruption recovery.

Generic mathematical optimisation algorithms should reside in the appropriate shared calculation infrastructure. Manufacturing owns the production-specific optimisation problem and interpretation of results.

### Part IX — Production orders and execution

### 25\. Production orders

```text
src/production_orders/
├── mod.rs
├── order.rs
├── order_line.rs
├── order_type.rs
├── requirements.rs
├── specification_snapshot.rs
├── routing_snapshot.rs
├── material_snapshot.rs
├── scheduling.rs
├── release.rs
├── allocation.rs
├── execution_reference.rs
├── amendments.rs
├── suspension.rs
├── cancellation.rs
├── completion.rs
├── closure.rs
├── reopening.rs
├── history.rs
└── validation.rs
```

A production order shall establish an authorised manufacturing requirement for a particular output, quantity, facility and production specification.

### 25.1 Production order lifecycle

1

Draft

2

Planned

3

Approved

4

Released

5

In production

6

Production completed

7

Reconciled

8

Closed

Controlled alternative states: held, suspended, partially completed, cancelled, reconciliation required and recovery required.

Operational completion, quality acceptance, inventory completion and financial reconciliation shall remain separately identifiable.

### 26\. Work orders

```text
src/work_orders/
├── mod.rs
├── work_order.rs
├── operation.rs
├── task.rs
├── instructions.rs
├── assignment.rs
├── dispatch.rs
├── dependencies.rs
├── setup.rs
├── start.rs
├── pause.rs
├── resume.rs
├── completion.rs
├── exception.rs
├── handover.rs
└── validation.rs
```

A production order may contain multiple work orders, each responsible for a defined production operation.

Work orders shall not duplicate the generic Workflow or Projects engines.

### 27\. Manufacturing execution

```text
src/execution/
├── mod.rs
├── execution_session.rs
├── execution_context.rs
├── dispatch/
│   ├── mod.rs
│   ├── queue.rs
│   ├── eligibility.rs
│   ├── priority.rs
│   └── assignment.rs
├── operations/
│   ├── mod.rs
│   ├── setup.rs
│   ├── start.rs
│   ├── pause.rs
│   ├── resume.rs
│   ├── stop.rs
│   └── complete.rs
├── recording/
│   ├── mod.rs
│   ├── production_quantity.rs
│   ├── material_consumption.rs
│   ├── labour_time.rs
│   ├── machine_time.rs
│   ├── downtime.rs
│   └── process_observation.rs
├── confirmations/
│   ├── mod.rs
│   ├── partial.rs
│   ├── final_confirmation.rs
│   ├── correction.rs
│   └── rejection.rs
├── exceptions/
│   ├── mod.rs
│   ├── shortage.rs
│   ├── breakdown.rs
│   ├── quality_failure.rs
│   └── interruption.rs
├── shift_handover.rs
├── progress.rs
└── validation.rs
```

Manufacturing execution shall support real-time shop-floor recording, manual confirmations, barcode-assisted recording, equipment observations and offline operation.

### Part X — Materials and production transformation

### 28\. Material management integration

```text
src/materials/
├── mod.rs
├── requirements.rs
├── availability.rs
├── reservation_request.rs
├── reservation_evidence.rs
├── staging.rs
├── picking_request.rs
├── issue_request.rs
├── issue_confirmation.rs
├── consumption.rs
├── backflushing.rs
├── substitution.rs
├── return_request.rs
├── unused_materials.rs
├── material_shortage.rs
├── lot_selection.rs
├── serial_reference.rs
├── reconciliation.rs
└── validation.rs
```

Manufacturing may request material reservations, issues and returns. Inventory must authoritatively execute and confirm those movements.

Backflushing shall not automatically be treated as proof of actual physical consumption. Its use must be policy-controlled and reconciled against production evidence.

### 29\. Production methodologies

```text
src/production/
├── mod.rs
├── discrete/
│   ├── mod.rs
│   ├── assembly.rs
│   ├── disassembly.rs
│   ├── fabrication.rs
│   ├── repetitive.rs
│   └── completion.rs
├── batch/
│   ├── mod.rs
│   ├── batch.rs
│   ├── batch_creation.rs
│   ├── batch_execution.rs
│   ├── batch_split.rs
│   ├── batch_merge.rs
│   └── batch_completion.rs
├── continuous/
│   ├── mod.rs
│   ├── production_run.rs
│   ├── flow.rs
│   ├── throughput.rs
│   ├── process_segment.rs
│   └── shutdown.rs
├── process/
│   ├── mod.rs
│   ├── mixing.rs
│   ├── blending.rs
│   ├── separation.rs
│   ├── conversion.rs
│   └── transformation.rs
├── additive/
│   ├── mod.rs
│   ├── build_job.rs
│   ├── material_usage.rs
│   └── build_completion.rs
├── remanufacturing/
│   ├── mod.rs
│   ├── incoming_condition.rs
│   ├── dismantling.rs
│   ├── component_recovery.rs
│   └── rebuilding.rs
└── hybrid/
    ├── mod.rs
    ├── composition.rs
    └── coordination.rs
```

These modules shall share the same production order, material evidence and execution foundations.

### 30\. Work in progress

```text
src/work_in_progress/
├── mod.rs
├── operational_state.rs
├── stage.rs
├── quantity.rs
├── completion_percentage.rs
├── partially_completed.rs
├── transfer.rs
├── equivalent_units_input.rs
├── ageing.rs
├── hold.rs
├── reconciliation.rs
└── validation.rs
```

Manufacturing owns the physical and operational status of work in progress.

Costing owns WIP cost determination. Accounting owns its financial recognition. Inventory owns physical stock movements and balances where applicable.

Manufacturing shall not maintain a second financial WIP ledger.

### 31\. Production output

```text
src/output/
├── mod.rs
├── output_definition.rs
├── finished_goods.rs
├── semi_finished_goods.rs
├── intermediate_goods.rs
├── co_products.rs
├── by_products.rs
├── recoverable_materials.rs
├── output_grading.rs
├── output_quantity.rs
├── packaging.rs
├── receipt_request.rs
├── receipt_confirmation.rs
├── partial_completion.rs
├── final_completion.rs
└── reconciliation.rs
```

Manufacturing shall support multiple outputs from one production process, including primary products, co-products, by-products and recoverable waste.

Allocation of production costs among those outputs belongs to Costing.

### Part XI — Quality management and traceability

### 32\. Manufacturing quality

```text
src/quality/
├── mod.rs
├── specifications/
│   ├── mod.rs
│   ├── characteristics.rs
│   ├── tolerances.rs
│   ├── acceptance_criteria.rs
│   └── revision.rs
├── inspections/
│   ├── mod.rs
│   ├── incoming.rs
│   ├── in_process.rs
│   ├── final_inspection.rs
│   ├── sampling_plan_reference.rs
│   ├── observations.rs
│   └── results.rs
├── testing/
│   ├── mod.rs
│   ├── test_definition.rs
│   ├── test_execution.rs
│   ├── laboratory_reference.rs
│   └── test_evidence.rs
├── statistical_process_control/
│   ├── mod.rs
│   ├── measurement_series.rs
│   ├── control_chart_input.rs
│   ├── capability_input.rs
│   └── exception_detection.rs
├── nonconformance/
│   ├── mod.rs
│   ├── defect.rs
│   ├── classification.rs
│   ├── severity.rs
│   ├── disposition.rs
│   └── investigation.rs
├── corrective_actions/
│   ├── mod.rs
│   ├── root_cause.rs
│   ├── corrective_action.rs
│   ├── preventive_action.rs
│   └── effectiveness.rs
├── release/
│   ├── mod.rs
│   ├── quality_hold.rs
│   ├── quarantine_request.rs
│   ├── conditional_release.rs
│   ├── acceptance.rs
│   └── rejection.rs
└── verification.rs
```

Manufacturing-specific inspection, defect and production release decisions belong here.

General organisational quality management, statistical algorithms and independent audit must not be duplicated.

### 33\. Production genealogy and traceability

```text
src/traceability/
├── mod.rs
├── genealogy/
│   ├── mod.rs
│   ├── input_reference.rs
│   ├── output_reference.rs
│   ├── transformation_edge.rs
│   ├── parent_child.rs
│   ├── split.rs
│   └── merge.rs
├── tracking/
│   ├── mod.rs
│   ├── lot_reference.rs
│   ├── serial_reference.rs
│   ├── batch_reference.rs
│   └── operation_reference.rs
├── tracing/
│   ├── mod.rs
│   ├── backward_trace.rs
│   ├── forward_trace.rs
│   ├── where_used.rs
│   └── affected_outputs.rs
├── recall/
│   ├── mod.rs
│   ├── impact_assessment.rs
│   ├── affected_batches.rs
│   ├── containment_request.rs
│   └── recall_evidence.rs
├── provenance.rs
├── reconciliation.rs
└── verification.rs
```

Illustrative batch genealogy

Material lot A

Supplier reference

Material lot B

Supplier reference

Production batch P-001

Recorded transformation

Output lot C

Output lot D

Either finished lot can be traced back to its input materials, production operations and supporting evidence.

Traceability shall support investigations, product recalls, regulatory inspections, supplier defect identification and independent production verification.

Inventory remains authoritative for lot identities, physical locations and stock movements.

### Part XII — Yield, waste and rework

### 34\. Yield management

```text
src/yield_management/
├── mod.rs
├── expected_yield.rs
├── actual_yield.rs
├── first_pass_yield.rs
├── rolled_throughput_yield.rs
├── material_efficiency.rs
├── process_loss.rs
├── normal_loss.rs
├── abnormal_loss.rs
├── quantity_variance.rs
├── reconciliation.rs
└── validation.rs
```

Manufacturing shall calculate or obtain operational yield measurements from actual production evidence.

Financial valuation of production losses shall be delegated to Costing and Accounting.

### 35\. Waste management

```text
src/waste/
├── mod.rs
├── waste_record.rs
├── scrap.rs
├── spoilage.rs
├── rejects.rs
├── process_waste.rs
├── hazardous_classification_reference.rs
├── recoverable_waste.rs
├── recycling_request.rs
├── disposal_request.rs
├── disposal_evidence.rs
├── environmental_reference.rs
└── reconciliation.rs
```

Waste records must distinguish material loss, defective output, recoverable material and authorised disposal.

Environmental accounting and waste-related regulatory obligations belong to their respective authorities.

### 36\. Rework

```text
src/rework/
├── mod.rs
├── rework_request.rs
├── eligibility.rs
├── rework_routing.rs
├── rework_order.rs
├── material_requirements.rs
├── execution.rs
├── inspection.rs
├── acceptance.rs
├── rejection.rs
├── cost_reference.rs
└── closure.rs
```

Rework must preserve the original production history.

It shall never overwrite the initial defect, consumed materials, inspection results or committed financial records.

### Part XIII — External production and supporting resources

### 37\. Subcontract manufacturing

```text
src/subcontracting/
├── mod.rs
├── external_operation.rs
├── contractor_reference.rs
├── contract_reference.rs
├── procurement_reference.rs
├── material_dispatch.rs
├── external_custody.rs
├── progress_evidence.rs
├── external_consumption.rs
├── output_receipt.rs
├── quality_acceptance.rs
├── cost_reference.rs
├── reconciliation.rs
└── closure.rs
```

Subcontracting shall support outsourcing individual operations, complete production runs and multi-stage manufacturing across independent organisations.

Contracts owns contractual terms. Procurement owns supplier orders. Inventory owns material custody and stock movements. Manufacturing owns external production progress.

### 38\. Tooling

```text
src/tooling/
├── mod.rs
├── tool_reference.rs
├── tool_requirements.rs
├── assignment.rs
├── availability.rs
├── usage.rs
├── tool_life.rs
├── calibration_reference.rs
├── replacement_request.rs
└── restrictions.rs
```

Tooling supports moulds, dies, jigs, fixtures, cutting tools and other production resources.

It shall not create another fixed asset register.

### 39\. Maintenance coordination

```text
src/maintenance_coordination/
├── mod.rs
├── equipment_reference.rs
├── availability_evidence.rs
├── maintenance_window.rs
├── production_interruption.rs
├── breakdown_notification.rs
├── maintenance_request.rs
├── condition_evidence.rs
├── return_to_service.rs
└── scheduling_impact.rs
```

Manufacturing owns the impact of maintenance on production.

Equipment maintenance records and repair execution shall remain with Assets or an approved dedicated Maintenance authority if one is introduced.

### 40\. Workforce coordination

```text
src/workforce/
├── mod.rs
├── worker_reference.rs
├── team_reference.rs
├── competency_evidence.rs
├── certification_evidence.rs
├── operation_assignment.rs
├── shift_assignment.rs
├── labour_confirmation.rs
├── productive_time.rs
├── idle_time.rs
├── overtime_evidence.rs
├── labour_cost_reference.rs
└── validation.rs
```

Manufacturing shall record who performed production work, what was performed and the associated time.

Payroll remains responsible for wages, deductions, benefits and remuneration calculations.

### Part XIV — Industrial and process integration

### 41\. Process control coordination

```text
src/process_control/
├── mod.rs
├── process_definition.rs
├── parameter_specification.rs
├── parameter_observation.rs
├── operating_envelope.rs
├── process_deviation.rs
├── alarm_reference.rs
├── interlock_evidence.rs
├── process_hold.rs
├── release_evidence.rs
└── validation.rs
```

Manufacturing shall record process observations, deviations and approved operating conditions.

Vimbai must not replace certified industrial safety systems, emergency stops, safety interlocks or real-time machine controllers.

### 42\. Industrial integration

```text
src/industrial_integration/
├── mod.rs
├── equipment_mapping.rs
├── signal_mapping.rs
├── observation_mapping.rs
├── production_confirmation.rs
├── machine_status.rs
├── telemetry_reference.rs
├── command_intent.rs
├── acknowledgement.rs
├── data_quality.rs
├── duplicate_detection.rs
└── reconciliation.rs
```

The existing Platform Integrations authority shall own protocol connectivity, credentials and external transport.

Manufacturing-specific integration profiles may support:

| Technology   | Manufacturing application             |
| ------------ | ------------------------------------- |
| OPC UA       | Industrial equipment information      |
| MQTT         | Equipment observations                |
| Modbus       | Industrial device integration         |
| ISA-95       | Enterprise and production integration |
| ISA-88       | Batch production models               |
| GS1          | Product and traceability identifiers  |
| EPCIS        | Supply chain event exchange           |
| STEP         | Engineering information references    |
| QIF          | Quality information exchange          |
| REST APIs    | External manufacturing systems        |
| CSV and JSON | Import and export                     |

Support must be independently implemented and tested before any protocol is advertised as available.

### Part XV — Financial integration

### 43\. Costing integration

```text
src/costing_integration/
├── mod.rs
├── production_cost_reference.rs
├── cost_object_reference.rs
├── cost_centre_reference.rs
├── material_cost_evidence.rs
├── labour_cost_evidence.rs
├── machine_cost_evidence.rs
├── overhead_driver_evidence.rs
├── subcontract_cost_evidence.rs
├── energy_cost_evidence.rs
├── tooling_cost_evidence.rs
├── waste_cost_evidence.rs
├── rework_cost_evidence.rs
├── standard_cost_reference.rs
├── actual_cost_reference.rs
├── variance_reference.rs
├── cost_allocation_request.rs
├── settlement_reference.rs
└── reconciliation.rs
```

Manufacturing shall supply Costing with complete production evidence for the following methodologies:

| Costing methodology     | Manufacturing contribution               |
| ----------------------- | ---------------------------------------- |
| Job costing             | Production order and job evidence        |
| Batch costing           | Batch quantities and resource usage      |
| Process costing         | Process stages and output quantities     |
| Standard costing        | Approved production specifications       |
| Actual costing          | Actual material and resource consumption |
| Activity-based costing  | Activity and cost-driver evidence        |
| Absorption costing      | Production capacity and overhead drivers |
| Marginal costing        | Relevant variable resource usage         |
| Joint-product costing   | Co-product and by-product quantities     |
| Equivalent-unit costing | WIP completion measurements              |
| Target costing          | Product and production constraints       |
| Life-cycle costing      | Production-related lifecycle evidence    |

The costing algorithms themselves shall remain outside Manufacturing.

### 44\. Accounting integration

```text
src/accounting_integration/
├── mod.rs
├── recognition_evidence.rs
├── material_issue_reference.rs
├── wip_reference.rs
├── production_completion_reference.rs
├── finished_goods_reference.rs
├── loss_reference.rs
├── variance_reference.rs
├── adjustment_reference.rs
├── reversal_reference.rs
├── commitment_receipt.rs
├── financial_status.rs
└── reconciliation.rs
```

Manufacturing shall provide operational evidence to application orchestration for processing by Accounting and Ledger Core.

It shall not directly implement journal posting, financial balance maintenance or financial reversal algorithms.

### 45\. Illustrative production accounting

Assume a manufacturer consumes $1,000 of raw materials, incurs $500 of direct labour and allocates $300 of eligible production overhead to 100 finished units.

Illustrative production cost composition

### $1,800.00

Direct materials

$1,000.00

Direct labour

$500.00

Production overhead

$300.00

Finished units

### 100

Cost per unit

### $18.00

Illustrative financial recognition, assuming the applicable accounting policy permits these amounts:

| Event                        | Debit          | Credit            | Amount |
| ---------------------------- | -------------- | ----------------- | ------ |
| Material consumption         | WIP            | Raw materials     | $1,000 |
| Direct labour                | WIP            | Labour clearing   | $500   |
| Eligible overhead allocation | WIP            | Overhead clearing | $300   |
| Production completion        | Finished goods | WIP               | $1,800 |

These are illustrative accounting outcomes, not hardcoded Manufacturing posting rules.

Actual account selection, recognition timing, overhead eligibility and clearing treatment shall be determined by Accounting.

### 46\. Continuous financial processing

Manufacturing must support the continuous accounting objective established for Vimbai.

When an authorised production event occurs:

1

Manufacturing records operational evidence

2

Inventory confirms relevant stock movements

3

Costing determines eligible production costs

4

Accounting determines financial recognition

5

Ledger Core commits the financial transaction

6

Reports and projections become refreshable

Users shall not have to wait until month-end to view recognised production costs, inventory values or work in progress.

Where costs are not yet final, estimates, provisional amounts and actual committed amounts must be clearly distinguished.

### Part XVI — Environmental, safety and regulatory coordination

### 47\. Environmental integration

```text
src/environmental_integration/
├── mod.rs
├── material_usage_evidence.rs
├── energy_usage_evidence.rs
├── water_usage_evidence.rs
├── emissions_activity_evidence.rs
├── waste_evidence.rs
├── recycling_evidence.rs
├── resource_efficiency.rs
├── environmental_constraint.rs
└── reporting_reference.rs
```

Manufacturing shall provide activity evidence for environmental reporting, including resource consumption, energy use, emissions-related activities, waste and material recovery.

Environmental remains responsible for environmental accounting and applicable calculation methodologies.

### 48\. Manufacturing safety

```text
src/safety/
├── mod.rs
├── hazard_reference.rs
├── operation_restrictions.rs
├── competency_requirements.rs
├── permit_evidence.rs
├── equipment_readiness.rs
├── protective_equipment_evidence.rs
├── safety_checklist.rs
├── safety_hold.rs
├── incident_reference.rs
├── escalation.rs
└── release_validation.rs
```

The crate shall support production safety checks and administrative holds without claiming to provide certified machine safety functionality.

An administrative production release must never override an external physical safety interlock.

### 49\. Regulatory coordination

```text
src/compliance/
├── mod.rs
├── jurisdiction_reference.rs
├── regulatory_profile.rs
├── requirement_reference.rs
├── production_evidence.rs
├── certification_reference.rs
├── inspection_requirements.rs
├── retention_requirements.rs
├── traceability_requirements.rs
├── release_requirements.rs
└── compliance_evidence.rs
```

Applicable requirements may include:

* ISO 9001 quality management.

* ISO 14001 environmental management.

* ISO 45001 occupational health and safety.

* ISO 22000 food safety.

* Good Manufacturing Practice.

* HACCP.

* Industry-specific product safety requirements.

* National manufacturing and environmental regulations.

The applicable requirements must be effective-dated and jurisdiction-aware. Supporting a standard does not itself establish certification or legal compliance.

### Part XVII — Performance, improvement and intelligence

### 50\. Manufacturing performance

```text
src/performance/
├── mod.rs
├── production_volume.rs
├── throughput.rs
├── cycle_time.rs
├── takt_time.rs
├── lead_time.rs
├── availability.rs
├── utilisation.rs
├── schedule_adherence.rs
├── downtime.rs
├── changeover.rs
├── overall_equipment_effectiveness.rs
├── first_pass_yield.rs
├── material_efficiency.rs
├── resource_efficiency.rs
├── metric_definition.rs
└── metric_evidence.rs
```

Manufacturing shall own production-specific metric definitions and their operational inputs. Shared statistical and analytical calculations must be reused.

### 50.1 Overall equipment effectiveness

OEE = Availability \\times Performance \\times Quality

### Manufacturing OEE calculator

Availability

### 90%

Performance

### 85%

Quality

### 98%

Combined effectiveness

### 74.97%

Based on the three supplied operational factors.

Production implementations must distinguish unavailable measurements from actual zero values and preserve the source evidence behind each metric.

### 51\. Continuous improvement

```text
src/improvement/
├── mod.rs
├── improvement_opportunity.rs
├── production_baseline.rs
├── bottleneck_analysis.rs
├── waste_analysis.rs
├── value_stream.rs
├── lean/
│   ├── mod.rs
│   ├── kanban.rs
│   ├── changeover_improvement.rs
│   └── flow_improvement.rs
├── six_sigma/
│   ├── mod.rs
│   ├── measurement_reference.rs
│   ├── defect_analysis.rs
│   └── improvement_evidence.rs
├── corrective_action_reference.rs
├── improvement_experiment.rs
└── effectiveness.rs
```

### 52\. Manufacturing intelligence

```text
src/intelligence/
├── mod.rs
├── production_signals.rs
├── shortage_signals.rs
├── capacity_signals.rs
├── quality_signals.rs
├── downtime_signals.rs
├── waste_signals.rs
├── rule_inputs.rs
├── recommendation_context.rs
├── recommendation_validation.rs
└── explanation.rs
```

Manufacturing shall expose structured signals to Vimbai Intelligence.

It should support intelligent behaviour without requiring artificial intelligence, including identifying material shortages, detecting bottlenecks, suggesting alternative production schedules, identifying recurring defects and detecting abnormal resource usage.

The general intelligence engine belongs to Platform Intelligence. Manufacturing must validate any recommendation against authoritative production constraints before execution.

### 53\. Production simulation

```text
src/simulation/
├── mod.rs
├── scenario.rs
├── assumptions.rs
├── production_model.rs
├── capacity_model.rs
├── material_flow_model.rs
├── disruption_model.rs
├── demand_scenario.rs
├── resource_scenario.rs
├── simulation_request.rs
├── results.rs
├── comparison.rs
└── validation.rs
```

Simulations shall support factory expansion, production-line changes, demand growth, equipment failures, labour shortages, material shortages and energy interruptions.

Simulation results must never be confused with actual production or committed financial records.

### Part XVIII — Lifecycle, evidence and reconciliation

### 54\. Lifecycle management

```text
src/lifecycle/
├── mod.rs
├── engineering_lifecycle.rs
├── planning_lifecycle.rs
├── order_lifecycle.rs
├── operation_lifecycle.rs
├── batch_lifecycle.rs
├── quality_lifecycle.rs
├── transition.rs
├── transition_guard.rs
├── terminal_state.rs
└── validation.rs
```

### 55\. Approvals

```text
src/approvals/
├── mod.rs
├── engineering_approval.rs
├── plan_approval.rs
├── order_release.rs
├── material_substitution.rs
├── deviation_approval.rs
├── quality_release.rs
├── rework_approval.rs
├── cancellation_approval.rs
├── approval_evidence.rs
└── validation.rs
```

Manufacturing defines which manufacturing decisions require approval. Workflow, Identity and Security supply the general approval and authorisation infrastructure.

### 56\. Production evidence

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── production_evidence.rs
├── material_evidence.rs
├── resource_evidence.rs
├── quality_evidence.rs
├── approval_evidence.rs
├── external_evidence.rs
├── correction_evidence.rs
├── integrity_reference.rs
├── provenance.rs
└── verification.rs
```

Production evidence shall preserve:

* Original observation.

* Actor and device references.

* Book and organisation.

* Production order and operation.

* Applicable specification revision.

* Observation and recording times.

* Units and quantities.

* Source authority.

* Approval and correction history.

* Associated stock and financial commitment references.

Cryptographic verification must reuse approved shared infrastructure.

### 57\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── planned_actual.rs
├── material_reconciliation.rs
├── quantity_reconciliation.rs
├── batch_reconciliation.rs
├── wip_reconciliation.rs
├── output_reconciliation.rs
├── inventory_reconciliation.rs
├── costing_reconciliation.rs
├── accounting_reconciliation.rs
├── subcontract_reconciliation.rs
├── discrepancy.rs
├── resolution.rs
└── verification.rs
```

A production order shall not be represented as fully reconciled while material, output, costing or financial discrepancies remain unresolved.

### Part XIX — Integration architecture

### 58\. Integration contracts

```text
src/integration/
├── mod.rs
├── contracts/
│   ├── mod.rs
│   ├── catalogue.rs
│   ├── inventory.rs
│   ├── procurement.rs
│   ├── sales.rs
│   ├── projects.rs
│   ├── contracts.rs
│   ├── costing.rs
│   ├── accounting.rs
│   ├── assets.rs
│   ├── payroll.rs
│   ├── environmental.rs
│   ├── compliance.rs
│   ├── workflow.rs
│   └── intelligence.rs
├── requests.rs
├── responses.rs
├── authority_receipts.rs
├── operation_reference.rs
├── failure_semantics.rs
├── compatibility.rs
└── validation.rs
```

These modules shall contain manufacturing-facing request and evidence contracts, not copies of sibling domain implementations.

Application orchestration shall coordinate the actual cross-domain operations.

### 59\. Dependency rules

Manufacturing must follow Vimbai's domain dependency boundaries.

Permitted dependencies shall be reconciled against the repository's current dependency rules and workspace manifest before implementation.

Manufacturing must not directly import sibling business domain crates merely to simplify orchestration.

An illustrative starting manifest is:

```toml
[package]
name = "vimbai_service_manufacturing"
version.workspace = true
edition.workspace = true

[dependencies]
serde.workspace = true
serde_json.workspace = true
```

The authoritative Common and approved persistence dependencies shall be added using the actual workspace configuration.

This manifest is proposed and has not been compiled.

### Part XX — Persistence and operational queries

### 60\. Persistence contracts

```text
src/persistence/
├── mod.rs
├── repositories/
│   ├── mod.rs
│   ├── engineering.rs
│   ├── bill_of_materials.rs
│   ├── formulations.rs
│   ├── routings.rs
│   ├── production_orders.rs
│   ├── work_orders.rs
│   ├── production_evidence.rs
│   ├── quality.rs
│   └── traceability.rs
├── transaction_requirements.rs
├── revision_control.rs
├── idempotency_records.rs
├── operation_state.rs
├── pagination.rs
├── snapshot_reference.rs
└── consistency.rs
```

Manufacturing owns its persistence requirements and record semantics.

SQLite and PostgreSQL implementations belong in the existing database adapter infrastructure.

### 61\. Logical manufacturing records

| Record                   | Purpose                                    |
| ------------------------ | ------------------------------------------ |
| Production specification | Approved manufacturing definition          |
| BOM revision             | Versioned material requirements            |
| Formulation revision     | Versioned recipe or formula                |
| Routing revision         | Versioned production operations            |
| Work centre              | Production resource organisation           |
| Production plan          | Approved manufacturing requirements        |
| Production order         | Authorised production commitment           |
| Work order               | Individual production operation            |
| Production confirmation  | Recorded execution evidence                |
| Material reference       | Authoritative inventory movement reference |
| Quality observation      | Inspection or test evidence                |
| Nonconformance           | Recorded production defect                 |
| Genealogy edge           | Input-to-output relationship               |
| Rework order             | Controlled corrective production           |
| Waste record             | Recorded operational loss                  |
| Reconciliation record    | Cross-authority consistency evidence       |

Every authoritative record shall have an appropriate Book scope, identity, revision and provenance.

### 62\. Queries

```text
src/queries/
├── mod.rs
├── production_orders.rs
├── work_orders.rs
├── production_status.rs
├── material_requirements.rs
├── shortages.rs
├── capacity.rs
├── schedule.rs
├── work_in_progress.rs
├── quality.rs
├── traceability.rs
├── production_history.rs
├── exceptions.rs
├── reconciliation.rs
└── pagination.rs
```

Queries shall support bounded streaming, cursor-based pagination, filters and consistent snapshots.

No query may silently truncate results and present them as complete.

### 63\. Operational projections

```text
src/projections/
├── mod.rs
├── production_dashboard.rs
├── factory_status.rs
├── work_centre_status.rs
├── order_progress.rs
├── material_status.rs
├── quality_status.rs
├── capacity_status.rs
├── production_metrics.rs
├── reconciliation_status.rs
└── rebuild.rs
```

Projections must be reconstructable from authoritative records. They must not become competing financial or stock authorities.

### Part XXI — Events and continuous operation

### 64\. Manufacturing events

```text
src/events/
├── mod.rs
├── definitions.rs
├── envelope_reference.rs
├── engineering_events.rs
├── planning_events.rs
├── order_events.rs
├── execution_events.rs
├── material_events.rs
├── quality_events.rs
├── output_events.rs
├── waste_events.rs
├── reconciliation_events.rs
├── event_version.rs
└── validation.rs
```

Proposed event names include:

```text
manufacturing.specification.released
manufacturing.bom.revised
manufacturing.plan.approved
manufacturing.order.created
manufacturing.order.released
manufacturing.operation.started
manufacturing.operation.paused
manufacturing.operation.completed
manufacturing.material.consumption_recorded
manufacturing.batch.completed
manufacturing.quality.inspected
manufacturing.quality.rejected
manufacturing.output.confirmed
manufacturing.waste.recorded
manufacturing.rework.requested
manufacturing.order.reconciled
manufacturing.order.closed
```

Platform Events shall provide event delivery infrastructure.

Consumers must tolerate duplicate delivery, delayed events and supported out-of-order delivery without duplicating business effects.

### Part XXII — Offline-first manufacturing

### 65\. Offline operations

```text
src/offline/
├── mod.rs
├── capabilities.rs
├── local_authority.rs
├── cached_specifications.rs
├── cached_work_orders.rs
├── resource_grants.rs
├── offline_execution.rs
├── offline_observations.rs
├── offline_confirmations.rs
├── pending_operations.rs
├── restrictions.rs
├── expiry.rs
└── validation.rs
```

An individual manufacturer must be able to operate locally without a central server where the local engine is the authoritative Book owner.

In a distributed factory, offline devices shall operate only within their delegated authority.

| Operation                           | Offline treatment                             |
| ----------------------------------- | --------------------------------------------- |
| View cached work orders             | Permitted with freshness indication           |
| Record production observations      | Permitted within authority                    |
| Record labour time                  | Permitted within authority                    |
| Record quality measurements         | Permitted within authority                    |
| Consume reserved materials          | Requires valid local stock authority or grant |
| Allocate shared machinery           | Requires appropriate allocation authority     |
| Release regulated production        | Requires applicable approval evidence         |
| Confirm remote financial commitment | Requires authoritative receipt                |

Offline operation must not permit uncontrolled overselling of materials, duplicate production completion or fabricated financial confirmation.

### 66\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── change_evidence.rs
├── revision_exchange.rs
├── operation_exchange.rs
├── dependency_tracking.rs
├── conflict_classification.rs
├── conflict_resolution.rs
├── duplicate_confirmation.rs
├── stale_specification.rs
├── reconciliation.rs
└── verification.rs
```

The existing offline synchronisation infrastructure shall handle transport and replication.

Manufacturing defines domain-specific conflict semantics.

Last-write-wins must not be used to resolve conflicting material consumption, production confirmations, approved specifications or quality release decisions.

### Part XXIII — Concurrency, distribution and federation

### 67\. Concurrency

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── operation_preconditions.rs
├── resource_claims.rs
├── production_claims.rs
├── duplicate_execution.rs
├── concurrent_confirmation.rs
├── conflict_detection.rs
└── validation.rs
```

Manufacturing must support concurrent production operations across workers, machines, work centres, factories and organisations.

Concurrency guarantees shall include:

* Atomic local state transitions.

* Revision-based conflict detection.

* Idempotent confirmations.

* Prevention of duplicate completion.

* Prevention of conflicting resource assignments.

* Consistent material reservation evidence.

* Durable operation outcomes.

The database and runtime authorities shall supply transaction isolation, locking and execution primitives.

### 68\. Distributed manufacturing

```text
src/distributed/
├── mod.rs
├── facility_partition.rs
├── production_partition.rs
├── authority_assignment.rs
├── remote_operation.rs
├── cross_facility_transfer.rs
├── distributed_order.rs
├── coordination_state.rs
├── partial_failure.rs
└── reconciliation.rs
```

A production order may involve several facilities, each operating independently.

### Production coordination

Shared requirements and authorised assignments

Factory A

Component production

Operational

Factory B

Assembly

Disconnected

Factory C

Packaging

Operational

Illustrative failure isolation: unaffected operations can continue where their dependencies and authority permit.

A failure in one factory must not bring down the entire manufacturing network.

Dependent operations may need to wait, but independent operations shall remain available.

### 69\. Federated manufacturing

```text
src/federation/
├── mod.rs
├── participant_reference.rs
├── manufacturing_agreement.rs
├── delegated_operation.rs
├── external_authority.rs
├── shared_specification.rs
├── shared_production_evidence.rs
├── acceptance.rs
├── trust_evidence.rs
├── disclosure_policy.rs
├── dispute_reference.rs
└── reconciliation.rs
```

Federation shall support independently operated organisations collaborating on manufacturing without surrendering their data sovereignty or financial authority.

Each organisation retains its own Book, security policies and financial commitments.

### Part XXIV — Resilience and recovery

### 70\. Manufacturing resilience

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── interrupted_operation.rs
├── material_shortage.rs
├── equipment_failure.rs
├── power_interruption.rs
├── connectivity_failure.rs
├── partial_completion.rs
├── degraded_operation.rs
├── retry_eligibility.rs
├── isolation.rs
└── continuity.rs
```

Manufacturing must distinguish between a failed request and a request whose outcome is unknown.

An unknown outcome must be reconciled before a potentially duplicative retry.

### 71\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_production.rs
├── incomplete_confirmation.rs
├── missing_inventory_receipt.rs
├── missing_cost_receipt.rs
├── missing_financial_receipt.rs
├── orphaned_operation.rs
├── reconciliation_recovery.rs
├── compensation_request.rs
├── replay_validation.rs
├── projection_rebuild.rs
└── recovery_verification.rs
```

### 71.1 Cross-authority failure handling

Consider a production completion where Inventory successfully receives the finished goods but Accounting becomes temporarily unavailable.

Manufacturing must retain the confirmed inventory receipt and mark the financial processing status as pending or indeterminate, depending on the evidence.

It must not repeat the finished goods receipt simply because financial processing has not completed.

Cross-system workflows shall use durable operation identities, authoritative receipts, reconciliation and approved compensation where necessary. They must not claim distributed atomicity where the underlying systems cannot provide it.

### Part XXV — Security and privacy

### 72\. Manufacturing security

```text
src/security/
├── mod.rs
├── operation_permissions.rs
├── authority_requirements.rs
├── segregation_of_duties.rs
├── specification_protection.rs
├── production_release_control.rs
├── material_issue_control.rs
├── quality_release_control.rs
├── external_evidence_validation.rs
├── replay_protection_requirements.rs
├── security_evidence.rs
└── validation.rs
```

Manufacturing-specific security requirements shall include controlled engineering changes, production release permissions, separation of production and quality approvals, restricted material substitutions and protection of confidential formulations.

The existing Security, Identity, RBAC and ABAC authorities shall make the actual access decisions.

### 73\. Privacy and intellectual property

```text
src/privacy/
├── mod.rs
├── classification_reference.rs
├── formulation_confidentiality.rs
├── engineering_confidentiality.rs
├── supplier_disclosure.rs
├── worker_information.rs
├── selective_disclosure.rs
├── retention_reference.rs
└── export_validation.rs
```

A subcontractor should receive only the specifications, materials and operational information necessary for its authorised work.

Manufacturing shall not require centralised telemetry or external disclosure of confidential production recipes.

### Part XXVI — Internationalisation and interoperability

### 74\. Interoperability

```text
src/interoperability/
├── mod.rs
├── manufacturing_mapping.rs
├── product_mapping.rs
├── material_mapping.rs
├── unit_mapping.rs
├── routing_mapping.rs
├── order_mapping.rs
├── batch_mapping.rs
├── quality_mapping.rs
├── traceability_mapping.rs
├── compatibility.rs
└── validation.rs
```

Manufacturing shall support interoperability with existing enterprise resource planning systems, manufacturing execution systems, product lifecycle management systems, laboratory systems and industrial equipment platforms.

External connectors and protocol implementations belong to Platform Integrations.

### 75\. Global manufacturing support

The crate shall support different languages, currencies, measurement systems, jurisdictions, time zones, industrial practices and working calendars.

Manufacturing must not assume:

* A five-day working week.

* An eight-hour working day.

* A particular measurement system.

* A single factory currency.

* Continuous electricity availability.

* Continuous internet connectivity.

* A fixed manufacturing industry.

* A particular regulatory framework.

Shared internationalisation, currency, calendar, units and jurisdiction infrastructure shall provide the underlying definitions.

### 76\. Migration

```text
src/migration/
├── mod.rs
├── source_mapping.rs
├── specification_mapping.rs
├── bom_mapping.rs
├── routing_mapping.rs
├── work_centre_mapping.rs
├── open_order_mapping.rs
├── wip_mapping.rs
├── batch_mapping.rs
├── quality_history_mapping.rs
├── genealogy_mapping.rs
├── validation.rs
└── reconciliation.rs
```

Migration shall support paper production records, spreadsheets and external manufacturing systems.

Multimodal handles extraction. Data handles migration pipelines. Manufacturing validates manufacturing-specific records and their relationships.

Opening WIP must be reconciled with Inventory, Costing and Accounting rather than being imported as an unsupported financial balance.

### Part XXVII — Diagnostics and verification

### 77\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── health.rs
├── production_health.rs
├── planning_health.rs
├── material_health.rs
├── quality_health.rs
├── integration_health.rs
├── reconciliation_health.rs
├── resource_usage.rs
└── diagnostic_report.rs
```

### 78\. Verification

```text
src/verification/
├── mod.rs
├── invariant_verification.rs
├── specification_verification.rs
├── bom_verification.rs
├── routing_verification.rs
├── production_verification.rs
├── material_verification.rs
├── quantity_verification.rs
├── genealogy_verification.rs
├── quality_verification.rs
├── cost_evidence_verification.rs
├── financial_reference_verification.rs
├── recovery_verification.rs
└── independent_verification.rs
```

Independent verification shall be capable of reconstructing the production history and confirming that referenced inventory and financial outcomes agree with the recorded manufacturing evidence.

### Part XXVIII — Core domain model

### 79\. Proposed primary types

```text
ManufacturingContext
ProductionSpecification
SpecificationRevision
BillOfMaterials
BomRevision
BomComponent
Formulation
FormulationRevision
ProductionRouting
RoutingOperation
WorkCentre
ProductionResource
CapacityRequirement
ProductionPlan
MaterialRequirement
ProductionSchedule
ProductionOrder
WorkOrder
ProductionConfirmation
MaterialConsumptionEvidence
ProductionBatch
ProductionOutput
WorkInProgressState
QualitySpecification
InspectionResult
Nonconformance
GenealogyEdge
WasteRecord
ReworkOrder
ProductionEvidence
AuthorityReceipt
ReconciliationRecord
```

Types shall use strongly typed identifiers, validated quantities, explicit units, versioned specifications and authoritative references.

Raw JSON payloads should be converted into validated domain types at the appropriate boundary.

### 80\. Illustrative production order model

```rust
pub struct ProductionOrder {
    pub id: ProductionOrderId,
    pub book: BookReference,
    pub organisation: OrganisationReference,
    pub facility: FacilityReference,
    pub product: ProductReference,
    pub specification: SpecificationRevisionReference,
    pub routing: RoutingRevisionReference,
    pub planned_quantity: Quantity,
    pub status: ProductionOrderStatus,
    pub revision: Revision,
}
```

This is a conceptual interface, not verified compilable repository code. Shared types must be reconciled with their existing authoritative definitions.

### 81\. Numerical correctness

Manufacturing shall distinguish:

| Quantity type         | Examples                             |
| --------------------- | ------------------------------------ |
| Discrete quantities   | Components and finished units        |
| Physical measurements | Kilograms, litres, metres            |
| Process measurements  | Pressure, temperature, concentration |
| Time measurements     | Labour hours, machine hours          |
| Monetary amounts      | Material and production costs        |
| Ratios                | Yield, efficiency and utilisation    |

Monetary amounts must use Vimbai's authoritative exact monetary representation.

Physical quantities shall use appropriate validated precision and unit semantics. Scientific sensor measurements may require explicitly modelled uncertainty.

The six-decimal financial wire convention must not be treated as a universal precision limit for physical measurements or internal calculations.

### Part XXIX — Configuration and documentation

### 82\. Configuration structure

```text
config/
├── profiles/
│   ├── discrete/
│   ├── process/
│   ├── batch/
│   ├── continuous/
│   └── hybrid/
├── policies/
│   ├── production/
│   ├── materials/
│   ├── quality/
│   ├── scheduling/
│   └── offline/
├── industry_profiles/
│   ├── food/
│   ├── textiles/
│   ├── automotive/
│   ├── electronics/
│   ├── construction_materials/
│   ├── pharmaceuticals/
│   └── general/
└── README.md
```

These are manufacturing-specific configuration resources, not another general capability pack or configuration distribution system.

### 83\. Schema structure

```text
schemas/
├── engineering/
├── bill_of_materials/
├── formulations/
├── routings/
├── production_orders/
├── work_orders/
├── production_evidence/
├── quality/
├── traceability/
├── configuration/
└── events/
```

Public API contracts must remain reconciled with Vimbai's existing root contract infrastructure.

### 84\. Documentation structure

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── ownership-boundaries.md
│   ├── dependency-rules.md
│   ├── domain-model.md
│   ├── lifecycle-model.md
│   └── consistency-model.md
├── engineering/
│   ├── specifications.md
│   ├── bill-of-materials.md
│   ├── formulations.md
│   └── routings.md
├── planning/
│   ├── demand.md
│   ├── mrp.md
│   ├── capacity.md
│   └── scheduling.md
├── execution/
│   ├── production-orders.md
│   ├── work-orders.md
│   ├── material-consumption.md
│   └── production-completion.md
├── quality/
│   ├── inspection.md
│   ├── nonconformance.md
│   └── traceability.md
├── financial-integration/
│   ├── costing.md
│   ├── accounting.md
│   └── reconciliation.md
├── operations/
│   ├── offline.md
│   ├── distributed.md
│   ├── federation.md
│   ├── resilience.md
│   └── recovery.md
├── security/
├── interoperability/
├── migration/
├── testing/
├── decisions/
└── components/
    └── README.md
```

Every implemented source file shall have corresponding engineering documentation covering its purpose, ownership, inputs, outputs, invariants, dependencies, security implications, failure semantics and verification requirements.

The component documentation index should be checked automatically to prevent undocumented production modules.

### Part XXX — User experience

### 85\. Manufacturing workspace

Manufacturing should appear within applicable Book contexts rather than being imposed on every Vimbai user.

The interface shall adapt to the scale and complexity of the user's manufacturing activities.

### Manufacturing

Illustrative company workspace

Active orders

### 24

Units produced today

### 1,280

Material shortages

### 3

Quality pass rate

### 98.4%

### Production overview

Assembly line A

82%

Packaging line

65%

Component production

94%

Production

Planning

Materials

Quality

Traceability

Costs

Equipment

Reports

Engineering

Conceptual interface using synthetic data, not a screenshot of an existing implementation.

### 86\. Simplified manufacturing mode

A household or sole trader should not need to understand enterprise manufacturing terminology.

For example, a baker may only need to select a product, enter the quantity to produce, confirm ingredients consumed, record finished output and review production costs.

Behind that simplified interface, the same manufacturing and financial authorities shall operate.

### Part XXXI — Testing and engineering assurance

### 87\. Test directory structure

```text
tests/
├── unit/
│   ├── engineering/
│   ├── bom/
│   ├── formulations/
│   ├── routings/
│   ├── planning/
│   ├── scheduling/
│   ├── execution/
│   ├── quality/
│   └── traceability/
├── property/
│   ├── quantity_conservation.rs
│   ├── bom_consistency.rs
│   ├── deterministic_planning.rs
│   ├── lifecycle_invariants.rs
│   └── idempotency.rs
├── integration/
│   ├── inventory/
│   ├── costing/
│   ├── accounting/
│   ├── procurement/
│   ├── sales/
│   └── projects/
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

The test harness shall explicitly register and execute nested suites; directory presence alone does not ensure Cargo discovers every test.

### 88\. Benchmark structure

```text
benches/
├── bom_explosion.rs
├── material_requirements.rs
├── capacity_planning.rs
├── production_scheduling.rs
├── production_confirmation.rs
├── concurrent_execution.rs
├── genealogy_traversal.rs
├── quality_processing.rs
├── reconciliation.rs
└── large_factory.rs
```

Benchmarks must cover resource-constrained mobile devices, local workstations, self-hosted servers and distributed manufacturing deployments.

Performance targets shall be measurable and tied to documented hardware, workload and consistency guarantees.

### 89\. Verification evidence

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

Evidence must be reproducible, attributable to a specific commit and free of confidential production information.

### Part XXXII — Mandatory manufacturing invariants

### 90\. Core invariants

| ID      | Mandatory invariant                                                |
| ------- | ------------------------------------------------------------------ |
| MFG-001 | Every authoritative production record has a valid Book scope.      |
| MFG-002 | Organisations cannot access unauthorised production records.       |
| MFG-003 | Released specifications retain their historical revision.          |
| MFG-004 | Invalid BOM cycles are rejected.                                   |
| MFG-005 | Material quantities have valid measurement semantics.              |
| MFG-006 | Unit conversions must be dimensionally valid.                      |
| MFG-007 | Production plans do not create physical stock.                     |
| MFG-008 | Production orders require valid specifications.                    |
| MFG-009 | Invalid lifecycle transitions are rejected.                        |
| MFG-010 | Material consumption requires authoritative evidence.              |
| MFG-011 | Shared inventory cannot be consumed twice.                         |
| MFG-012 | Production confirmations are idempotent.                           |
| MFG-013 | Duplicate events cannot duplicate production effects.              |
| MFG-014 | Production completion cannot fabricate inventory receipts.         |
| MFG-015 | Quality rejection remains historically traceable.                  |
| MFG-016 | Quality holds require authorised release.                          |
| MFG-017 | Rework preserves original production evidence.                     |
| MFG-018 | Waste is explicitly recorded and classified.                       |
| MFG-019 | Genealogy relationships reference valid records.                   |
| MFG-020 | Batch splitting preserves traceability.                            |
| MFG-021 | Batch merging preserves traceability.                              |
| MFG-022 | Subcontracted operations retain external evidence.                 |
| MFG-023 | Resource assignments respect applicable constraints.               |
| MFG-024 | Unknown measurements are not silently treated as zero.             |
| MFG-025 | Production quantities cannot be silently overwritten.              |
| MFG-026 | Monetary arithmetic uses authoritative exact types.                |
| MFG-027 | Manufacturing does not independently value inventory.              |
| MFG-028 | Manufacturing does not independently post journals.                |
| MFG-029 | Costing remains authoritative for production cost calculations.    |
| MFG-030 | Accounting remains authoritative for financial recognition.        |
| MFG-031 | Ledger Core remains the sole financial commitment authority.       |
| MFG-032 | Unconfirmed financial outcomes remain distinguishable.             |
| MFG-033 | Recovery cannot duplicate committed effects.                       |
| MFG-034 | Offline operations respect delegated authority.                    |
| MFG-035 | Synchronisation cannot erase production history.                   |
| MFG-036 | Concurrent updates detect conflicting revisions.                   |
| MFG-037 | Failed facilities do not disable independent facilities.           |
| MFG-038 | External equipment observations are validated.                     |
| MFG-039 | Administrative release cannot override physical safety interlocks. |
| MFG-040 | Confidential specifications require appropriate access authority.  |
| MFG-041 | Historical policy versions remain reproducible.                    |
| MFG-042 | Simulated production cannot become actual production implicitly.   |
| MFG-043 | Cancelled orders preserve existing consumption evidence.           |
| MFG-044 | Corrections retain their original record references.               |
| MFG-045 | Projections remain reconstructable.                                |
| MFG-046 | Queries cannot silently omit records.                              |
| MFG-047 | No arbitrary business capacity ceilings are hardcoded.             |
| MFG-048 | Resource protection limits are configurable.                       |
| MFG-049 | Reconciliation discrepancies remain visible.                       |
| MFG-050 | Independent verification is supported.                             |

### Part XXXIII — Implementation sequence

### 91\. Recommended implementation stages

| Stage | Deliverable                                         |
| ----- | --------------------------------------------------- |
| 1     | Repository governance and dependency reconciliation |
| 2     | Manufacturing authority contract                    |
| 3     | Crate registration and foundations                  |
| 4     | Book-scoped context                                 |
| 5     | Manufacturing policies                              |
| 6     | Engineering specifications                          |
| 7     | Specification revisions                             |
| 8     | Bill of materials                                   |
| 9     | BOM validation and explosion                        |
| 10    | Production routings                                 |
| 11    | Facilities and work centres                         |
| 12    | Basic production orders                             |
| 13    | Work orders                                         |
| 14    | Inventory integration                               |
| 15    | Material reservations and issues                    |
| 16    | Production execution                                |
| 17    | Finished goods completion                           |
| 18    | Costing integration                                 |
| 19    | Accounting integration                              |
| 20    | End-to-end financial reconciliation                 |
| 21    | Basic operational queries                           |
| 22    | Quality inspections                                 |
| 23    | Production genealogy                                |
| 24    | Waste and rework                                    |
| 25    | Batch manufacturing                                 |
| 26    | Formulations                                        |
| 27    | Continuous manufacturing                            |
| 28    | Demand management                                   |
| 29    | Material requirements planning                      |
| 30    | Capacity planning                                   |
| 31    | Advanced scheduling                                 |
| 32    | Subcontract manufacturing                           |
| 33    | Tooling and workforce coordination                  |
| 34    | Maintenance coordination                            |
| 35    | Environmental integration                           |
| 36    | Industrial integration                              |
| 37    | Manufacturing intelligence                          |
| 38    | Simulation                                          |
| 39    | Offline execution                                   |
| 40    | Synchronisation                                     |
| 41    | Concurrency verification                            |
| 42    | Distributed manufacturing                           |
| 43    | Federation                                          |
| 44    | Resilience and recovery                             |
| 45    | Security and privacy verification                   |
| 46    | Migration and interoperability                      |
| 47    | User interface integration                          |
| 48    | Cross-backend conformance                           |
| 49    | Performance and scale verification                  |
| 50    | Independent readiness assessment                    |

Security, transaction correctness, idempotency and recovery must be implemented from the first production-capable vertical slice. Their later verification stages do not justify postponing those guarantees.

### 92\. First end-to-end vertical slice

The first usable implementation should demonstrate:

1

Register a product through Catalogue

2

Define an approved bill of materials

3

Create and release a production order

4

Reserve and consume raw materials through Inventory

5

Record manufacturing operations

6

Confirm finished goods through Inventory

7

Determine production costs through Costing

8

Recognise financial consequences through Accounting

9

Commit through Ledger Core

10

Reconcile and display the completed production order

This vertical slice must work correctly before advanced manufacturing functionality is expanded.

### Part XXXIV — D4 readiness requirements

### 93\. Proposed acceptance gates

The following is an engineering checklist for the proposed design, not a claim that any of these gates have already passed.

### Manufacturing readiness checklist

### 0/40

0% manually marked complete. This checklist does not run repository tests.

Repository dependency rules reconciled

Manufacturing ownership contract approved

Safe Rust requirements enforced

No duplicated financial authority

No duplicated inventory authority

No duplicated costing authority

Book and organisation isolation verified

Manufacturing domain types validated

Specification revision integrity verified

BOM cycle detection verified

Material requirements planning verified

Capacity and scheduling constraints verified

Production lifecycle verified

Inventory integration verified

Costing integration verified

Accounting integration verified

Ledger commitment references verified

Continuous financial processing verified

Production genealogy verified

Quality release controls verified

Waste and rework verified

Exact monetary handling verified

Physical quantity correctness verified

Idempotency verified

Concurrency verified

Offline operation verified

Synchronisation conflicts verified

Distributed failure isolation verified

Federated authority boundaries verified

Crash recovery verified

Cross-authority reconciliation verified

Security and privacy verified

SQLite conformance verified

PostgreSQL conformance verified

Performance benchmarks completed

Migration correctness verified

Public contracts reconciled

Per-file documentation completed

Independent verification completed

D4 assessment approved

Copy checklist

Reset

### Part XXXV — Final architectural requirements

### 94\. Manufacturing scalability

The same Manufacturing crate shall support:

| Deployment scale  | Intended operation                    |
| ----------------- | ------------------------------------- |
| Individual        | One person producing goods            |
| Household         | Shared household production           |
| Sole trader       | Small workshop                        |
| Community         | Cooperative production                |
| Small company     | Multiple workers and machines         |
| Medium enterprise | Multiple production lines             |
| Large enterprise  | Multiple factories                    |
| Multinational     | Distributed international production  |
| Federation        | Independent cooperating manufacturers |

Scaling shall not require rewriting the manufacturing business logic for each deployment size.

Runtime, persistence, resource allocation and operational topology may adapt while manufacturing invariants remain consistent.

### 95\. Final authority statement

Catalogue defines what can be produced. Manufacturing defines how it is produced. Inventory records the physical movement of resources. Costing determines production costs. Accounting determines financial recognition. Ledger Core preserves financial truth.

Manufacturing shall become Vimbai's universal production management and execution infrastructure without becoming another ERP inside Vimbai.

It should provide the manufacturing-specific capabilities of:

* Manufacturing Execution Systems (MES).

* Material Requirements Planning (MRP).

* Manufacturing Resource Planning (MRP II).

* Advanced Planning and Scheduling (APS).

* Manufacturing engineering management.

* Manufacturing quality control.

* Production genealogy and traceability.

* Shop-floor management.

* Production performance management.

All these capabilities shall share one consistent manufacturing domain and integrate with Vimbai's existing authorities.

### 96\. Repository verification status

The repository inspection established that Manufacturing is a genuinely missing domain at the pinned commit and identified existing functionality that must be reused rather than duplicated.

However, the complete neighbouring design documents, all source files, workspace consumers and governance requirements have not yet been exhaustively reconciled. The directory structure, package name, event contracts and implementation sequence above are proposed architectural decisions.

No repository files were modified, no pull request was created, and no compilation or conformance tests were executed. D4 readiness therefore remains a target, not a verified achievement.

The intended result is a powerful, secure, resilient, offline-first and internationally adaptable manufacturing infrastructure that serves everyone from a household producer to a multinational industrial organisation while preserving Vimbai's single financial truth.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md:1049](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/manufacturing/MANUFACTURING-DESIGN.md#L1049).

Observed source: Pinned master declares Manufacturing work orders. Historical archive extensions are ordinary civilian administrative planning, work-report and independently evidenced stock/cost handoff contracts only; quoted counts are historical proposed coverage, not current runtime or readiness. No process parameters, methods or equipment commands are admitted.

Required boundary: An ordinary stationery work report keeps reported completion quantity, separately reviewed quality outcome and independently accepted Inventory receipt reference independent. An amended work-report edition is not a physical execution command and may not change earlier receipt history. No process instruction, control, stock or ledger action follows documentary reconciliation.

**File-specific proposed acceptance (NotRun):** Fictional stationery work-report J@1 records ten completed, eight independently reviewed quality-admitted, seven separately confirmed Inventory accepted. Reader shows each count and pending remainder independently; J@2 amended note cannot alter J@1 receipt identity, trigger inventory or post financial effects.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns proposed manufacturing execution and process evidence.

## Does not own

This file does not own source receipts, cash movement or durable effects belonging to another owner.

## Invariants

Revision 62 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): The master separates work, quality, inventory and costing integration.

Proposed qualified behavior: Bind order and material intent to approved BOM; wait on qualified output and cost lineage before complete close; no finance writes owned here.

Revision 61 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): The pinned Manufacturing area has a design without a crate manifest.

Proposed qualified behavior: Use exact material issue, expected yield, actual outputs and scrap/quarantine ownership separately; no finished goods proof from a planned bill of materials.

Revision 52 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): Manufacturing directory is design-only at the pin; costing math lives elsewhere.

Proposed readiness behavior: Freeze route/BOM and authorised lot edges; job completion alone cannot accept units, clear WIP or post costs.

Revision 30 source observation at 2187ba166dcc (blob 55b54e11898dc4fe9de2bc1bf1caa86ee7ddf6c2): The pinned Manufacturing directory contains this design and no Rust implementation files. Existing costing calculators are not work-order execution.
Proposed protected behavior: Freeze work-order revision, BOM, routing, facility, quantity units and acceptance policy. Production reports output and scrap; Inventory independently owns accepted quantity and issues; Costing owns allocations; Accounting owns treatment. No calculator or report label completes production, accepts inventory or posts a journal.

## Integration

```text
authorized production facts and owner receipts
   ↓
scoped work and costing boundary
   ↓
authorized operational and financial readers
```

## Scalability

No semantic limit is imposed on eligible job, item or lot counts or quantity precision. Bound staging using explicit budgets.

## Determinism

Freeze source and method versions, and order by stable scoped IDs.

## Resource safety

Use Safe Rust and bounded native concurrency. Never delete owner evidence when abandoning staging.

## Errors

Distinguish refused, unavailable, incomplete, conflict and unknown outcomes.

## Serialization

Encode scoped order or job identities, exact quantities and units, source versions and independent owner receipts.

Encode scoped item/location/owner and source identity, exact units and cut; keep physical, commercial and financial effect classes distinct.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Keep exact lot/component quantities, accepted yield, WIP position, revision predecessors and external owner receipts in distinct records.

## Testing

Proposed acceptance IDs PMX06, PMX07, PMX08, PMX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs STX01, STX06, STX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP01, OP02, OP03, OP04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs MF01, MF02, MF03, MF04, MF05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---



### Revision 30: work-order evidence through exact cost allocation

1. Freeze approved Book, facility, work order, bill of materials, routing,
   eligible planned output, measurement units and acceptance policy. A change
   after commitment creates a new reviewed revision and reconciles
   outstanding reservations; do not silently revise already issued items.
2. Reserve availability separately from actual stock issue. Each issue or
   return references exact lot, location, quantity, unit, work order and
   expected inventory revision. Require accepted time and evidence for labor
   or other directly incurred charges. No estimated input counts as actual.
3. Record output as reported, then qualify each Inventory disposition
   independently: saleable, quarantined, scrap or remaining WIP. Freeze
   job-cost cut, approved allocation method and currency. Opening WIP plus
   eligible incurred material, labor and overhead equals approved finished
   cost, scrap or other classified loss, and closing WIP. Use exact Money and
   a named residual rule. No verified good quantity means unit cost
   unavailable, not a zero-value finished item.
4. Require approved accounting treatment and a current period fence before
   recognizing inventory value or special losses. Ledger Services verifies
   actual durable receipt; job closing, accepted inventory, supplier payment
   and recognized COGS are separate facts. A cost projection cannot bridge
   a missing owner outcome.
5. Claim operation identity against the scoped immutable input digest and
   expected revision. Equal completed requests get original receipt and
   conflicting requests stop. If the owner outcome is Unknown, don't rewrite
   totals or replay under another identity. Recover old projections from
   the committed source and treat late correction as an additive,
   independently approved event.
6. Implement capability gates before enabling work-order execution. The
   pinned Manufacturing directory is design-only; existing job costing and
   stock adjustment paths remain usable with their actual compatibility
   semantics. Do not present their responses as native production receipts.


---

### Revision 52: operational readiness and evidence handoff

**Admission and identity.** Bind trusted tenant/Book, facility, location, asset or component, order/job/leg, expected revision and original operation identifier. Jobs freeze approved route/BOM revision, input lot IDs, quantity units and conversion evidence. An operation uses checked exact decimal quantities and time/measurement evidence; capacity budgets limit resource use, not conceptual scale. Plan consumption is never physical issue. Only Inventory approves scoped lot quantity transitions, and distinct custody evidence identifies in-transit, physically received, accepted, quarantined or returned goods. Reports identify separate quantities and do not collapse missing, invalid or withheld measurements into zero.

**Lifecycle.** For production, reserve → issue → report outputs → disposition → cost → recognize each qualify separately. Reconcile input/output using defined losses, unit transformations and signed adjustments; do not require unphysical equality across units. A finished unit joins eligible inventory only after accepted inspection and owner quantity receipt. Stable calculations use accepted quantities, explicit overhead sources and a deterministic residual rule; preserve scrap and WIP rather than defaulting unit cost on zero output. Logistics binds receiver-side acceptance by shipment/line/leg, allowing partial acceptance without conflating it with title or settlement. Bill and payment are separate; Vimbai records but never sends funds.

**Equipment and close.** Link a maintainable component to financial asset without making them identical. Preventive candidate identity binds equipment, plan revision and qualifying operation/threshold, including meter generation lineage; repeated measurements and meter changes cannot duplicate it. Preserve old measurements, clear meter rollover/offset through approved evidence, and qualify consumed parts/labour separately. Completed work is not inspection or authorised return-to-service. Carrying value, amortisation and disposal remain financial interpretations. Compute candidate costs with source versions; Accounting approval and owner posting receipt are separate. Apply no next effect from a timeout: query original scoped owner key, repair projection rather than replaying mutation under a new key. Verify authorized stock, scope, amounts and receipt coverage before recovery or rollout. OP01–OP12 are proposed acceptance, not evidence of active implementation.


### Revision 62: independent procurement and production proofs

These are proposed owner contracts; marked planned Rust paths are named in the pinned master designs and contain Markdown only. Preserve existing Payables, Inventory-compatibility and Accounting behaviors for old consumers. Do not infer validated production or procurement implementation from these files.

#### Scoped records and transitions

- OrderEdition binds tenant/Book, supplier and active purpose/grant, approved commercial terms and deadline, immutable line IDs, quantities in typed exact unit, packaging/FX policy and independent Budgeting authority. ReceiptAssociation links the original supplier shipment and scoped Inventory owner receipt. It separately stores physically received, accepted, quarantined, rejected and outstanding with independent criteria/approval attestations. Commercial acceptance is not stock creation, determination of liability, payment or accounting.
- PurchaseMatch pins distinct order, receiving/acceptance and invoice editions and source cut. Open a mismatch when price, quantity, currency or ownership is uncertain. If USD 22.50 of a USD 25 bill has qualified evidence, retain USD 2.50 in an explicit discrepancy, no payment proof. Authorized partial matching alone affects only this match record. On partial vendor return of 2 out of 3 eligible units, preserve the remaining unit; refund, commercial credit and posting require separate owner receipts.
- WorkOrder seals effective BOM, route, facility, acceptance criteria and planned quantities. Release references actual Inventory reservations and qualified rights, not stock forecasts. Manufacturing requests exact material issue, Inventory commits stock effect under current eligibility and authenticates its receipt. Consumption observations and provisional backflush estimates are distinct. A changed BOM makes a reviewed successor; original job execution stays pinned. Production records exact output, lot, holds and WIP. Machine completion is not a quality receipt and cannot make held stock saleable.
- CostBasis pins qualified original issues, method, unit, currency, authorized scope and accepted output evidence. Ten issued units with six finished, one scrap and three WIP preserve independent physical facts under a compatible unit. A qualified illustrative cost allocation of USD 35 might assign USD 24.50, 7.00 and 3.50 only under its approved cost basis. Costing owns allocation; Accounting and authoritative Ledger receipt separately determine durable financial effect. No design or operation implies the product holds or moves money.

#### Commit, recovery, and cutover

Use separate durable operation identity and type-specific expected revisions for supplier issuance, acceptance, material release and close. Use Safe Rust, checked Money/quantity and bounded completion cursors. Recheck authority, scope and actual eligible remaining quantity at each write fence. No locks held over remote provider reads; do not treat a remote acknowledgment as a local commit. Original scoped ID/digest identifies uncertain effect during restart. Replay only same intent; conflicts/refusals create no additional external effects. Confirm scoped destination and permission before any authorized external communication or release. Preserve prior receipts and source hashes even when the user-visible order changes.

Retain historical BOM, quality, supplier and accounting basis at cutover. Reconcile identities, issue/output quantities, original source order lineage, receipt/expiry/condition, and exact costs by recognized source and currency. Unknown/unmatched prerequisite blocks the affected scope, leaving source writer active or marking a safe hold. Equal totals cannot pass missing evidence. The proposed PMX cases are **NotRun**, and passing existing Rust tests does not certify planned modules or authorize deployment.


#### Revision 86: Routing, quality, output and recovery boundaries

**Status:** planned; MC86 cases NotRun. Manufacturing is design-only at the verified pin.

- Hold approved routing as immutable operation DAG with exact resources, calendar, inspections and dependency editions. Use one expected version and commit boundary for shared overlapping capacity with original operation outcome. Two two-hour requests cannot both reserve a three-hour same-machine window. Normalize qualified maintenance/deadtime to a union of scoped intervals so duplicate evidence does not subtract time twice. Replace only qualified new route and resource capacity; older evidence remains history.
- Distinguish produced, quality-admitted, held, damaged, Inventory received and financial status. If ten items are produced, eight pass inspection and Inventory receives seven, keep the other quality-admitted item pending, and two quarantined. Maintain exact units and canonical lot relationships through split/merge, rejection and rework; tested successor does not change original rejection. Inspect scope and current configuration before quality releases. Any unverifiable recall genealogy remains incomplete and must not be labeled safe or empty.
- Mutations must durably save original scoped operation, material digest, applicable native quantities and receipt together where owner supports atomicity. For cross-owner outcomes, keep original correlation and qualified receipts distinct. Never resolve uncertain backflush/issue by sending a fresh stock request. Reconcile exact domain IDs, output relationships and witnessed units during staged migration. Manufacturing does not write Inventory or accounting ledger, certify external compliance, or control equipment. Keep private source proof separately authorized even when reports expose scoped totals.

## Ownership

This section owns the Rev132 Manufacturing ordinary civilian planning, work orders, material lineage, administrative execution and independently evidenced stock handoffs design extension.

## Does not own

This extension does not own live vehicle control, authoritative operating permissions, funds custody or accounting.

## Invariants

This revision adds 285 contracts beside planned Rust paths and one acceptance specification. 379 of 835 checked planned Manufacturing Rust paths remain without a companion or tracked implementation. Original design and existing companions remain byte-preserved.

## Integration

```text
pinned Manufacturing operating plan and qualified evidence
   ↓
Rev132 Manufacturing design and acceptance
   ↓
implementers
```

## Scalability

No semantic limit is imposed on valid records; use scoped and bounded work budgets instead.

## Determinism

Use immutable editions, explicit civil time resolution and qualified outcome receipts.

## Resource safety

Use safe Rust; no runtime modules or workflow changes are part of this archive.

## Errors

Separate candidate, authorization, commitment, execution and financial evidence; retries cannot invent outcomes.

## Serialization

Use versioned typed IDs, time, units, receipt kind and precision. Do not alter existing wire formats.

## Testing

See [MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md](MANUFACTURING-PLANNING-AND-EXECUTION-ACCEPTANCE-132.md) for nine proposed unrun cases.

## Ownership

This section owns the Rev133 Manufacturing ordinary civilian quality records, administrative metadata, cross-crate evidence, costing and reconciliation design extension.

## Does not own

This extension does not own live vehicle control, authoritative operating permissions, funds custody or accounting.

## Invariants

This revision adds 379 contracts beside planned Rust paths and one acceptance specification. All 835 distinct planned Manufacturing Rust paths in the checked inventory now have coverage. Restricted formulation, process-control and related paths are administrative metadata-only contracts, not designs for physical procedures or actuation. Original design and existing companions remain byte-preserved.

## Integration

```text
pinned Manufacturing operating plan and qualified evidence
   ↓
Rev133 Manufacturing design and acceptance
   ↓
implementers
```

## Scalability

No semantic limit is imposed on valid records; use scoped and bounded work budgets instead.

## Determinism

Use immutable editions, explicit civil time resolution and qualified outcome receipts.

## Resource safety

Use safe Rust; no runtime modules or workflow changes are part of this archive.

## Errors

Separate candidate, authorization, commitment, execution and financial evidence; retries cannot invent outcomes.

## Serialization

Use versioned typed IDs, time, units, receipt kind and precision. Do not alter existing wire formats.

## Testing

See [MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md](MANUFACTURING-QUALITY-AND-HANDOFFS-ACCEPTANCE-133.md) for eight proposed unrun cases.
