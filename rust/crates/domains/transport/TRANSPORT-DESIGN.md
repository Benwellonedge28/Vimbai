**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI TRANSPORT

### Comprehensive domain architecture and engineering design specification

Target document: `TRANSPORT-DESIGN.md`

Vimbai Transport shall become a universal transportation, mobility, fleet and logistics operations domain capable of supporting an individual operating one kombi, a household operating vehicles, a small courier business, a national railway operator, an airline, a maritime transportation company or a multinational transportation network.

It shall support the complete transportation operational lifecycle, from demand and service planning through reservations, dispatch, transportation execution, delivery, reconciliation and continuous financial processing.

Transport shall remain an operational domain. It must not become another accounting system, financial ledger, payment processor, inventory engine, security engine or general-purpose runtime.

| Specification                   | Definition                                        |
| ------------------------------- | ------------------------------------------------- |
| Target directory                | rust/crates/domains/transport/                    |
| Proposed package                | vimbai_service_transport                          |
| Architectural layer             | Domain                                            |
| Master design                   | TRANSPORT-DESIGN.md                               |
| Normative contract              | TRANSPORT-CONTRACT.md                             |
| Target readiness                | D4                                                |
| Implementation                  | Safe Rust                                         |
| Architecture                    | Modular, offline-first, distributed, federated    |
| Deployment                      | Local, self-hosted, cloud and hybrid              |
| Operational authority           | Transport                                         |
| Commercial offering authority   | Catalogue                                         |
| Financial recognition authority | Accounting                                        |
| Financial commitment authority  | Ledger Core                                       |
| Scalability                     | Individual resources to international networks    |
| Business limits                 | No arbitrary hardcoded ceilings                   |
| Design status                   | Proposed, subject to architectural reconciliation |

### PART I — Repository verification

### 1\. Actual repository status

I accessed the Vimbai repository through the Mukandara Repository Manager again before rewriting this design.

The repository snapshot returned during this inspection is:

```text
334d4cda4484029fcb7ffbea7570813c8f456b80
```

[View the inspected Vimbai repository](https://github.com/Benwellonedge28/Vimbai/tree/334d4cda4484029fcb7ffbea7570813c8f456b80)

The request for:

```text
rust/crates/domains/transport/
```

returned:

```text
directory_missing:
The directory does not exist at this commit.
```

The inspected workspace manifest also does not register Transport or Catalogue as workspace members.

Therefore, this specification proposes a new Transport crate integrated into the existing Vimbai architecture, rather than falsely describing proposed files as existing implementation.

### 2\. Verified existing components

The inspected `rust/Cargo.toml` confirms the existence of workspace members including:

```text
rust/crates/
├── common/
├── application/
├── adapters/
│   ├── database/
│   ├── gateway/
│   └── wire/
├── kernel/
│   ├── ledger-core/
│   └── ledger-services/
├── domains/
│   ├── accounting/
│   ├── assets/
│   ├── automation/
│   ├── analytics/
│   ├── audit/
│   ├── banking/
│   ├── budgeting/
│   ├── compliance/
│   ├── costing/
│   ├── data/
│   ├── finance/
│   ├── identity/
│   ├── invoicing/
│   ├── multimodal/
│   ├── payables/
│   ├── payments/
│   ├── payroll/
│   ├── receivables/
│   ├── reporting/
│   ├── security/
│   ├── taxation/
│   ├── treasury/
│   └── workflow/
└── platform/
    ├── access-control/
    ├── admin/
    ├── alerts/
    ├── cache/
    ├── documents/
    ├── events/
    ├── identity/
    ├── integrations/
    ├── notifications/
    ├── offline-sync/
    ├── tenancy/
    └── webhooks/
```

This is a relevant subset of the verified workspace, not its entire contents.

The Assets module declarations confirm existing fixed asset registration, depreciation, inventory valuation, lease termination, disposals, revaluation and related financial asset functionality.

The Payments crate explicitly states:

> Vimbai is a record-keeping system and never moves money.

Transport must preserve this principle.

### 3\. Repository governance

The inspected root `AGENTS.md` requires financial correctness, architectural consistency, explicit responsibility ownership, security, privacy, offline-first operation, determinism, database neutrality, resilience, accessibility, internationalisation and technological independence.

This design shall be subordinate to that constitution and accepted architectural decisions.

In particular, transportation-specific functionality must not introduce hardcoded industry profiles that conflict with ADR-014. Transportation capabilities shall be represented through generic operational primitives, configurable constraints and authorised data definitions.

Any conflicting architectural decision must be resolved explicitly before implementation.

### 4\. Existing implementation reconciliation

Further source inspection at the same pinned commit establishes the following:

| Existing source               | Verified functionality                                                     |
| ----------------------------- | -------------------------------------------------------------------------- |
| assets/src/lib.rs             | Asset registration, depreciation, amortisation, disposal and valuation     |
| assets/src/inventory.rs       | FIFO, LIFO and weighted-average inventory valuation                        |
| costing/src/lib.rs            | Job costing, product costing, process costing, overhead absorption and CVP |
| payroll/src/lib.rs            | Benefits administration                                                    |
| payments/src/lib.rs           | Noncustodial POS and payment observations                                  |
| platform/documents/src/lib.rs | Book-scoped document records and content references                        |
| security/src/lib.rs           | Zero-trust policies and access decisions                                   |
| common/src/lib.rs             | Shared money, currency, date, clock, identifier and hashing primitives     |

### Important implementation findings

The existing inventory valuation implementation uses `f64` for quantities and monetary calculations. Transport must not reproduce this arithmetic for authoritative financial operations.

The existing inventory valuation implementation also does not establish the existence of a complete operational inventory management system.

Similarly, the inspected Payroll implementation currently exposes benefits administration. Comprehensive payroll functionality must be established through Payroll rather than implemented inside Transport.

The expanded Security implementation that you indicated exists locally shall be reused. Its unpublished interfaces cannot yet be verified against the GitHub snapshot.

### PART II — Institutional purpose

### 5\. Universal transportation infrastructure

Transport shall support:

* Personal and household transportation.

* Passenger transportation.

* Public transportation.

* Commercial freight.

* Logistics and distribution.

* Vehicle rental and charter.

* Shared mobility.

* Transportation cooperatives.

* Government transportation.

* Humanitarian transportation.

* Industrial transportation.

* Agricultural transportation.

* Emergency transportation administration.

* International transportation.

* Federated transportation networks.

Transport must not assume that every operator is a commercial enterprise or that every transportation activity generates revenue.

A household may use Transport to manage vehicle usage, maintenance and fuel expenditure without selling any transportation services.

### 6\. Transportation modes

Road

Kombis, taxis, buses, trucks and motorcycles

Rail

Passenger trains, freight trains, metro and trams

Aviation

Passenger, cargo and charter operations

Maritime

Ships, ferries and container transportation

Inland waterways

Barges, riverboats and water transportation

Non-motorised

Bicycles, carts and pedestrian delivery

Industrial

Conveyors, pipelines and industrial movement

Specialised

School, medical and agricultural transportation

Shared mobility

Ride sharing, car sharing and rental

Multimodal

Combined transportation across multiple modes

These are supported use cases, not mandatory hardcoded industry profiles.

Transport shall provide administrative and commercial operations. It shall not act as an uncertified aircraft control system, railway signalling system, autonomous driving controller or maritime navigation safety system.

### PART III — Architectural boundaries

### 7\. Architectural position

Users and organisations

Individuals · Households · Businesses · Governments

Catalogue

Offerings, commercial prices and service definitions

### Vimbai Transport

Demand

Fleet

Networks

Routes

Schedules

Dispatch

Journeys

Passengers

Reservations

Ticketing

Freight

Custody

Maintenance

Safety

Logistics

Application orchestration

Coordinates authorised cross-domain operations

Assets

Inventory

Costing

Payroll

Insurance

Contracts

Payments

Invoicing

Taxation

Accounting

Financial recognition and measurement

Ledger Core

Authoritative financial commitments

### 8\. Responsibility ownership

| Component           | Authoritative responsibility                   |
| ------------------- | ---------------------------------------------- |
| Transport           | Transportation operations and fulfilment       |
| Catalogue           | Commercial offerings and pricing               |
| Assets              | Financial asset records and depreciation       |
| Inventory authority | Stock quantities and movements                 |
| Costing             | Cost allocation and profitability calculations |
| Payroll             | Personnel remuneration                         |
| Insurance           | Insurance contracts, premiums and claims       |
| Contracts           | Contractual obligations                        |
| Invoicing           | Commercial billing                             |
| Receivables         | Customer financial obligations                 |
| Payables            | Supplier financial obligations                 |
| Payments            | Payment observations                           |
| Banking             | Bank-related financial records                 |
| Treasury            | Liquidity and treasury operations              |
| Taxation            | Tax determination                              |
| Accounting          | Recognition and measurement                    |
| Ledger Core         | Authoritative financial commitments            |
| Ledger Services     | Ledger-derived services and reconciliation     |
| Reporting           | Financial reports                              |
| Analytics           | Statistical and analytical processing          |
| Intelligence        | Recommendations and intelligent assistance     |
| Environmental       | Environmental accounting and emissions         |
| Compliance          | Regulatory requirements and assessments        |
| Audit               | Independent audit functions                    |
| Documents           | Document lifecycle and representation          |
| Multimodal          | OCR and multimodal extraction                  |
| Security            | Authoritative security policies and decisions  |
| Platform Identity   | Authentication                                 |
| Domain Identity     | Economic and legal identity                    |
| RBAC/ABAC           | Access-control evaluation                      |
| Tenancy             | Organisation and Book access boundaries        |
| Books               | Book lifecycle and configuration               |
| Workflow            | General workflow orchestration                 |
| Runtime             | Execution infrastructure                       |
| Database            | Persistence and transaction execution          |
| Offline Sync        | Replication and synchronisation                |
| Events              | Event publication and distribution             |
| Notifications       | User communication                             |
| Alerts              | Condition monitoring and escalation            |
| Integrations        | External connectivity                          |
| Cache               | General caching infrastructure                 |

Some owners in this table are proposed architectural targets rather than verified, implemented crates.

Cross-domain integration shall be orchestrated through Application and approved contracts. Transport must not introduce circular dependencies or directly import every neighbouring domain.

### PART IV — Root directory structure

### 9\. Complete crate foundation

```text
rust/crates/domains/transport/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── TRANSPORT-DESIGN.md
├── TRANSPORT-CONTRACT.md
│
├── src/
├── docs/
├── contracts/
├── specifications/
├── catalog/
├── policies/
├── standards/
├── migrations/
├── fixtures/
├── locales/
├── tests/
├── benches/
└── examples/
```

All directories and files below are proposed additions.

Published cross-component contracts shall use the repository's authoritative contract location. Crate-local contracts must not become competing copies of root-level contracts.

### 10\. Crate manifest requirements

The proposed Cargo package shall:

* Inherit applicable workspace metadata.

* Reuse `vimbai_common`.

* Use approved persistence abstractions.

* Reuse workspace serialization dependencies.

* Prohibit unsafe Rust.

* Avoid unnecessary dependencies.

* Remain database-neutral.

* Avoid mandatory cloud connectivity.

* Support resource-constrained deployments.

The final manifest must follow dependency reconciliation rather than inventing dependencies on crates that have not yet been implemented.

### PART V — Canonical foundations

### 11\. Foundation structure

```text
src/
├── lib.rs
├── error.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── transport_scope.rs
│   ├── operational_context.rs
│   ├── measurement_binding.rs
│   ├── temporal_context.rs
│   ├── provenance.rs
│   ├── revision.rs
│   ├── effective_period.rs
│   └── invariants.rs
│
├── contracts/
│   ├── mod.rs
│   ├── commands.rs
│   ├── queries.rs
│   ├── repository.rs
│   ├── operation_receipt.rs
│   ├── operational_event.rs
│   ├── capacity_contract.rs
│   ├── authority_contract.rs
│   └── integration_contract.rs
│
└── configuration/
    ├── mod.rs
    ├── configuration_schema.rs
    ├── configuration_revision.rs
    ├── capability_configuration.rs
    ├── constraint_configuration.rs
    ├── validation.rs
    └── compatibility.rs
```

Canonical entity definitions shall reside in their authoritative subsystem.

For example, `vehicles/vehicle.rs` shall own the canonical operational vehicle definition. Other modules shall reference it rather than create competing `Vehicle` structures.

### PART VI — Operators and operating authority

### 12\. Transport operators

```text
src/operators/
├── mod.rs
├── operator.rs
├── operator_registry.rs
├── operator_configuration.rs
├── organisation_binding.rs
├── book_binding.rs
├── operating_region.rs
├── operating_authority.rs
├── operator_capabilities.rs
│
├── relationships/
│   ├── mod.rs
│   ├── carrier_reference.rs
│   ├── contractor_reference.rs
│   ├── subcontractor_reference.rs
│   ├── cooperative_reference.rs
│   └── federated_operator_reference.rs
│
└── lifecycle/
    ├── mod.rs
    ├── registration.rs
    ├── activation.rs
    ├── suspension.rs
    ├── reactivation.rs
    └── retirement.rs
```

Transport owns operational operator configurations. It does not own legal incorporation, general organisation registration or authentication.

### PART VII — Transportation capabilities

### 13\. Extensible transportation models

```text
src/modes/
├── mod.rs
├── mode_definition.rs
├── mode_registry.rs
├── capability_registry.rs
├── mode_constraints.rs
├── mode_configuration.rs
│
├── movement/
│   ├── mod.rs
│   ├── scheduled_movement.rs
│   ├── on_demand_movement.rs
│   ├── continuous_movement.rs
│   ├── fixed_path_movement.rs
│   └── flexible_path_movement.rs
│
├── carriage/
│   ├── mod.rs
│   ├── passenger_capability.rs
│   ├── freight_capability.rs
│   ├── mixed_carriage.rs
│   ├── container_capability.rs
│   └── specialised_handling.rs
│
└── validation/
    ├── mod.rs
    ├── capability_validation.rs
    ├── resource_compatibility.rs
    └── constraint_validation.rs
```

Road, rail, aviation and maritime operations shall reuse common transportation primitives wherever possible.

New transportation capabilities shall be introduced without rewriting unrelated subsystems.

### PART VIII — Demand management

### 14\. Transportation demand

```text
src/demand/
├── mod.rs
├── demand_request.rs
├── demand_registry.rs
├── demand_context.rs
├── demand_observation.rs
├── demand_priority.rs
│
├── requests/
│   ├── mod.rs
│   ├── passenger_request.rs
│   ├── freight_request.rs
│   ├── recurring_request.rs
│   ├── group_request.rs
│   └── request_cancellation.rs
│
├── aggregation/
│   ├── mod.rs
│   ├── location_demand.rs
│   ├── temporal_demand.rs
│   ├── route_demand.rs
│   └── unmet_demand.rs
│
└── forecasting/
    ├── mod.rs
    ├── forecast_binding.rs
    ├── forecast_reference.rs
    └── forecast_validation.rs
```

Demand records describe requested transportation. They do not automatically establish contractual obligations, reservations or recognised revenue.

### PART IX — Transportation services and orders

### 15\. Operational service management

```text
src/services/
├── mod.rs
├── service_instance.rs
├── service_registry.rs
├── offering_reference.rs
├── service_requirements.rs
├── service_availability.rs
│
├── operations/
│   ├── mod.rs
│   ├── scheduled_service.rs
│   ├── on_demand_service.rs
│   ├── recurring_service.rs
│   ├── replacement_service.rs
│   └── service_suspension.rs
│
└── fulfilment/
    ├── mod.rs
    ├── fulfilment_plan.rs
    ├── partial_fulfilment.rs
    ├── completed_fulfilment.rs
    └── failed_fulfilment.rs
```

### 16\. Transportation orders

```text
src/orders/
├── mod.rs
├── transport_order.rs
├── order_registry.rs
├── commercial_order_reference.rs
├── order_instruction.rs
├── order_requirements.rs
├── order_assignment.rs
├── order_amendment.rs
├── order_cancellation.rs
└── order_completion.rs
```

These are operational transportation instructions, not a competing general sales-order or procurement-order system.

### PART X — Fleet management

### 17\. Fleet structure

```text
src/fleet/
├── mod.rs
├── fleet.rs
├── fleet_registry.rs
├── fleet_configuration.rs
├── fleet_membership.rs
├── fleet_assignment.rs
├── fleet_availability.rs
├── fleet_utilisation.rs
├── fleet_transfer.rs
│
├── groups/
│   ├── mod.rs
│   ├── resource_group.rs
│   ├── regional_group.rs
│   ├── operational_group.rs
│   └── capability_group.rs
│
└── lifecycle/
    ├── mod.rs
    ├── creation.rs
    ├── activation.rs
    ├── reorganisation.rs
    └── retirement.rs
```

A fleet may contain one transportation resource or a distributed network of resources.

Fleet grouping must not duplicate general organisation hierarchies.

### PART XI — Vehicles and transportation resources

### 18\. Operational vehicle registry

```text
src/vehicles/
├── mod.rs
├── vehicle.rs
├── vehicle_registry.rs
├── vehicle_descriptor.rs
├── vehicle_configuration.rs
├── asset_reference.rs
├── ownership_reference.rs
├── registration_reference.rs
│
├── characteristics/
│   ├── mod.rs
│   ├── dimensions.rs
│   ├── weight_constraints.rs
│   ├── capacity_reference.rs
│   ├── energy_type.rs
│   ├── accessibility.rs
│   ├── operating_capabilities.rs
│   └── equipment_reference.rs
│
├── composition/
│   ├── mod.rs
│   ├── trailer_binding.rs
│   ├── carriage_binding.rs
│   ├── consist_binding.rs
│   ├── detachable_resource.rs
│   └── composition_validation.rs
│
├── status/
│   ├── mod.rs
│   ├── operational_status.rs
│   ├── availability.rs
│   ├── restriction.rs
│   └── status_transition.rs
│
└── lifecycle/
    ├── mod.rs
    ├── registration.rs
    ├── commissioning.rs
    ├── reassignment.rs
    ├── withdrawal.rs
    └── decommissioning.rs
```

Vehicle ownership, leasing, rental and operational control shall remain distinct concepts.

Transport must reference the existing fixed asset register without creating duplicate financial asset records.

### PART XII — Transportation networks

### 19\. Network management

```text
src/networks/
├── mod.rs
├── transport_network.rs
├── network_registry.rs
├── network_revision.rs
│
├── nodes/
│   ├── mod.rs
│   ├── network_node.rs
│   ├── node_reference.rs
│   └── node_capabilities.rs
│
├── connections/
│   ├── mod.rs
│   ├── network_connection.rs
│   ├── connection_direction.rs
│   ├── connection_availability.rs
│   └── connection_constraints.rs
│
├── corridors/
│   ├── mod.rs
│   ├── corridor.rs
│   ├── corridor_membership.rs
│   └── corridor_restriction.rs
│
└── validation/
    ├── mod.rs
    ├── connectivity_validation.rs
    ├── topology_validation.rs
    └── network_consistency.rs
```

Transport owns the operational network. General geographic data and routing algorithms shall be reused from approved shared components or external providers.

### PART XIII — Routes

### 20\. Route management

```text
src/routes/
├── mod.rs
├── route.rs
├── route_registry.rs
├── route_revision.rs
├── route_geometry_reference.rs
├── route_distance.rs
├── route_duration.rs
├── route_direction.rs
├── route_constraints.rs
│
├── segments/
│   ├── mod.rs
│   ├── route_segment.rs
│   ├── segment_sequence.rs
│   ├── segment_distance.rs
│   └── segment_restriction.rs
│
├── patterns/
│   ├── mod.rs
│   ├── fixed_path.rs
│   ├── flexible_path.rs
│   ├── circular_path.rs
│   └── demand_responsive_path.rs
│
└── planning/
    ├── mod.rs
    ├── route_plan.rs
    ├── route_validation.rs
    ├── routing_provider_binding.rs
    ├── alternative_route.rs
    └── route_publication.rs
```

Historical trips must retain their original route revision even after the route is changed.

### PART XIV — Stops, terminals and facilities

### 21\. Transportation locations

```text
src/facilities/
├── mod.rs
├── facility.rs
├── facility_registry.rs
├── location_reference.rs
├── facility_capabilities.rs
├── facility_availability.rs
│
├── stops/
│   ├── mod.rs
│   ├── stop.rs
│   ├── stop_sequence.rs
│   ├── boarding_conditions.rs
│   ├── alighting_conditions.rs
│   └── accessibility.rs
│
├── terminals/
│   ├── mod.rs
│   ├── terminal.rs
│   ├── platform_reference.rs
│   ├── gate_reference.rs
│   ├── loading_area.rs
│   └── terminal_assignment.rs
│
├── depots/
│   ├── mod.rs
│   ├── depot.rs
│   ├── departure_record.rs
│   ├── arrival_record.rs
│   ├── resource_allocation.rs
│   └── depot_reconciliation.rs
│
├── yards/
│   ├── mod.rs
│   ├── yard.rs
│   ├── yard_position.rs
│   ├── movement_instruction.rs
│   ├── yard_assignment.rs
│   └── yard_availability.rs
│
└── parking/
    ├── mod.rs
    ├── parking_resource.rs
    ├── parking_assignment.rs
    ├── parking_usage.rs
    └── parking_charge_reference.rs
```

This consolidates stops, terminals, depots, yards and parking into one facility authority.

Financial ownership and valuation of facilities remain with Assets.

### PART XV — Schedules and timetables

### 22\. Operational scheduling

```text
src/schedules/
├── mod.rs
├── schedule.rs
├── schedule_registry.rs
├── timetable.rs
├── service_calendar_binding.rs
├── departure_schedule.rs
├── arrival_schedule.rs
├── schedule_frequency.rs
├── schedule_exception.rs
├── seasonal_schedule.rs
├── holiday_schedule.rs
├── schedule_revision.rs
│
├── planning/
│   ├── mod.rs
│   ├── schedule_plan.rs
│   ├── resource_requirements.rs
│   ├── connection_requirements.rs
│   └── publication.rs
│
└── validation/
    ├── mod.rs
    ├── schedule_conflict.rs
    ├── resource_conflict.rs
    ├── capacity_conflict.rs
    └── schedule_feasibility.rs
```

Transport owns timetable semantics. Runtime executes background work, while common calendar functionality supplies reusable temporal calculations.

### PART XVI — Journeys and trips

### 23\. Journey planning

```text
src/journeys/
├── mod.rs
├── journey.rs
├── journey_registry.rs
├── journey_plan.rs
├── journey_context.rs
│
├── legs/
│   ├── mod.rs
│   ├── journey_leg.rs
│   ├── leg_sequence.rs
│   ├── leg_assignment.rs
│   └── leg_completion.rs
│
├── connections/
│   ├── mod.rs
│   ├── journey_connection.rs
│   ├── transfer_requirement.rs
│   ├── connection_validation.rs
│   └── missed_connection.rs
│
└── lifecycle/
    ├── mod.rs
    ├── planning.rs
    ├── confirmation.rs
    ├── commencement.rs
    ├── completion.rs
    └── cancellation.rs
```

A journey may comprise multiple operational trips or transportation legs.

### 24\. Trip execution

```text
src/trips/
├── mod.rs
├── trip.rs
├── trip_registry.rs
├── trip_plan.rs
├── trip_assignment.rs
├── trip_context.rs
├── trip_snapshot.rs
│
├── execution/
│   ├── mod.rs
│   ├── preparation.rs
│   ├── departure.rs
│   ├── checkpoint.rs
│   ├── stop_arrival.rs
│   ├── stop_departure.rs
│   ├── progress.rs
│   ├── destination_arrival.rs
│   └── completion.rs
│
├── exceptions/
│   ├── mod.rs
│   ├── delay.rs
│   ├── breakdown.rs
│   ├── diversion.rs
│   ├── interruption.rs
│   ├── cancellation.rs
│   └── replacement.rs
│
└── closure/
    ├── mod.rs
    ├── operational_closure.rs
    ├── reconciliation_reference.rs
    ├── unresolved_exception.rs
    └── closure_receipt.rs
```

### 25\. Trip state machine

Exception transitions are governed by the applicable operational state and authority.

Operational completion, financial recognition and financial settlement must remain independent states.

### PART XVII — Dispatch

### 26\. Operational resource allocation

```text
src/dispatch/
├── mod.rs
├── dispatch_request.rs
├── dispatch_plan.rs
├── dispatch_assignment.rs
├── dispatch_context.rs
├── dispatch_confirmation.rs
│
├── allocation/
│   ├── mod.rs
│   ├── vehicle_allocation.rs
│   ├── driver_allocation.rs
│   ├── crew_allocation.rs
│   ├── facility_allocation.rs
│   └── capacity_allocation.rs
│
├── execution/
│   ├── mod.rs
│   ├── manual_dispatch.rs
│   ├── scheduled_dispatch.rs
│   ├── demand_dispatch.rs
│   ├── reassignment.rs
│   └── cancellation.rs
│
└── optimisation/
    ├── mod.rs
    ├── allocation_constraints.rs
    ├── allocation_objective.rs
    ├── optimisation_binding.rs
    └── recommendation_validation.rs
```

Dispatch must validate resource availability, qualifications, operational restrictions and concurrent assignments.

Intelligence may recommend an assignment but cannot override mandatory operational safety constraints.

### PART XVIII — Passengers

### 27\. Passenger transportation

```text
src/passengers/
├── mod.rs
├── passenger_reference.rs
├── passenger_category.rs
├── passenger_count.rs
├── passenger_group.rs
├── anonymous_passenger_record.rs
│
├── movement/
│   ├── mod.rs
│   ├── boarding.rs
│   ├── alighting.rs
│   ├── transfer.rs
│   ├── denied_boarding.rs
│   └── no_show.rs
│
├── assistance/
│   ├── mod.rs
│   ├── assistance_request.rs
│   ├── accessibility_requirement.rs
│   ├── assistance_assignment.rs
│   └── assistance_completion.rs
│
└── validation/
    ├── mod.rs
    ├── passenger_count_validation.rs
    ├── capacity_validation.rs
    ├── eligibility_binding.rs
    └── manifest_binding.rs
```

A kombi operator shall be able to record passenger counts without registering every passenger as a Vimbai user.

Individual passenger identification shall be collected only where necessary.

### PART XIX — Capacity management

### 28\. Operational capacity authority

```text
src/capacity/
├── mod.rs
├── capacity_definition.rs
├── capacity_dimension.rs
├── capacity_snapshot.rs
├── capacity_constraint.rs
├── capacity_availability.rs
│
├── allocation/
│   ├── mod.rs
│   ├── capacity_hold.rs
│   ├── capacity_commitment.rs
│   ├── capacity_release.rs
│   ├── capacity_expiration.rs
│   └── delegated_capacity.rs
│
├── passenger/
│   ├── mod.rs
│   ├── seating_capacity.rs
│   ├── standing_capacity.rs
│   ├── accessible_capacity.rs
│   └── segment_capacity.rs
│
├── freight/
│   ├── mod.rs
│   ├── weight_capacity.rs
│   ├── volume_capacity.rs
│   ├── container_capacity.rs
│   └── compartment_capacity.rs
│
└── controls/
    ├── mod.rs
    ├── overbooking_policy.rs
    ├── safety_limit.rs
    ├── concurrent_allocation.rs
    └── capacity_verification.rs
```

Capacity may be multidimensional.

A vehicle may have simultaneous constraints involving weight, volume, seating, accessibility, axle loading and compartment compatibility.

Commercial overbooking must never authorise actual transportation beyond lawful or certified physical capacity.

### PART XX — Reservations

### 29\. Transportation booking

```text
src/reservations/
├── mod.rs
├── reservation.rs
├── reservation_registry.rs
├── reservation_request.rs
├── reservation_context.rs
├── capacity_reference.rs
│
├── allocation/
│   ├── mod.rs
│   ├── passenger_allocation.rs
│   ├── freight_allocation.rs
│   ├── vehicle_allocation.rs
│   ├── group_allocation.rs
│   └── waiting_list.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── hold.rs
│   ├── confirmation.rs
│   ├── modification.rs
│   ├── expiration.rs
│   ├── cancellation.rs
│   └── fulfilment.rs
│
└── controls/
    ├── mod.rs
    ├── capacity_guard.rs
    ├── duplicate_reservation.rs
    ├── concurrent_booking.rs
    └── reservation_recovery.rs
```

Reservations must preserve the accepted commercial quotation and applicable service conditions.

A reservation is not automatically an invoice, payment or recognised revenue.

### PART XXI — Ticketing and revenue protection

### 30\. Transportation entitlements

```text
src/ticketing/
├── mod.rs
├── ticket.rs
├── ticket_registry.rs
├── ticket_entitlement.rs
├── ticket_validity.rs
├── ticket_reference.rs
│
├── entitlements/
│   ├── mod.rs
│   ├── single_journey.rs
│   ├── return_journey.rs
│   ├── multiple_journeys.rs
│   ├── period_entitlement.rs
│   ├── route_entitlement.rs
│   ├── group_entitlement.rs
│   └── transferable_entitlement.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── issuance.rs
│   ├── activation.rs
│   ├── validation.rs
│   ├── redemption.rs
│   ├── transfer.rs
│   ├── cancellation.rs
│   └── expiration.rs
│
└── protection/
    ├── mod.rs
    ├── signature_binding.rs
    ├── duplicate_redemption.rs
    ├── offline_validation.rs
    ├── revocation_binding.rs
    └── ticket_verification.rs
```

### 31\. Revenue protection

```text
src/revenue_protection/
├── mod.rs
├── ticket_inspection.rs
├── entitlement_discrepancy.rs
├── collection_discrepancy.rs
├── invalid_ticket_evidence.rs
├── disputed_redemption.rs
├── investigation_reference.rs
└── resolution_reference.rs
```

Transport owns transportation entitlements. Documents owns their printable and digital representations. Security supplies cryptographic verification.

A suspicious ticket or collection discrepancy must not automatically establish fraud or financial liability.

### PART XXII — Fares and commercial context

### 32\. Transportation pricing inputs

```text
src/fares/
├── mod.rs
├── fare_context.rs
├── fare_quote_reference.rs
├── fare_snapshot.rs
├── catalogue_price_binding.rs
│
├── context/
│   ├── mod.rs
│   ├── route_context.rs
│   ├── distance_context.rs
│   ├── duration_context.rs
│   ├── passenger_context.rs
│   ├── zone_context.rs
│   ├── usage_context.rs
│   ├── transfer_context.rs
│   └── demand_context.rs
│
├── concessions/
│   ├── mod.rs
│   ├── concession_reference.rs
│   ├── eligibility_binding.rs
│   ├── subsidy_reference.rs
│   └── concession_evidence.rs
│
└── adjustments/
    ├── mod.rs
    ├── actual_usage_reference.rs
    ├── fare_difference.rs
    ├── adjustment_request.rs
    └── adjustment_receipt.rs
```

Catalogue owns commercial prices, discounts, price lists, pricing rules and service packages.

Transport supplies the operational measurements required to evaluate those prices.

### PART XXIII — Freight and shipments

### 33\. Canonical shipment authority

```text
src/freight/
├── mod.rs
├── shipment.rs
├── shipment_registry.rs
├── shipment_plan.rs
├── freight_request.rs
├── transport_order_reference.rs
├── freight_contract_reference.rs
│
├── consignments/
│   ├── mod.rs
│   ├── consignment.rs
│   ├── consignment_item.rs
│   ├── consignor_reference.rs
│   ├── consignee_reference.rs
│   └── consignment_group.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── acceptance.rs
│   ├── collection.rs
│   ├── loading.rs
│   ├── transit.rs
│   ├── transfer.rs
│   ├── unloading.rs
│   ├── delivery.rs
│   └── completion.rs
│
└── exceptions/
    ├── mod.rs
    ├── damaged_shipment.rs
    ├── lost_shipment.rs
    ├── delayed_shipment.rs
    ├── partial_shipment.rs
    └── rejected_shipment.rs
```

Courier, multimodal transportation and reverse logistics shall reuse this canonical shipment authority.

### PART XXIV — Cargo and load planning

### 34\. Cargo management

```text
src/cargo/
├── mod.rs
├── cargo.rs
├── cargo_reference.rs
├── cargo_descriptor.rs
├── cargo_quantity.rs
├── cargo_dimensions.rs
├── cargo_weight.rs
├── cargo_classification.rs
├── cargo_condition.rs
│
├── handling/
│   ├── mod.rs
│   ├── handling_requirement.rs
│   ├── stacking_constraint.rs
│   ├── orientation_constraint.rs
│   ├── segregation_constraint.rs
│   └── handling_evidence.rs
│
├── cold_chain/
│   ├── mod.rs
│   ├── temperature_requirement.rs
│   ├── temperature_observation.rs
│   ├── excursion_record.rs
│   ├── condition_assessment.rs
│   └── excursion_resolution.rs
│
└── regulated_cargo/
    ├── mod.rs
    ├── classification_binding.rs
    ├── handling_requirement.rs
    ├── documentation_requirement.rs
    ├── compatibility_validation.rs
    └── compliance_evidence.rs
```

### 35\. Load planning

```text
src/load_planning/
├── mod.rs
├── load_plan.rs
├── load_assignment.rs
├── load_sequence.rs
├── unloading_sequence.rs
├── compartment_assignment.rs
├── weight_distribution_binding.rs
├── cargo_compatibility.rs
├── capacity_validation.rs
└── load_confirmation.rs
```

Transport records cargo movement and custody.

Customer-owned cargo must not automatically be recognised as the operator's inventory or financial assets.

### PART XXV — Manifests and baggage

### 36\. Manifest management

```text
src/manifests/
├── mod.rs
├── manifest.rs
├── manifest_registry.rs
├── manifest_revision.rs
├── passenger_manifest.rs
├── crew_manifest.rs
├── cargo_manifest.rs
├── baggage_manifest.rs
├── container_manifest.rs
├── manifest_validation.rs
├── manifest_approval_binding.rs
├── manifest_amendment.rs
├── manifest_disclosure.rs
└── manifest_reconciliation.rs
```

### 37\. Baggage management

```text
src/baggage/
├── mod.rs
├── baggage_reference.rs
├── baggage_tag_reference.rs
├── passenger_binding.rs
├── baggage_acceptance.rs
├── baggage_loading.rs
├── baggage_transfer.rs
├── baggage_delivery.rs
├── delayed_baggage.rs
├── damaged_baggage.rs
└── baggage_reconciliation.rs
```

### 38\. Lost property

```text
src/lost_property/
├── mod.rs
├── lost_property_record.rs
├── recovered_property.rs
├── custody_reference.rs
├── claimant_reference.rs
├── ownership_verification_binding.rs
├── property_return.rs
└── unresolved_property.rs
```

Manifest revisions and custody evidence must remain traceable.

### PART XXVI — Logistics

### 39\. End-to-end transportation logistics

```text
src/logistics/
├── mod.rs
├── logistics_plan.rs
├── transport_chain.rs
├── shipment_leg_reference.rs
├── transfer_point.rs
├── consolidation.rs
├── deconsolidation.rs
│
├── delivery/
│   ├── mod.rs
│   ├── delivery_plan.rs
│   ├── collection_point.rs
│   ├── delivery_point.rs
│   ├── delivery_window.rs
│   ├── failed_delivery.rs
│   └── redelivery.rs
│
├── intermodal/
│   ├── mod.rs
│   ├── mode_transfer.rs
│   ├── carrier_connection.rs
│   ├── connection_validation.rs
│   └── transfer_completion.rs
│
├── reverse/
│   ├── mod.rs
│   ├── return_request.rs
│   ├── return_collection.rs
│   ├── return_shipment.rs
│   └── return_completion.rs
│
└── coordination/
    ├── mod.rs
    ├── carrier_reference.rs
    ├── subcontractor_reference.rs
    ├── handover_confirmation.rs
    └── logistics_reconciliation.rs
```

Warehouse stock ownership, manufacturing and inventory valuation remain outside Transport.

### PART XXVII — Chain of custody

### 40\. Custody authority

```text
src/custody/
├── mod.rs
├── custody_record.rs
├── custody_holder.rs
├── custody_transfer.rs
├── custody_acceptance.rs
├── custody_rejection.rs
├── custody_condition.rs
├── seal_reference.rs
├── custody_evidence.rs
├── custody_history.rs
├── disputed_custody.rs
└── custody_verification.rs
```

### 41\. Proof of delivery

```text
src/proof_of_delivery/
├── mod.rs
├── delivery_evidence.rs
├── recipient_confirmation.rs
├── signature_reference.rs
├── photograph_reference.rs
├── location_evidence.rs
├── delivery_timestamp.rs
├── partial_delivery.rs
├── disputed_delivery.rs
└── evidence_verification.rs
```

Evidence must retain its source, timestamp, provenance and verification status.

A photograph, signature or GPS observation alone does not necessarily establish contractual fulfilment.

### PART XXVIII — Courier and last-mile delivery

### 42\. Parcel operations

```text
src/courier/
├── mod.rs
├── parcel_reference.rs
├── shipment_binding.rs
├── parcel_acceptance.rs
├── collection_request.rs
├── collection_confirmation.rs
├── sorting_reference.rs
├── delivery_assignment.rs
├── delivery_attempt.rs
├── recipient_confirmation.rs
├── failed_delivery.rs
├── return_to_sender.rs
└── parcel_reconciliation.rs
```

Courier shall reuse Freight, Logistics, Custody and Proof of Delivery.

It must not introduce another shipment database or separate custody authority.

### PART XXIX — Drivers, crew and duties

### 43\. Operational personnel

```text
src/personnel/
├── mod.rs
├── personnel_reference.rs
├── operational_role.rs
├── qualification_reference.rs
├── personnel_availability.rs
│
├── drivers/
│   ├── mod.rs
│   ├── driver_operational_profile.rs
│   ├── licence_reference.rs
│   ├── driver_qualification.rs
│   ├── driver_assignment.rs
│   ├── driver_eligibility.rs
│   ├── driver_handover.rs
│   └── driver_performance_facts.rs
│
├── crew/
│   ├── mod.rs
│   ├── crew_definition.rs
│   ├── crew_membership.rs
│   ├── crew_role.rs
│   ├── crew_assignment.rs
│   ├── crew_roster.rs
│   └── crew_validation.rs
│
└── duties/
    ├── mod.rs
    ├── duty_period.rs
    ├── duty_assignment.rs
    ├── duty_start.rs
    ├── duty_end.rs
    ├── duty_break.rs
    ├── duty_handover.rs
    ├── working_time_binding.rs
    ├── rest_requirement.rs
    ├── fatigue_risk_binding.rs
    ├── duty_conflict.rs
    └── duty_compliance.rs
```

Identity owns personnel identity. Payroll owns remuneration. Transport owns operational work, assignments and qualification references.

### PART XXX — Fuel and energy

### 44\. Energy operations

```text
src/energy/
├── mod.rs
├── energy_type_binding.rs
├── energy_consumption.rs
├── energy_measurement.rs
│
├── fuel/
│   ├── mod.rs
│   ├── refuelling_record.rs
│   ├── fuel_issue_reference.rs
│   ├── fuel_purchase_reference.rs
│   ├── fuel_level_observation.rs
│   ├── fuel_consumption.rs
│   └── fuel_discrepancy.rs
│
├── electric/
│   ├── mod.rs
│   ├── charging_session.rs
│   ├── charging_station_reference.rs
│   ├── battery_level_observation.rs
│   ├── energy_delivered.rs
│   └── charging_efficiency.rs
│
└── efficiency/
    ├── mod.rs
    ├── distance_per_unit.rs
    ├── energy_per_distance.rs
    ├── consumption_baseline.rs
    └── consumption_deviation.rs
```

Transport owns consumption observations.

The appropriate inventory authority owns fuel stock issues and returns. Costing owns financial allocation. Environmental components own emissions calculations.

### PART XXXI — Maintenance and inspections

### 45\. Operational maintenance

```text
src/maintenance/
├── mod.rs
├── maintenance_requirement.rs
├── maintenance_plan_reference.rs
├── maintenance_schedule.rs
├── maintenance_work_reference.rs
├── maintenance_status.rs
│
├── triggers/
│   ├── mod.rs
│   ├── distance_trigger.rs
│   ├── operating_hours_trigger.rs
│   ├── calendar_trigger.rs
│   ├── condition_trigger.rs
│   └── manufacturer_requirement.rs
│
├── operations/
│   ├── mod.rs
│   ├── maintenance_request.rs
│   ├── workshop_assignment.rs
│   ├── spare_part_reference.rs
│   ├── maintenance_completion.rs
│   └── maintenance_verification.rs
│
└── availability/
    ├── mod.rs
    ├── maintenance_restriction.rs
    ├── resource_withdrawal.rs
    └── return_to_service.rs
```

Reusable maintenance work-order functionality must reside in its authoritative general component if one exists or is introduced.

Transport shall retain transportation-specific maintenance requirements and availability decisions.

### 46\. Inspections

```text
src/inspections/
├── mod.rs
├── inspection_requirement.rs
├── inspection_template_reference.rs
├── inspection_schedule.rs
├── inspection_record.rs
├── inspection_result.rs
│
├── contexts/
│   ├── mod.rs
│   ├── pre_departure.rs
│   ├── post_trip.rs
│   ├── periodic.rs
│   ├── roadworthiness.rs
│   ├── cargo_condition.rs
│   └── safety_inspection.rs
│
└── outcomes/
    ├── mod.rs
    ├── inspection_outcome.rs
    ├── operational_restriction.rs
    ├── defect_reference.rs
    ├── corrective_action_binding.rs
    └── inspection_evidence.rs
```

A failed or expired mandatory inspection shall prevent prohibited assignments.

### PART XXXII — Operational safety

### 47\. Safety and incident management

```text
src/safety/
├── mod.rs
├── safety_requirement.rs
├── safety_context.rs
├── safety_assessment.rs
├── compliance_policy_binding.rs
│
├── controls/
│   ├── mod.rs
│   ├── vehicle_eligibility.rs
│   ├── driver_eligibility.rs
│   ├── capacity_guard.rs
│   ├── route_restriction.rs
│   ├── maintenance_restriction.rs
│   └── environmental_restriction.rs
│
├── incidents/
│   ├── mod.rs
│   ├── incident_record.rs
│   ├── accident_record.rs
│   ├── near_miss.rs
│   ├── breakdown_record.rs
│   ├── injury_reference.rs
│   └── incident_evidence.rs
│
└── response/
    ├── mod.rs
    ├── operational_suspension.rs
    ├── emergency_contact_binding.rs
    ├── notification_binding.rs
    ├── corrective_action_binding.rs
    └── return_to_service.rs
```

Missing, expired or contradictory mandatory safety evidence must not silently become permission to operate.

Vimbai records and evaluates applicable evidence; it does not independently issue regulatory safety certifications.

### PART XXXIII — Telematics and telemetry

### 48\. Transportation observations

```text
src/telematics/
├── mod.rs
├── telemetry_observation.rs
├── telemetry_context.rs
├── telemetry_source_reference.rs
├── telemetry_timestamp.rs
├── telemetry_quality.rs
│
├── observations/
│   ├── mod.rs
│   ├── location.rs
│   ├── speed.rs
│   ├── distance.rs
│   ├── odometer.rs
│   ├── operating_hours.rs
│   ├── fuel_level.rs
│   ├── battery_level.rs
│   ├── temperature.rs
│   └── resource_condition.rs
│
├── processing/
│   ├── mod.rs
│   ├── observation_validation.rs
│   ├── duplicate_observation.rs
│   ├── out_of_order_observation.rs
│   ├── missing_observation.rs
│   └── operational_projection.rs
│
└── bindings/
    ├── mod.rs
    ├── device_provider.rs
    ├── sensor_provider.rs
    ├── streaming_binding.rs
    └── integration_binding.rs
```

Transport interprets transportation observations. Integrations owns provider communication. Runtime and Events own general streaming infrastructure.

### PART XXXIV — Tracking and traffic observations

### 49\. Operational tracking

```text
src/tracking/
├── mod.rs
├── tracking_reference.rs
├── tracking_session.rs
├── vehicle_position.rs
├── journey_position.rs
├── shipment_position.rs
├── estimated_arrival.rs
├── location_freshness.rs
├── tracking_history.rs
├── geofence_binding.rs
├── tracking_visibility.rs
└── tracking_verification.rs

src/traffic/
├── mod.rs
├── traffic_observation.rs
├── congestion_observation.rs
├── route_availability.rs
├── travel_time_observation.rs
├── provider_binding.rs
└── observation_freshness.rs
```

Estimated arrival must remain distinguishable from actual arrival.

Stale telemetry must not be represented as a live vehicle position.

### PART XXXV — Rental, charter and shared mobility

### 50\. Rental operations

```text
src/rental/
├── mod.rs
├── rental_request.rs
├── rental_resource_reference.rs
├── reservation_binding.rs
├── rental_assignment.rs
├── rental_contract_reference.rs
├── rental_handover.rs
├── rental_condition_report.rs
├── rental_usage.rs
├── rental_extension.rs
├── rental_return.rs
├── rental_damage.rs
└── rental_completion.rs
```

### 51\. Charter operations

```text
src/charter/
├── mod.rs
├── charter_request.rs
├── charter_plan.rs
├── charter_resource_assignment.rs
├── journey_binding.rs
├── capacity_binding.rs
├── charter_contract_reference.rs
├── charter_execution.rs
└── charter_completion.rs
```

### 52\. Shared mobility

```text
src/mobility/
├── mod.rs
├── mobility_request.rs
├── shared_journey_reference.rs
├── shared_resource_reference.rs
├── participant_allocation.rs
├── pickup_coordination.rs
├── dropoff_coordination.rs
├── usage_observation.rs
└── mobility_completion.rs
```

Catalogue owns the commercial offering. Contracts owns enforceable obligations. Transport owns fulfilment.

### PART XXXVI — Public and subsidised transportation

### 53\. Public transportation

```text
src/public_transport/
├── mod.rs
├── public_service_reference.rs
├── service_frequency.rs
├── passenger_demand_binding.rs
├── service_coverage.rs
├── service_performance.rs
├── accessibility_requirement.rs
└── public_service_evidence.rs

src/concessions/
├── mod.rs
├── concession_contract_reference.rs
├── operating_right_reference.rs
├── service_obligation_reference.rs
├── concession_performance.rs
└── concession_evidence.rs

src/subsidies/
├── mod.rs
├── subsidy_agreement_reference.rs
├── eligible_service_fact.rs
├── passenger_eligibility_reference.rs
├── subsidy_claim_input.rs
├── service_delivery_evidence.rs
└── subsidy_reconciliation.rs
```

Transport must support subsidised, free and noncommercial services.

Financial subsidy recognition remains with Accounting and applicable financial domains.

### PART XXXVII — International transportation

### 54\. Cross-border operations

```text
src/cross_border/
├── mod.rs
├── international_journey_reference.rs
├── border_crossing.rs
├── transit_country_reference.rs
├── customs_reference.rs
├── immigration_requirement_binding.rs
├── international_permit_reference.rs
├── cargo_declaration_reference.rs
├── transit_document_reference.rs
├── border_delay.rs
├── cross_border_handover.rs
└── jurisdiction_binding.rs
```

Transport records operational evidence and applies authorised requirements.

Compliance and Jurisdiction components remain authoritative for applicable legal obligations.

### PART XXXVIII — Subcontracted transportation

### 55\. External carrier fulfilment

```text
src/subcontracting/
├── mod.rs
├── subcontractor_reference.rs
├── carrier_capability_reference.rs
├── subcontract_reference.rs
├── service_assignment.rs
├── carrier_acceptance.rs
├── handover_binding.rs
├── performance_evidence.rs
├── subcontract_completion.rs
└── subcontract_reconciliation.rs
```

Procurement, Contracts, Payables and Accounting shall own the applicable commercial and financial records.

### PART XXXIX — Infrastructure and tolls

### 56\. Infrastructure utilisation

```text
src/infrastructure/
├── mod.rs
├── infrastructure_reference.rs
├── facility_binding.rs
├── infrastructure_capacity.rs
├── infrastructure_assignment.rs
├── infrastructure_availability.rs
├── infrastructure_usage.rs
└── infrastructure_restriction.rs

src/tolls/
├── mod.rs
├── toll_location_reference.rs
├── toll_usage_observation.rs
├── toll_charge_reference.rs
├── toll_receipt_reference.rs
├── exemption_reference.rs
└── toll_reconciliation.rs
```

Transport owns operational infrastructure usage, not financial asset valuation or toll payment processing.

### PART XL — Disruptions and continuity

### 57\. Operational disruption management

```text
src/disruptions/
├── mod.rs
├── disruption_record.rs
├── disruption_context.rs
├── disruption_impact.rs
├── service_delay.rs
├── route_closure.rs
├── resource_failure.rs
├── missed_connection.rs
│
├── response/
│   ├── mod.rs
│   ├── replacement_transport.rs
│   ├── passenger_reaccommodation.rs
│   ├── shipment_rerouting.rs
│   ├── service_rescheduling.rs
│   └── notification_binding.rs
│
└── resolution/
    ├── mod.rs
    ├── disruption_resolution.rs
    ├── service_restoration.rs
    └── resolution_evidence.rs
```

### 58\. Emergency transportation administration

```text
src/emergency_transport/
├── mod.rs
├── emergency_request_reference.rs
├── authorised_priority.rs
├── resource_assignment.rs
├── destination_reference.rs
├── operational_coordination.rs
├── handover_reference.rs
└── completion_evidence.rs
```

Emergency transportation functionality is administrative. It must not replace certified emergency dispatch, clinical decision-making or emergency control systems.

### PART XLI — Service quality and accessibility

### 59\. Service quality

```text
src/service_quality/
├── mod.rs
├── service_quality_definition.rs
├── service_observation.rs
├── service_level_reference.rs
├── service_failure.rs
├── complaint_reference.rs
├── complaint_evidence.rs
├── corrective_action_binding.rs
└── service_quality_snapshot.rs

src/accessibility/
├── mod.rs
├── accessibility_requirement.rs
├── resource_accessibility.rs
├── facility_accessibility.rs
├── journey_accessibility.rs
├── assistance_binding.rs
└── accessibility_validation.rs
```

General complaints and customer relationship management shall remain with their authoritative component. Transport records transportation-specific evidence.

### PART XLII — Cross-domain integration

### 60\. Consolidated integration architecture

Rather than creating dozens of independent integration engines, Transport shall consolidate its boundary contracts under one integration subsystem.

```text
src/integration/
├── mod.rs
├── integration_context.rs
├── external_reference.rs
├── integration_receipt.rs
│
├── catalogue/
│   ├── mod.rs
│   ├── offering_reference.rs
│   ├── price_reference.rs
│   ├── commercial_snapshot.rs
│   └── availability_fact.rs
│
├── assets/
│   ├── mod.rs
│   ├── fixed_asset_reference.rs
│   ├── leased_asset_reference.rs
│   ├── vehicle_asset_mapping.rs
│   ├── asset_usage_observation.rs
│   ├── depreciation_input.rs
│   └── impairment_indicator.rs
│
├── inventory/
│   ├── mod.rs
│   ├── fuel_item_reference.rs
│   ├── spare_part_reference.rs
│   ├── stock_issue_reference.rs
│   ├── stock_return_reference.rs
│   └── consumption_evidence.rs
│
├── costing/
│   ├── mod.rs
│   ├── transport_cost_context.rs
│   ├── trip_cost_reference.rs
│   ├── resource_cost_reference.rs
│   ├── cost_driver_fact.rs
│   └── profitability_reference.rs
│
├── payroll/
│   ├── mod.rs
│   ├── employee_reference.rs
│   ├── duty_hours_fact.rs
│   ├── distance_worked_fact.rs
│   ├── commission_input.rs
│   ├── overtime_input.rs
│   └── allowance_input.rs
│
├── insurance/
│   ├── mod.rs
│   ├── policy_reference.rs
│   ├── coverage_reference.rs
│   ├── coverage_validity.rs
│   ├── claim_reference.rs
│   └── loss_evidence.rs
│
├── contracts/
│   ├── mod.rs
│   ├── carriage_contract_reference.rs
│   ├── service_level_reference.rs
│   ├── contractual_exception.rs
│   └── fulfilment_evidence.rs
│
├── invoicing/
│   ├── mod.rs
│   ├── completed_service_fact.rs
│   ├── billing_input.rs
│   ├── commercial_snapshot.rs
│   └── invoice_reference.rs
│
├── payments/
│   ├── mod.rs
│   ├── fare_payment_reference.rs
│   ├── cash_collection_fact.rs
│   ├── pos_reference.rs
│   ├── remittance_fact.rs
│   ├── settlement_reference.rs
│   └── refund_reference.rs
│
├── taxation/
│   ├── mod.rs
│   ├── classification_reference.rs
│   ├── jurisdiction_reference.rs
│   └── taxable_activity_evidence.rs
│
├── compliance/
│   ├── mod.rs
│   ├── permit_reference.rs
│   ├── licence_reference.rs
│   ├── certificate_reference.rs
│   ├── requirement_reference.rs
│   └── compliance_evidence.rs
│
├── environmental/
│   ├── mod.rs
│   ├── distance_activity.rs
│   ├── fuel_activity.rs
│   ├── energy_activity.rs
│   ├── emissions_factor_reference.rs
│   └── environmental_evidence.rs
│
├── accounting/
│   ├── mod.rs
│   ├── economic_event_fact.rs
│   ├── recognition_request_reference.rs
│   ├── recognition_status.rs
│   └── commitment_receipt_reference.rs
│
└── documents/
    ├── mod.rs
    ├── document_reference.rs
    ├── document_type_binding.rs
    ├── operational_document_context.rs
    ├── extraction_binding.rs
    └── document_evidence.rs
```

These modules define Transport-side references and facts. Application coordinates the actual cross-domain calls.

### PART XLIII — Monetary integrity

### 61\. Financial input requirements

Transport must reuse the authoritative `vimbai_common::Money` type.

The following shall be prohibited for authoritative monetary operations:

* Binary floating-point money arithmetic.

* Silent currency conversion.

* Implicit rounding.

* Recalculation of historical prices using current price lists.

* Summing incompatible currencies.

* Inventing missing exchange rates.

* Creating independent debit and credit entries.

* Maintaining a parallel financial ledger.

Measurements such as fuel quantity, weight, distance and energy shall use approved exact or appropriately qualified measurement representations.

Sensor measurements must retain their uncertainty where applicable.

### 62\. Continuous financial processing

* Transportation operation recorded

* Operational facts validated

* Application coordinates applicable financial domains

* Accounting determines recognition and measurement

* Ledger Core commits the authorised financial transaction

* Commitment receipt linked to transportation evidence

* Financial reports become available at the committed checkpoint

Users must be able to view financial reports at any minute, hour, day, month or year without waiting for period closure.

Reports must distinguish committed financial facts from provisional or pending operational events.

A failed financial posting must not erase an actual completed transportation operation.

### PART XLIV — Operational reconciliation

### 63\. Transportation reconciliation

```text
src/reconciliation/
├── mod.rs
├── reconciliation_context.rs
├── reconciliation_period.rs
├── reconciliation_snapshot.rs
│
├── operations/
│   ├── mod.rs
│   ├── scheduled_vs_completed.rs
│   ├── planned_vs_actual_distance.rs
│   ├── passenger_count.rs
│   ├── ticket_redemption.rs
│   ├── freight_delivery.rs
│   ├── baggage_reconciliation.rs
│   └── fuel_consumption.rs
│
├── commercial/
│   ├── mod.rs
│   ├── fare_collection.rs
│   ├── driver_remittance.rs
│   ├── pos_binding.rs
│   ├── invoice_binding.rs
│   └── settlement_binding.rs
│
└── outcomes/
    ├── mod.rs
    ├── discrepancy.rs
    ├── unresolved_difference.rs
    ├── resolution_reference.rs
    └── reconciliation_receipt.rs
```

General financial reconciliation remains with the appropriate financial authority.

Transport reconciles independent operational facts and provides evidence.

### PART XLV — Performance and intelligence

### 64\. Operational measurements

```text
src/performance/
├── mod.rs
├── metric_definition.rs
├── fleet_utilisation.rs
├── vehicle_availability.rs
├── trip_completion_rate.rs
├── on_time_departure.rs
├── on_time_arrival.rs
├── passenger_load_factor.rs
├── cargo_load_factor.rs
├── passenger_distance.rs
├── freight_distance.rs
├── empty_running_distance.rs
├── fuel_efficiency.rs
├── maintenance_downtime.rs
├── delivery_success_rate.rs
└── operational_snapshot.rs
```

### 65\. Intelligent transportation assistance

```text
src/intelligence/
├── mod.rs
├── recommendation_context.rs
├── recommendation_reference.rs
├── recommendation_validation.rs
│
├── forecasting/
│   ├── mod.rs
│   ├── demand_forecast_binding.rs
│   ├── arrival_forecast_binding.rs
│   ├── delay_forecast_binding.rs
│   └── maintenance_forecast_binding.rs
│
├── optimisation/
│   ├── mod.rs
│   ├── route_recommendation.rs
│   ├── dispatch_recommendation.rs
│   ├── fleet_utilisation_recommendation.rs
│   └── capacity_recommendation.rs
│
└── simulation/
    ├── mod.rs
    ├── scenario_definition.rs
    ├── simulation_binding.rs
    ├── scenario_result_reference.rs
    └── recommendation_feedback.rs
```

Transport shall remain fully functional without AI.

Forecasting, general optimisation, statistical algorithms and intelligent analysis shall be reused rather than independently implemented.

Automated monitoring and recommendations must also comply with the applicable architectural decisions governing alerts and watchpoints.

### PART XLVI — Transportation documents

### 66\. Comprehensive document coverage

Transport shall integrate with the existing `platform/documents/` crate.

It shall not introduce another document storage, rendering, signing or OCR system.

### Commercial documents

| Document                   | Authoritative owner               |
| -------------------------- | --------------------------------- |
| Transportation quotation   | Catalogue or commercial authority |
| Service order              | Commercial order authority        |
| Transportation instruction | Transport                         |
| Freight quotation          | Catalogue                         |
| Charter quotation          | Catalogue                         |
| Rental quotation           | Catalogue                         |
| Carriage agreement         | Contracts                         |
| Freight contract           | Contracts                         |
| Rental agreement           | Contracts                         |
| Charter agreement          | Contracts                         |
| Service-level agreement    | Contracts                         |
| Subcontractor agreement    | Contracts                         |

### Passenger documents

| Document                    | Operational owner |
| --------------------------- | ----------------- |
| Passenger ticket            | Transport         |
| Boarding pass               | Transport         |
| Return ticket               | Transport         |
| Travel pass                 | Transport         |
| Period pass                 | Transport         |
| Group ticket                | Transport         |
| Reservation confirmation    | Transport         |
| Reservation cancellation    | Transport         |
| Passenger manifest          | Transport         |
| Passenger assistance record | Transport         |
| Denied boarding record      | Transport         |
| Passenger transfer record   | Transport         |

### Freight and logistics documents

| Document                      | Operational owner                  |
| ----------------------------- | ---------------------------------- |
| Waybill                       | Transport                          |
| Air waybill                   | Transport with contractual binding |
| Bill of lading                | Transport with contractual binding |
| Consignment note              | Transport                          |
| Electronic consignment note   | Transport                          |
| Freight manifest              | Transport                          |
| Cargo manifest                | Transport                          |
| Container manifest            | Transport                          |
| Loading instruction           | Transport                          |
| Load plan                     | Transport                          |
| Collection note               | Transport                          |
| Delivery note                 | Transport                          |
| Proof of delivery             | Transport                          |
| Carrier handover note         | Transport                          |
| Chain-of-custody record       | Transport                          |
| Cargo condition report        | Transport                          |
| Cargo damage report           | Transport                          |
| Failed delivery report        | Transport                          |
| Return shipment note          | Transport                          |
| Cold-chain temperature record | Transport                          |

### Fleet and operational documents

| Document                       | Operational owner |
| ------------------------------ | ----------------- |
| Vehicle registration reference | Transport         |
| Vehicle assignment record      | Transport         |
| Fleet register                 | Transport         |
| Route register                 | Transport         |
| Timetable                      | Transport         |
| Trip sheet                     | Transport         |
| Dispatch order                 | Transport         |
| Journey log                    | Transport         |
| Vehicle movement record        | Transport         |
| Depot arrival record           | Transport         |
| Depot departure record         | Transport         |
| Parking record                 | Transport         |
| Toll usage record              | Transport         |
| Vehicle handover report        | Transport         |
| Rental condition report        | Transport         |

### Maintenance and safety documents

| Document                     | Authoritative owner   |
| ---------------------------- | --------------------- |
| Maintenance request          | Transport             |
| Maintenance work order       | Maintenance authority |
| Workshop job card            | Maintenance authority |
| Service history              | Maintenance authority |
| Repair completion report     | Maintenance authority |
| Vehicle inspection checklist | Transport             |
| Pre-departure inspection     | Transport             |
| Post-trip inspection         | Transport             |
| Roadworthiness certificate   | External authority    |
| Defect report                | Transport             |
| Accident report              | Transport             |
| Incident report              | Transport             |
| Near-miss report             | Transport             |
| Breakdown report             | Transport             |
| Return-to-service record     | Transport             |

### Personnel documents

| Document               | Authoritative owner |
| ---------------------- | ------------------- |
| Driver assignment      | Transport           |
| Crew manifest          | Transport           |
| Duty roster            | Transport           |
| Driver logbook         | Transport           |
| Working-time record    | Transport           |
| Driver handover record | Transport           |
| Qualification evidence | Identity/Compliance |
| Driving licence        | External authority  |
| Payroll input sheet    | Transport           |
| Payslip                | Payroll             |

### Fuel and energy documents

| Document                      | Authoritative owner            |
| ----------------------------- | ------------------------------ |
| Fuel purchase receipt         | Commercial/financial authority |
| Fuel issue note               | Inventory authority            |
| Fuel return note              | Inventory authority            |
| Fuel consumption sheet        | Transport                      |
| Refuelling record             | Transport                      |
| Charging session record       | Transport                      |
| Energy consumption statement  | Transport                      |
| Fuel reconciliation statement | Transport                      |

### Regulatory and international documents

| Document                       | Authoritative owner                   |
| ------------------------------ | ------------------------------------- |
| Operating permit               | External authority                    |
| Route authorisation            | External authority                    |
| Vehicle licence                | External authority                    |
| International transit permit   | External authority                    |
| Customs declaration            | Applicable trade/compliance authority |
| Transit document               | Applicable trade authority            |
| Dangerous goods declaration    | Applicable regulated authority        |
| Inspection certificate         | External authority                    |
| Border crossing record         | Transport                             |
| Regulatory evidence submission | Compliance                            |

### Financial and reconciliation documents

| Document                         | Authoritative owner                    |
| -------------------------------- | -------------------------------------- |
| Invoice                          | Invoicing                              |
| Credit note                      | Invoicing                              |
| Debit note                       | Invoicing                              |
| Payment receipt                  | Applicable payment/financial authority |
| Daily collection sheet           | Transport                              |
| Driver remittance statement      | Transport                              |
| Fare reconciliation statement    | Transport                              |
| Trip reconciliation statement    | Transport                              |
| Freight reconciliation statement | Transport                              |
| Vehicle operating statement      | Transport/Reporting                    |
| Route profitability report       | Costing/Reporting                      |
| Financial statements             | Accounting/Reporting                   |

### Insurance and environmental documents

| Document                      | Authoritative owner         |
| ----------------------------- | --------------------------- |
| Insurance policy              | Insurance                   |
| Insurance certificate         | Insurance/external provider |
| Claim submission              | Insurance                   |
| Loss evidence report          | Transport                   |
| Environmental activity report | Transport                   |
| Emissions report              | Environmental               |
| Fuel activity evidence        | Transport                   |
| Energy activity evidence      | Transport                   |

### Public transportation documents

| Document                          | Authoritative owner            |
| --------------------------------- | ------------------------------ |
| Public service performance report | Transport                      |
| Subsidy service evidence          | Transport                      |
| Subsidy claim                     | Applicable financial authority |
| Concession performance report     | Transport                      |
| Accessibility compliance evidence | Transport/Compliance           |
| Service disruption notice         | Transport/Notifications        |

### 67\. Document lifecycle

* Create, receive, scan or import document

* Classify using the authoritative document registry

* Extract information using Multimodal and OCR+

* Validate transportation-specific facts

* Review and authorise through approved workflows

* Commit applicable operational records

* Coordinate financial processing where required

* Issue, distribute, verify and archive the document

All transportation documents shall support applicable revision history, provenance, signatures, access controls, retention, legal holds, portability, localisation and offline availability through the authoritative Documents component.

### PART XLVII — Security

### 68\. Zero-trust transportation operations

```text
src/security/
├── mod.rs
├── transport_security_context.rs
├── security_decision_binding.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── vehicle_authorisation.rs
│   ├── dispatch_authorisation.rs
│   ├── reservation_authorisation.rs
│   ├── ticket_authorisation.rs
│   ├── tracking_authorisation.rs
│   └── override_authorisation.rs
│
├── guards/
│   ├── mod.rs
│   ├── tenant_scope_guard.rs
│   ├── book_scope_guard.rs
│   ├── operator_scope_guard.rs
│   ├── resource_authority_guard.rs
│   ├── telemetry_source_guard.rs
│   ├── revision_guard.rs
│   └── evidence_guard.rs
│
└── evidence/
    ├── mod.rs
    ├── decision_reference.rs
    ├── assignment_evidence.rs
    ├── override_evidence.rs
    └── operational_change_evidence.rs
```

Transport shall reuse the expanded Security contract and existing RBAC/ABAC authorities.

It must not independently implement authentication, cryptographic algorithms, key management, approval engines, security policy evaluation or incident-response infrastructure.

### PART XLVIII — Privacy

### 69\. Transportation information protection

```text
src/privacy/
├── mod.rs
├── passenger_privacy.rs
├── driver_privacy.rs
├── location_privacy.rs
├── manifest_privacy.rs
├── cargo_confidentiality.rs
├── field_visibility_binding.rs
├── consent_binding.rs
├── disclosure_binding.rs
├── retention_binding.rs
└── privacy_verification.rs
```

Driver tracking must be limited to authorised purposes.

Passenger information, commercial routes, customer records and shipment information shall not be disclosed merely because a user can access another part of the same Book.

### PART XLIX — Concurrency and atomicity

### 70\. Transportation concurrency invariants

```text
src/concurrency/
├── mod.rs
├── expected_revision.rs
├── conditional_update.rs
├── reservation_conflict.rs
├── dispatch_conflict.rs
├── ticket_redemption_conflict.rs
├── vehicle_assignment_conflict.rs
├── driver_assignment_conflict.rs
├── capacity_conflict.rs
├── custody_conflict.rs
├── fencing_binding.rs
└── concurrency_verification.rs
```

| Concurrent operation                       | Required outcome                             |
| ------------------------------------------ | -------------------------------------------- |
| Two users reserve the final available seat | Capacity invariant preserved                 |
| Two dispatchers assign the same vehicle    | Incompatible assignments prevented           |
| Two devices redeem the same ticket         | Duplicate or provisional conflict identified |
| Driver assigned overlapping duties         | Conflict detected                            |
| Cargo transferred to two carriers          | Conflicting authoritative custody prevented  |
| Vehicle withdrawn during dispatch          | Eligibility revalidated                      |
| Same trip completed twice                  | One authoritative completion                 |
| Price changes during reservation           | Accepted quotation preserved                 |

Transport defines these invariants. Database and Runtime provide the underlying concurrency and transaction mechanisms.

### PART L — Idempotency

### 71\. Duplicate-safe operations

```text
src/idempotency/
├── mod.rs
├── operation_identity.rs
├── request_fingerprint_binding.rs
├── operation_receipt_binding.rs
├── duplicate_operation.rs
├── conflicting_request.rs
├── replay_validation.rs
└── idempotency_verification.rs
```

An identical retried operation must not create duplicate trips, reservations, tickets, fuel consumption records or financial recognition requests.

An operation identifier reused with different content must produce a conflict rather than silently overwrite the original operation.

### PART LI — Offline-first transportation

### 72\. Disconnected operations

```text
src/offline/
├── mod.rs
├── offline_transport_context.rs
├── local_fleet_snapshot.rs
├── local_schedule_snapshot.rs
├── local_trip_execution.rs
├── local_passenger_record.rs
├── local_ticket_issuance.rs
├── local_ticket_validation.rs
├── local_fuel_record.rs
├── local_delivery_evidence.rs
├── delegated_authority.rs
├── delegated_capacity.rs
├── deferred_verification.rs
├── provisional_operation.rs
├── sync_binding.rs
├── conflict_policy.rs
└── offline_verification.rs
```

### Offline operational guarantees

| Operation                     | Offline behaviour                                 |
| ----------------------------- | ------------------------------------------------- |
| Record passenger counts       | Supported                                         |
| Record completed trips        | Supported                                         |
| Record fuel consumption       | Supported                                         |
| Record cash collections       | Supported                                         |
| Capture delivery evidence     | Supported                                         |
| Issue tickets                 | Subject to delegated authority                    |
| Confirm shared reservations   | Requires delegated capacity or provisional status |
| Validate remote revocation    | Subject to evidence freshness                     |
| Perform financial recognition | Subject to local financial authority              |
| Synchronise records           | When connectivity becomes available               |

Unrestricted disconnected operation cannot simultaneously guarantee immediate global consistency for shared resources.

Transport shall use delegated authority, reservations, provisional states and reconciliation rather than falsely promise global availability.

### PART LII — Distributed transportation

### 73\. Distributed operational semantics

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
│
├── partitioning/
│   ├── mod.rs
│   ├── operator_partition.rs
│   ├── fleet_partition.rs
│   ├── resource_partition.rs
│   ├── trip_partition.rs
│   └── shipment_partition.rs
│
├── coordination/
│   ├── mod.rs
│   ├── resource_authority_binding.rs
│   ├── ownership_epoch.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   └── authority_transfer.rs
│
└── consistency/
    ├── mod.rs
    ├── reservation_consistency.rs
    ├── assignment_consistency.rs
    ├── custody_consistency.rs
    ├── partition_conflict.rs
    └── distributed_verification.rs
```

Transport shall not implement another consensus protocol, distributed database or replication engine.

Independent depots, vehicles, operators and Books should continue authorised operations during failures affecting unrelated partitions.

### PART LIII — Federation

### 74\. Independent transportation networks

```text
src/federation/
├── mod.rs
├── federated_operator_reference.rs
├── federated_service_reference.rs
├── inter_operator_agreement_reference.rs
├── shared_journey_reference.rs
├── shared_ticket_reference.rs
├── interline_reservation_binding.rs
├── carrier_handover.rs
├── cross_operator_custody.rs
├── settlement_reference.rs
├── disclosure_validation.rs
└── federation_verification.rs
```

Independent transportation operators shall be able to cooperate without surrendering control of their information to a central Vimbai installation.

Federated operations require explicit authority, trust, disclosure and reconciliation contracts.

### PART LIV — Resilience and recovery

### 75\. Transportation recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_dispatch.rs
├── interrupted_trip.rs
├── interrupted_reservation.rs
├── interrupted_ticket_issuance.rs
├── interrupted_custody_transfer.rs
├── interrupted_import.rs
├── uncertain_operation.rs
├── resource_reconciliation.rs
├── capacity_reconciliation.rs
├── operational_reconstruction.rs
├── recovery_checkpoint_binding.rs
└── recovery_verification.rs
```

### Mandatory failure behaviour

| Failure                    | Required response                              |
| -------------------------- | ---------------------------------------------- |
| Power loss                 | Recover durable operations                     |
| Network interruption       | Continue permitted local operations            |
| Notification failure       | Preserve completed transportation operation    |
| Accounting failure         | Retain pending recognition state               |
| Duplicate telemetry        | Prevent duplicate operational effect           |
| Corrupted projection       | Reconstruct from authoritative records         |
| External provider failure  | Isolate affected integration                   |
| Stale safety evidence      | Prevent prohibited assignments                 |
| Uncertain custody transfer | Reconcile before asserting completion          |
| Database interruption      | Return an accurate uncertain or failed outcome |
| Organisation failure       | Preserve unrelated organisation operations     |

### PART LV — Events and notifications

### 76\. Transportation domain events

```text
src/events/
├── mod.rs
├── event_definition.rs
├── event_registry.rs
├── event_context.rs
│
├── fleet/
│   ├── mod.rs
│   ├── vehicle_registered.rs
│   ├── vehicle_assigned.rs
│   └── vehicle_unavailable.rs
│
├── journeys/
│   ├── mod.rs
│   ├── trip_scheduled.rs
│   ├── trip_departed.rs
│   ├── trip_delayed.rs
│   ├── trip_arrived.rs
│   └── trip_completed.rs
│
├── commercial/
│   ├── mod.rs
│   ├── reservation_confirmed.rs
│   ├── ticket_issued.rs
│   └── ticket_redeemed.rs
│
├── freight/
│   ├── mod.rs
│   ├── cargo_loaded.rs
│   ├── custody_transferred.rs
│   └── shipment_delivered.rs
│
├── operations/
│   ├── mod.rs
│   ├── passenger_boarded.rs
│   ├── fuel_consumed.rs
│   ├── maintenance_required.rs
│   ├── inspection_failed.rs
│   └── incident_recorded.rs
│
└── publication_binding.rs
```

Transport owns event meaning.

Platform Events owns distribution, delivery and subscriptions. Notifications owns user communication. Webhooks owns authorised external webhook delivery.

### PART LVI — Persistence

### 77\. Storage contracts

```text
src/storage/
├── mod.rs
├── repository_contract.rs
├── operator_repository.rs
├── fleet_repository.rs
├── vehicle_repository.rs
├── network_repository.rs
├── route_repository.rs
├── schedule_repository.rs
├── trip_repository.rs
├── reservation_repository.rs
├── ticket_repository.rs
├── shipment_repository.rs
├── custody_repository.rs
├── telemetry_repository.rs
├── maintenance_repository.rs
│
├── requirements/
│   ├── mod.rs
│   ├── uniqueness.rs
│   ├── indexing.rs
│   ├── transactions.rs
│   ├── isolation.rs
│   ├── pagination.rs
│   └── retention.rs
│
└── storage_verification.rs
```

Transport specifies domain persistence requirements. It must not contain SQLite or PostgreSQL-specific business implementations.

### PART LVII — Queries and operational reporting

### 78\. Operational information access

```text
src/queries/
├── mod.rs
├── query_context.rs
├── query_scope.rs
├── snapshot_reference.rs
├── pagination_binding.rs
│
├── fleet/
│   ├── mod.rs
│   ├── fleet_status.rs
│   ├── resource_availability.rs
│   └── maintenance_status.rs
│
├── operations/
│   ├── mod.rs
│   ├── trip_history.rs
│   ├── route_operations.rs
│   ├── dispatch_status.rs
│   └── passenger_summary.rs
│
├── freight/
│   ├── mod.rs
│   ├── shipment_status.rs
│   ├── delivery_history.rs
│   └── custody_history.rs
│
└── reconciliation/
    ├── mod.rs
    ├── collection_summary.rs
    ├── unresolved_discrepancies.rs
    └── operational_summary.rs
```

Queries shall support authorised as-of snapshots and clearly identify data freshness.

Financial reporting remains with Reporting and Ledger Services.

### PART LVIII — Import, export and migration

### 79\. Transportation data portability

```text
src/portability/
├── mod.rs
├── portability_context.rs
│
├── import/
│   ├── mod.rs
│   ├── import_request.rs
│   ├── import_manifest.rs
│   ├── fleet_import.rs
│   ├── route_import.rs
│   ├── schedule_import.rs
│   ├── trip_import.rs
│   ├── shipment_import.rs
│   ├── telemetry_import.rs
│   ├── document_extraction_binding.rs
│   ├── identity_resolution_binding.rs
│   ├── staged_validation.rs
│   ├── import_checkpoint.rs
│   └── import_receipt.rs
│
└── export/
    ├── mod.rs
    ├── export_request.rs
    ├── export_scope.rs
    ├── export_snapshot.rs
    ├── fleet_export.rs
    ├── timetable_export.rs
    ├── trip_export.rs
    ├── shipment_export.rs
    ├── manifest_export.rs
    ├── disclosure_validation.rs
    ├── streaming_binding.rs
    └── export_receipt.rs
```

Transport operators shall be able to migrate from spreadsheets, paper trip books, paper tickets and existing transportation management systems.

Historical transportation imports must not automatically repost previously recognised financial transactions.

The proposed encrypted Book formats shall be owned by Books. Transport contributes authorised operational records and snapshot requirements.

### PART LIX — Resource management and scalability

### 80\. Workload contracts

```text
src/workloads/
├── mod.rs
├── workload_context.rs
├── fleet_workload.rs
├── reservation_workload.rs
├── dispatch_workload.rs
├── telemetry_workload.rs
├── ticketing_workload.rs
├── bulk_operation.rs
├── streaming_binding.rs
├── backpressure_binding.rs
├── resource_budget_binding.rs
└── workload_verification.rs
```

### Illustrative engineering scale targets

Individual operator

1–10 resources

Small operator

10–100 resources

Regional operator

100–10,000 resources

National network

100,000+ resources

Federated network

Millions of resources

Illustrative scale tiers, not benchmark results or imposed business limits. Bar lengths represent tiers rather than linear quantities.

There shall be no arbitrary business ceilings on vehicles, routes, trips, passengers or shipments.

Configurable resource budgets, bounded queues, safe pagination and workload isolation remain mandatory.

### PART LX — Configuration and extensibility

### 81\. Declarative transportation catalogue

```text
transport/catalog/
├── schemas/
│   ├── mode-definition.schema.json
│   ├── capability.schema.json
│   ├── constraint.schema.json
│   ├── measurement-binding.schema.json
│   └── configuration.schema.json
│
├── capabilities/
│   ├── passenger_carriage/
│   ├── freight_carriage/
│   ├── scheduled_movement/
│   ├── on_demand_movement/
│   ├── rental/
│   ├── charter/
│   ├── custody/
│   └── specialised_handling/
│
├── constraints/
│   ├── capacity/
│   ├── qualifications/
│   ├── operational_availability/
│   ├── accessibility/
│   └── safety/
│
└── compatibility/
```

This replaces the original proposed hardcoded industry-profile hierarchy.

A kombi operator and an airline shall configure different capabilities and constraints using shared operational foundations, subject to repository governance.

### PART LXI — Policies

### 82\. Transportation-specific policy data

```text
transport/policies/
├── README.md
├── schemas/
├── capacity/
├── resource_eligibility/
├── route_restrictions/
├── scheduling/
├── reservations/
├── ticket_entitlements/
├── cargo_handling/
├── custody/
├── personnel_qualifications/
├── duty_periods/
├── maintenance_requirements/
├── inspections/
├── accessibility/
└── operational_reconciliation/
```

These shall contain transportation-specific constraints only.

General security, privacy, approval, compliance and retention policies shall remain with their respective authorities.

### PART LXII — International standards

### 83\. Standards interoperability

```text
transport/standards/
├── README.md
│
├── public_transport/
│   ├── gtfs/
│   ├── gtfs_realtime/
│   ├── netex/
│   └── siri/
│
├── freight/
│   ├── uncefact/
│   ├── electronic_consignment/
│   └── container_identification/
│
├── aviation/
│   ├── iata_bindings/
│   └── icao_references/
│
├── maritime/
│   ├── imo_references/
│   └── dcsa_bindings/
│
├── safety/
│   └── iso_39001/
│
└── environmental/
    └── iso_14083/
```

These are proposed interoperability targets, not claims of certification or existing implementation.

General standards definitions shall be reused from the authoritative Standards component where available. Transport shall retain only transportation-specific mappings and conformance requirements.

### PART LXIII — Machine-readable contracts

### 84\. Contract families

```text
transport/contracts/
├── README.md
├── ownership-registry.json
├── requirements-registry.json
├── compatibility-registry.json
│
├── entities/
│   ├── operator.schema.json
│   ├── fleet.schema.json
│   ├── vehicle.schema.json
│   ├── network.schema.json
│   ├── route.schema.json
│   ├── facility.schema.json
│   ├── schedule.schema.json
│   ├── journey.schema.json
│   ├── trip.schema.json
│   ├── dispatch.schema.json
│   ├── capacity.schema.json
│   ├── reservation.schema.json
│   ├── ticket.schema.json
│   ├── shipment.schema.json
│   ├── cargo.schema.json
│   ├── manifest.schema.json
│   ├── custody.schema.json
│   ├── delivery-evidence.schema.json
│   ├── duty-period.schema.json
│   ├── energy-consumption.schema.json
│   ├── inspection.schema.json
│   ├── incident.schema.json
│   ├── telemetry.schema.json
│   └── reconciliation.schema.json
│
├── commands/
├── queries/
├── events/
├── receipts/
├── errors/
├── state_machines/
├── integration/
└── conformance/
```

Every contract must specify ownership, versioning, required fields, scope, validation, invariants, compatibility and failure semantics.

Public wire schemas must reconcile with the authoritative Wire adapter and root contract registry.

### PART LXIV — Technical specifications

### 85\. Normative specifications

```text
transport/specifications/
├── TRANSPORT-OPERATION.md
├── TRANSPORT-IDENTITY.md
├── TRANSPORT-MEASUREMENTS.md
├── TRANSPORT-CAPACITY.md
├── TRANSPORT-RESERVATION.md
├── TRANSPORT-TICKETING.md
├── TRANSPORT-CUSTODY.md
├── TRANSPORT-MANIFEST.md
├── TRANSPORT-TELEMETRY.md
├── TRANSPORT-RECONCILIATION.md
├── TRANSPORT-OFFLINE-AUTHORITY.md
├── TRANSPORT-FEDERATION.md
└── TRANSPORT-EVENTS.md
```

Each specification shall reference the authoritative Transport contract and applicable shared contracts.

Repeated requirements shall have one normative definition and traceable references.

### PART LXV — Fundamental guarantees

### 86\. Mandatory engineering invariants

| ID      | Guarantee                                       |
| ------- | ----------------------------------------------- |
| TRN-001 | Stable operational identities                   |
| TRN-002 | Book and tenant isolation                       |
| TRN-003 | Explicit operational authority                  |
| TRN-004 | No duplicate financial asset authority          |
| TRN-005 | No duplicate financial ledger                   |
| TRN-006 | Exact monetary inputs                           |
| TRN-007 | Explicit measurement units                      |
| TRN-008 | Atomic operational commitments                  |
| TRN-009 | Concurrent capacity correctness                 |
| TRN-010 | Duplicate-safe operations                       |
| TRN-011 | Traceable custody transfers                     |
| TRN-012 | Historical revision preservation                |
| TRN-013 | Deterministic validated decisions               |
| TRN-014 | Mandatory safety enforcement                    |
| TRN-015 | Authoritative qualification evidence            |
| TRN-016 | Explicit provisional states                     |
| TRN-017 | Offline operational continuity                  |
| TRN-018 | Recoverable interrupted operations              |
| TRN-019 | No unauthorised money movement                  |
| TRN-020 | No silent financial recognition                 |
| TRN-021 | Authoritative financial commitment receipts     |
| TRN-022 | Historical commercial price preservation        |
| TRN-023 | Privacy-preserving passenger records            |
| TRN-024 | Authorised location tracking                    |
| TRN-025 | Explicit telemetry freshness                    |
| TRN-026 | Durable operational evidence                    |
| TRN-027 | No silent conflict resolution of critical facts |
| TRN-028 | Independent organisation failure isolation      |
| TRN-029 | Database neutrality                             |
| TRN-030 | Self-hosting compatibility                      |
| TRN-031 | Authorised data portability                     |
| TRN-032 | No arbitrary business capacity ceilings         |
| TRN-033 | Configurable resource budgets                   |
| TRN-034 | Backward compatibility                          |
| TRN-035 | Safe Rust                                       |
| TRN-036 | No competing security engine                    |
| TRN-037 | No competing document engine                    |
| TRN-038 | No competing replication engine                 |
| TRN-039 | Independent verification                        |
| TRN-040 | Full requirement-to-evidence traceability       |

### PART LXVI — Testing

### 87\. Verification structure

```text
transport/tests/
├── support/
├── conformance/
├── integration/
├── foundation/
├── operators/
├── modes/
├── demand/
├── services/
├── orders/
├── fleet/
├── vehicles/
├── networks/
├── routes/
├── facilities/
├── schedules/
├── journeys/
├── trips/
├── dispatch/
├── passengers/
├── capacity/
├── reservations/
├── ticketing/
├── revenue_protection/
├── fares/
├── freight/
├── cargo/
├── load_planning/
├── manifests/
├── baggage/
├── lost_property/
├── logistics/
├── custody/
├── proof_of_delivery/
├── courier/
├── personnel/
├── energy/
├── maintenance/
├── inspections/
├── safety/
├── telematics/
├── tracking/
├── traffic/
├── rental/
├── charter/
├── mobility/
├── public_transport/
├── concessions/
├── subsidies/
├── cross_border/
├── subcontracting/
├── infrastructure/
├── tolls/
├── disruptions/
├── emergency_transport/
├── service_quality/
├── accessibility/
├── integration_contracts/
├── reconciliation/
├── performance/
├── security/
├── privacy/
├── concurrency/
├── idempotency/
├── offline/
├── distributed/
├── federation/
├── recovery/
├── portability/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fault_injection/
└── scale/
```

### 88\. Mandatory acceptance scenarios

| Scenario                            | Expected result                         |
| ----------------------------------- | --------------------------------------- |
| Register one vehicle                | Stable operational identity             |
| Reference an existing fixed asset   | No duplicate financial asset            |
| Assign unavailable vehicle          | Rejected                                |
| Assign unqualified driver           | Rejected                                |
| Mandatory inspection fails          | Prohibited operation prevented          |
| Concurrent final-seat reservations  | Capacity invariant preserved            |
| Duplicate ticket redemption         | Detected or explicitly reconciled       |
| Anonymous passenger recording       | Supported                               |
| Complete authorised trip offline    | Durable local outcome                   |
| Reserve unavailable remote capacity | Not falsely confirmed                   |
| Record fuel consumption             | Quantity, unit and provenance preserved |
| Import duplicate trip               | No duplicate effect                     |
| Transfer cargo custody              | Traceable authorised handover           |
| Partial shipment delivery           | Explicit partial outcome                |
| Receive stale GPS observation       | Staleness identified                    |
| Record fare collection              | No money movement by Vimbai             |
| Change commercial price             | Historical quotation preserved          |
| Complete transportation service     | Validated recognition facts produced    |
| Financial posting fails             | Recoverable pending recognition         |
| Fleet partition fails               | Unrelated partitions continue           |
| Cross-Book access attempted         | Rejected                                |
| Restore corrupted projection        | Authoritative reconstruction            |
| Retry interrupted operation         | No duplicate commitment                 |
| Import historical transportation    | No unintended financial reposting       |
| Unauthorised document disclosure    | Rejected                                |
| Unsafe Rust introduced              | Verification failure                    |

### PART LXVII — Benchmarks

### 89\. Performance assurance

```text
transport/benches/
├── vehicle_registration.rs
├── fleet_lookup.rs
├── network_lookup.rs
├── route_lookup.rs
├── schedule_resolution.rs
├── concurrent_dispatch.rs
├── concurrent_reservations.rs
├── ticket_validation.rs
├── passenger_processing.rs
├── shipment_processing.rs
├── cargo_custody.rs
├── telemetry_streaming.rs
├── trip_completion.rs
├── operational_reconciliation.rs
├── bulk_import.rs
├── distributed_fleet.rs
├── tenant_isolation.rs
├── offline_operations.rs
├── recovery.rs
└── large_transport_network.rs
```

Benchmarks shall measure throughput, latency, memory consumption, storage growth, contention, recovery time and correctness under concurrency.

Low-powered mobile devices and intermittent connectivity must be included in verification.

### PART LXVIII — Fixtures and examples

### 90\. Verification datasets

```text
transport/fixtures/
├── synthetic_operators/
├── synthetic_fleets/
├── networks/
├── routes/
├── schedules/
├── trips/
├── reservations/
├── tickets/
├── shipments/
├── manifests/
├── custody/
├── telemetry/
├── documents/
├── corrupted_inputs/
├── concurrent_operations/
├── offline_operations/
├── recovery_scenarios/
└── interoperability/
```

### 91\. Executable examples

```text
transport/examples/
├── single_vehicle_operator.rs
├── household_vehicle_usage.rs
├── passenger_transport.rs
├── freight_transport.rs
├── courier_delivery.rs
├── vehicle_rental.rs
├── multimodal_journey.rs
├── public_service_operations.rs
├── offline_trip_recording.rs
├── concurrent_reservations.rs
├── cargo_custody.rs
├── daily_reconciliation.rs
└── financial_integration.rs
```

Examples may illustrate industries without making industry-specific business assumptions part of the canonical implementation.

### PART LXIX — Comprehensive engineering documentation

### 92\. Required master documents

```text
transport/
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── TRANSPORT-DESIGN.md
└── TRANSPORT-CONTRACT.md
```

`TRANSPORT-DESIGN.md` shall explain the architecture.

`TRANSPORT-CONTRACT.md` shall establish normative responsibilities, invariants, public interfaces and acceptance requirements.

### 93\. Supporting engineering documents

```text
transport/docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── STATE_MACHINES.md
├── MEASUREMENT_INTEGRITY.md
├── MONETARY_INTEGRITY.md
├── OPERATIONAL_SAFETY.md
├── CONFIGURATION.md
├── EXTENSIBILITY.md
│
├── CATALOGUE_INTEGRATION.md
├── ASSETS_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── COSTING_INTEGRATION.md
├── PAYROLL_INTEGRATION.md
├── INSURANCE_INTEGRATION.md
├── CONTRACTS_INTEGRATION.md
├── INVOICING_INTEGRATION.md
├── PAYMENTS_INTEGRATION.md
├── RECEIVABLES_INTEGRATION.md
├── PAYABLES_INTEGRATION.md
├── TAXATION_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── LEDGER_INTEGRATION.md
├── REPORTING_INTEGRATION.md
├── ENVIRONMENTAL_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── PLATFORM_IDENTITY_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── APPLICATION_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── DATABASE_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── NOTIFICATIONS_INTEGRATION.md
├── INTEGRATIONS_CONTRACT.md
│
├── PRIVACY.md
├── CONCURRENCY.md
├── IDEMPOTENCY.md
├── OFFLINE_INTEGRATION.md
├── DISTRIBUTED_OPERATIONS.md
├── FEDERATION.md
├── RESILIENCE.md
├── RECOVERY.md
├── RESOURCE_MANAGEMENT.md
├── SCALABILITY.md
├── INTEROPERABILITY.md
├── ACCESSIBILITY.md
├── INTERNATIONALISATION.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### 94\. Architecture documentation

```text
transport/docs/architecture/
├── overview.md
├── domain-boundaries.md
├── dependency-architecture.md
├── canonical-model.md
├── transportation-capabilities.md
├── operator-model.md
├── demand-model.md
├── fleet-model.md
├── vehicle-model.md
├── network-model.md
├── route-model.md
├── facility-model.md
├── schedule-model.md
├── journey-model.md
├── trip-model.md
├── dispatch-model.md
├── passenger-model.md
├── capacity-model.md
├── reservation-model.md
├── ticketing-model.md
├── fare-context.md
├── freight-model.md
├── cargo-model.md
├── manifest-model.md
├── chain-of-custody.md
├── logistics-model.md
├── personnel-model.md
├── energy-management.md
├── maintenance.md
├── inspections.md
├── safety.md
├── telematics.md
├── tracking.md
├── rental.md
├── charter.md
├── public-transport.md
├── cross-border-transport.md
├── financial-integration.md
├── document-integration.md
├── security-architecture.md
├── privacy-architecture.md
├── concurrency-model.md
├── offline-model.md
├── distributed-model.md
├── federation-model.md
├── recovery-model.md
└── scalability-model.md
```

### 95\. Subsystem documentation

```text
transport/docs/subsystems/
├── foundation/
├── operators/
├── modes/
├── demand/
├── services/
├── orders/
├── fleet/
├── vehicles/
├── networks/
├── routes/
├── facilities/
├── schedules/
├── journeys/
├── trips/
├── dispatch/
├── passengers/
├── capacity/
├── reservations/
├── ticketing/
├── revenue_protection/
├── fares/
├── freight/
├── cargo/
├── load_planning/
├── manifests/
├── baggage/
├── lost_property/
├── logistics/
├── custody/
├── proof_of_delivery/
├── courier/
├── personnel/
├── energy/
├── maintenance/
├── inspections/
├── safety/
├── telematics/
├── tracking/
├── traffic/
├── rental/
├── charter/
├── mobility/
├── public_transport/
├── concessions/
├── subsidies/
├── cross_border/
├── subcontracting/
├── infrastructure/
├── tolls/
├── disruptions/
├── emergency_transport/
├── service_quality/
├── accessibility/
├── integration/
├── reconciliation/
├── performance/
├── intelligence/
├── security/
├── privacy/
├── concurrency/
├── idempotency/
├── offline/
├── distributed/
├── federation/
├── recovery/
├── events/
├── storage/
├── queries/
├── portability/
└── workloads/
```

Every subsystem and nested subsystem shall have its own design contract.

### 96\. Independent per-file documentation

The component documentation hierarchy shall mirror the source hierarchy.

```text
transport/docs/components/
├── lib.md
├── error.md
│
├── fleet/
│   ├── mod.md
│   ├── fleet.md
│   ├── fleet_registry.md
│   ├── fleet_configuration.md
│   ├── fleet_membership.md
│   ├── fleet_assignment.md
│   └── lifecycle/
│       ├── mod.md
│       ├── creation.md
│       ├── activation.md
│       ├── reorganisation.md
│       └── retirement.md
│
├── reservations/
│   ├── mod.md
│   ├── reservation.md
│   ├── reservation_registry.md
│   └── lifecycle/
│       ├── mod.md
│       ├── hold.md
│       ├── confirmation.md
│       ├── modification.md
│       ├── expiration.md
│       ├── cancellation.md
│       └── fulfilment.md
│
└── ...every remaining source component
```

Every implementation file shall have an independent engineering contract covering:

```text
DOCUMENT_ID
COMPONENT_PATH
STATUS
PURPOSE
SCOPE
OWNERSHIP
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
CONSUMERS
PUBLIC_CONTRACT
INPUTS
OUTPUTS
PRECONDITIONS
POSTCONDITIONS
DOMAIN_INVARIANTS
ALGORITHMS
STATE_MODEL
STATE_TRANSITIONS
VALIDATION
PERSISTENCE
MEASUREMENT_REQUIREMENTS
MONETARY_REQUIREMENTS
OPERATIONAL_SAFETY
SECURITY
PRIVACY
ATOMICITY
CONSISTENCY
ISOLATION
DURABILITY
DETERMINISM
CONCURRENCY
IDEMPOTENCY
OFFLINE_BEHAVIOUR
DISTRIBUTED_BEHAVIOUR
RESOURCE_REQUIREMENTS
SCALABILITY
FAILURE_SEMANTICS
RECOVERY
OBSERVABILITY
COMPATIBILITY
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY
```

### 97\. Operations and verification documentation

```text
transport/docs/
├── operations/
│   ├── deployment.md
│   ├── configuration.md
│   ├── resource-management.md
│   ├── operational-monitoring.md
│   ├── failure-handling.md
│   ├── disaster-recovery.md
│   ├── data-migration.md
│   └── troubleshooting.md
│
├── verification/
│   ├── test-strategy.md
│   ├── conformance-matrix.md
│   ├── security-verification.md
│   ├── financial-integrity-verification.md
│   ├── concurrency-verification.md
│   ├── offline-verification.md
│   ├── distributed-verification.md
│   ├── recovery-verification.md
│   ├── scalability-verification.md
│   └── acceptance-matrix.md
│
└── evidence/
    ├── repository-baseline.md
    ├── dependency-evidence.md
    ├── architectural-decisions.md
    ├── contract-reconciliation.md
    ├── test-evidence/
    ├── benchmark-evidence/
    ├── security-evidence/
    └── readiness-evidence/
```

The required traceability chain is:

```text
Institutional requirement
    → Architecture
    → Normative contract
    → Subsystem design
    → Per-file design
    → Implementation
    → Verification
    → Evidence
    → Readiness assessment
```

### PART LXX — User experience

### 98\. Illustrative transportation workspace

### Transport

Company Book · Daily operations

Operational

Fleet

### 12

10 operational

Trips today

### 84

76 completed

Fare collections

### $1,368

Operating expenses

### $720

Fleet availability

In service

8

Available

2

Maintenance

1

Unavailable

1

Fleet

Trips

Drivers

Tickets

Fuel

Maintenance

Freight

Reports

Dispatch

Illustrative interface with fictional operational figures.

The actual user interface belongs to the presentation layer.

A single-vehicle operator should not be overwhelmed with airline, maritime, railway or multinational logistics functionality.

Capabilities shall be presented according to the applicable Book, authorised permissions, configured operations and commercial entitlements.

### PART LXXI — Practical kombi operator example

### 99\. Daily transportation operations

### Daily transport business simulator

Illustrative USD figures

Vehicles

5

Trips per vehicle

8

Average passengers per trip

18

Fare per passenger ($)

Fuel per vehicle ($)

Wages per vehicle ($)

Other costs per vehicle ($)

Daily fare revenue

### $720.00

Daily operating costs

### $375.00

Operating surplus

### $345.00

Passenger journeys

### 720

Revenue

$720.00

Expenses

$375.00

Operating surplus excludes any unentered depreciation, financing costs, taxes and other obligations. Passenger capacity must comply with lawful vehicle limits. Simulator ranges are illustrative.

### 100\. Vehicle collection reconciliation

| Record                    | Illustrative amount |
| ------------------------- | ------------------- |
| Passenger journeys        | 144                 |
| Fare per passenger        | $1.00               |
| Expected collections      | $144.00             |
| Actual collections        | $144.00             |
| Authorised fuel expense   | $35.00              |
| Authorised driver expense | $25.00              |
| Other authorised expenses | $15.00              |
| Expected net remittance   | $69.00              |
| Actual net remittance     | $65.00              |
| Unresolved difference     | $4.00               |

Transport shall identify the difference and preserve the underlying evidence.

It must not automatically classify the difference as theft, financial loss or driver liability.

### PART LXXII — Consolidated source structure

### 101\. Complete proposed Transport crate

```text
rust/crates/domains/transport/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── CHANGELOG.md
├── TRANSPORT-DESIGN.md
├── TRANSPORT-CONTRACT.md
│
├── contracts/
├── specifications/
├── catalog/
├── policies/
├── standards/
├── migrations/
├── fixtures/
├── locales/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── foundation/
│   ├── contracts/
│   ├── configuration/
│   ├── operators/
│   ├── modes/
│   ├── demand/
│   ├── services/
│   ├── orders/
│   ├── fleet/
│   ├── vehicles/
│   ├── networks/
│   ├── routes/
│   ├── facilities/
│   ├── schedules/
│   ├── journeys/
│   ├── trips/
│   ├── dispatch/
│   ├── passengers/
│   ├── capacity/
│   ├── reservations/
│   ├── ticketing/
│   ├── revenue_protection/
│   ├── fares/
│   ├── freight/
│   ├── cargo/
│   ├── load_planning/
│   ├── manifests/
│   ├── baggage/
│   ├── lost_property/
│   ├── logistics/
│   ├── custody/
│   ├── proof_of_delivery/
│   ├── courier/
│   ├── personnel/
│   ├── energy/
│   ├── maintenance/
│   ├── inspections/
│   ├── safety/
│   ├── telematics/
│   ├── tracking/
│   ├── traffic/
│   ├── rental/
│   ├── charter/
│   ├── mobility/
│   ├── public_transport/
│   ├── concessions/
│   ├── subsidies/
│   ├── cross_border/
│   ├── subcontracting/
│   ├── infrastructure/
│   ├── tolls/
│   ├── disruptions/
│   ├── emergency_transport/
│   ├── service_quality/
│   ├── accessibility/
│   ├── integration/
│   ├── reconciliation/
│   ├── performance/
│   ├── intelligence/
│   ├── security/
│   ├── privacy/
│   ├── concurrency/
│   ├── idempotency/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── recovery/
│   ├── events/
│   ├── storage/
│   ├── queries/
│   ├── portability/
│   └── workloads/
│
├── tests/
├── benches/
└── examples/
```

These are logical responsibility boundaries. They must not be implemented as empty placeholder files or unnecessary abstractions.

### PART LXXIII — Implementation roadmap

### 102\. Dependency-first implementation

| Phase | Required work                                       |
| ----- | --------------------------------------------------- |
| 1     | Complete repository-wide discovery                  |
| 2     | Reconcile AGENTS, ADRs and accepted roadmap         |
| 3     | Identify overlapping existing functionality         |
| 4     | Freeze responsibility and dependency contracts      |
| 5     | Establish canonical foundations                     |
| 6     | Implement operators and transportation capabilities |
| 7     | Implement fleet and resource management             |
| 8     | Implement networks, routes and facilities           |
| 9     | Implement demand, schedules and journeys            |
| 10    | Implement dispatch and operational execution        |
| 11    | Implement passengers, capacity and reservations     |
| 12    | Implement ticketing and revenue protection          |
| 13    | Implement freight, cargo and manifests              |
| 14    | Implement logistics, custody and delivery           |
| 15    | Implement personnel and duties                      |
| 16    | Implement fuel, maintenance and inspections         |
| 17    | Implement operational safety                        |
| 18    | Implement tracking and telemetry                    |
| 19    | Implement rental, charter and mobility              |
| 20    | Implement public and international operations       |
| 21    | Integrate Catalogue and financial domains           |
| 22    | Integrate Documents and Multimodal                  |
| 23    | Implement operational reconciliation                |
| 24    | Integrate Security and access control               |
| 25    | Verify concurrency and idempotency                  |
| 26    | Integrate offline and distributed operation         |
| 27    | Establish federation and recovery                   |
| 28    | Complete interoperability and portability           |
| 29    | Complete conformance and scalability verification   |
| 30    | Assess implementation and production readiness      |

### PART LXXIV — D4 readiness requirements

### 103\. Design freeze criteria

### D4 design readiness checklist

0/15

Repository-wide discovery completed

Applicable AGENTS and ADRs reconciled

Responsibility ownership frozen

Cross-domain contracts reconciled

Canonical data model completed

All operational invariants specified

State machines independently specified

Security integration contract verified

Financial integration contract verified

Offline and concurrency contracts completed

Every source file independently documented

Machine-readable contracts validated

Acceptance criteria mapped to requirements

Migration and recovery designs completed

Outstanding architectural conflicts resolved

This is a manual verification checklist, not an automated repository assessment or readiness certification.

D4 readiness shall be established through repository evidence and completed design contracts, not merely by the size of this specification.

### PART LXXV — Final repository assessment

### 104\. Verification status

| Requirement                              | Status                  |
| ---------------------------------------- | ----------------------- |
| Repository accessed again                | Verified                |
| Current inspection commit identified     | Verified                |
| Transport directory checked              | Verified                |
| Existing Transport crate                 | Missing at queried path |
| Workspace manifest inspected             | Verified                |
| Root governance inspected                | Partial                 |
| Existing Assets module inspected         | Partial                 |
| Existing inventory valuation inspected   | Partial                 |
| Costing module declarations              | Verified                |
| Payroll module declarations              | Verified                |
| Payments noncustodial principle          | Verified                |
| Documents module declarations            | Verified                |
| Common monetary type                     | Verified                |
| Published Security module declarations   | Verified                |
| Unpublished expanded Security interfaces | Not accessible          |
| Comprehensive repository-wide discovery  | Outstanding             |
| Proposed Transport architecture          | Specified               |
| Transportation document coverage         | Specified               |
| Independent per-file design contracts    | Outstanding             |
| Cross-crate contract reconciliation      | Outstanding             |
| Implementation                           | Not performed           |
| Compilation and testing                  | Not performed           |
| D4 certification                         | Outstanding             |

### 105\. Ultimate architectural position

Road

Rail

Air

Maritime

Freight

Mobility

### VIMBAI TRANSPORT

Universal transportation operations

Demand · Fleet · Journeys · Passengers · Freight · Logistics · Safety · Fulfilment

Catalogue

Assets

Inventory

Costing

Payroll

Insurance

Payments

Contracts

Documents

Application orchestration

Accounting

Ledger Core

Financial truth

This rewritten design incorporates the original Transport architecture, the additional transportation subsystems we discussed, comprehensive transportation document coverage, independent engineering documentation, continuous accounting, security, concurrency, resilience, offline operation, distributed operation and federation.

I have also consolidated overlapping responsibilities, replaced the proposed industry-specific profile hierarchy with declarative capabilities, and separated transportation operations from general financial and platform infrastructure.

The repository was inspected at commit `334d4cda4484029fcb7ffbea7570813c8f456b80`. Inspection was targeted rather than exhaustive. The proposed package name, directory hierarchy and new contracts remain design decisions requiring reconciliation. No repository files have been modified.

Vimbai Transport should enable an individual operating one kombi and an international transportation network to use the same underlying architecture without compromising financial correctness, sovereignty, operational safety or the authority of Ledger Core.


## Late telemetry fills history without rewinding current view

### Ownership

This file owns qualified observation ordering and history repair.

### Does not own

This file does not own authorizing movement, issuing device trust or expanding location disclosure.

### Invariants

Keep observed and received times separate. Dedupe by installation epoch and original source sequence; changed payload conflicts. A late qualified observation can fill gap, never rolls back newer current view. Revocation applies to disclosure even if capture authorized.

### Integration

~~~text
Qualified scoped observation
   ↓
Late telemetry fills history without rewinding current view
   ↓
Fleet coverage and history
~~~

### Scalability

Page frozen ranges with visible gaps.

### Determinism

Use original installation/epoch and sequence, not arrival order.

### Resource safety

Protect precise positions under current scope.

### Errors

ObservationIdentityConflict, CoverageIncomplete, ScopeDenied.

### Serialization

Installation/sequence, observed/received times, visibility and coverage.

### Testing

**Proposed; NotRun.** Late 8 fills gap 7–9, 9 remains current. Retry 8 adds nothing and foreign scope sees no location.
