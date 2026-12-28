**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Maintenance and Reliability Management Infrastructure

### MAINTENANCE-DESIGN.md

| Specification               | Definition                                                              |
| --------------------------- | ----------------------------------------------------------------------- |
| Repository                  | Benwellonedge28/Vimbai                                                  |
| Target directory            | rust/crates/domains/maintenance/                                        |
| Proposed package            | vimbai_service_maintenance                                              |
| Architectural layer         | Business domain                                                         |
| Implementation language     | Safe Rust                                                               |
| Target design readiness     | D4                                                                      |
| Architecture                | Modular, deterministic, concurrent, resilient and extensible            |
| Deployment                  | Offline-first, local, self-hosted, distributed and federated            |
| Operational authority       | Maintenance, equipment condition, reliability and maintenance execution |
| Financial posting authority | Ledger Core                                                             |
| Scalability                 | Individual possessions to international industrial infrastructure       |
| Document status             | Proposed architecture                                                   |

### Part I — Repository inspection

### 1\. Verified repository baseline

I accessed the actual Vimbai repository through the Mukandara Repository Manager and inspected all four pages of the business domain directory inventory, containing 339 entries.

The inspected commit is:

```text
7404b1fa7b994267ac52ec16d564db429659ee18
```

[View the inspected repository](https://github.com/Benwellonedge28/Vimbai/tree/7404b1fa7b994267ac52ec16d564db429659ee18/rust/crates/domains).

### 1.1 Current repository status

| Component              | Verified status           |
| ---------------------- | ------------------------- |
| domains/maintenance/   | Does not exist            |
| domains/assets/        | Implementation and design |
| domains/transport/     | Design document           |
| domains/manufacturing/ | Design document           |
| domains/projects/      | Design document           |
| domains/inventory/     | Design document           |
| domains/procurement/   | Design document           |
| domains/purchases/     | Design document           |
| domains/logistics/     | Design document           |
| domains/costing/       | Implementation and design |
| domains/contracts/     | Design document           |
| domains/automation/    | Implementation and design |
| domains/workflow/      | Implementation and design |
| domains/environmental/ | Design document           |
| domains/risk/          | Design document           |
| domains/insurance/     | Design document           |

The recently designed Purchases, Manufacturing and Projects domains are now present in the repository.

The Maintenance crate must therefore be introduced as a new domain while extending and integrating the existing architecture.

It must not replace the Assets crate or establish a competing asset register.

### 2\. Existing implementation findings

### 2.1 Fixed Assets Register

I inspected:

```text
rust/crates/domains/assets/src/fixed_assets_register.rs
```

The existing implementation contains 40,292 characters of Rust source and manages asset registration, depreciation, accumulated depreciation, net book value and disposal.

It already uses `vimbai_common::Money` for exact monetary amounts.

However, the inspected source documents several behaviours that must be reconciled with Maintenance.

| Existing behaviour                                    | Required architectural treatment                                               |
| ----------------------------------------------------- | ------------------------------------------------------------------------------ |
| Seven fixed asset categories                          | Extensible asset classification                                                |
| Three supported depreciation methods                  | Preserve accounting authority while expanding applicable methods within Assets |
| Asset reaching salvage value receives disposed status | Separate financial depreciation status from physical operational status        |
| Time-based depreciation uses a 365-day basis          | Apply the appropriate accounting and calendar policy                           |
| Register and schedule share the same asset records    | Preserve one authoritative asset register                                      |

The third finding is particularly important.

A fully depreciated vehicle, machine or building may remain operational for many years.

Maintenance must not treat a fully depreciated asset as physically disposed merely because the existing financial register uses that status.

The correction belongs within Assets, with Maintenance consuming explicit operational eligibility and asset lifecycle evidence.

### 2.2 Asset schedules

I inspected:

```text
rust/crates/domains/assets/src/asset_schedule.rs
```

The existing implementation reads the same authoritative asset records as the fixed assets register.

The inspected code also contains:

* A fixed 1,000-record retrieval limit.

* Missing monetary aliases that can resolve to zero.

* A documented schedule retrieval operation that generates and stores a new schedule.

Maintenance shall not reproduce these behaviours.

A maintenance schedule and a financial depreciation schedule are fundamentally different.

Maintenance schedules determine when servicing, inspections, replacements or repairs are required. Assets schedules determine financial measurement and reporting.

### 2.3 Job Costing

I inspected:

```text
rust/crates/domains/costing/src/job_costing.rs
```

The existing implementation already manages job records, cost entries and running cost totals using exact Money arithmetic.

The inspected source also contains a fixed 500-record retrieval limit before company filtering.

Maintenance must reuse Costing for maintenance job costs, labour costs, material consumption, overhead allocation and contractor costs.

A maintenance work order shall not become a second authoritative costing job.

### 2.4 Automation

I inspected:

```text
rust/crates/domains/automation/src/task.rs
```

The existing task infrastructure already supports scheduled work, timeouts, retries, notifications and concurrency configuration.

Its source documents legacy configuration fields that were not previously enforced, including `run_immediately` and `max_concurrent`.

Maintenance shall define when maintenance becomes due. Automation shall execute the corresponding scheduled operation.

Maintenance must not introduce another general-purpose scheduler.

### 2.5 Existing neighbouring designs

The inspected opening sections of the Assets, Transport, Manufacturing, Projects and Inventory design documents establish substantial existing operational responsibilities.

Maintenance must complement these authorities:

* Assets manages asset identity and financial lifecycle.

* Transport manages transportation and fleet operations.

* Manufacturing manages production execution.

* Projects manages projects, programmes and portfolios.

* Inventory manages spare parts, materials and stock movements.

Maintenance shall provide a common maintenance and reliability infrastructure for all these domains rather than requiring each domain to implement its own maintenance engine.

### Part II — Universal Maintenance architecture

### 3\. Architectural purpose

Vimbai Maintenance shall become a comprehensive maintenance, reliability, condition monitoring and operational service management domain capable of supporting:

* Computerised Maintenance Management Systems (CMMS).

* Enterprise Asset Management (EAM) maintenance capabilities.

* Reliability-Centred Maintenance (RCM).

* Total Productive Maintenance (TPM).

* Preventive and predictive maintenance.

* Corrective and reactive maintenance.

* Condition-based and risk-based maintenance.

* Shutdowns, turnarounds and major overhauls.

* Maintenance resource planning.

* Maintenance expenditure and lifecycle cost evidence.

* Maintenance safety and operational readiness.

* Maintenance intelligence without mandatory artificial intelligence.

Maintenance shall own the operational maintenance lifecycle without becoming another financial, asset registration, inventory, manufacturing or transportation engine.

### 4\. Universal applicability

| Environment                 | Maintenance applications                                   |
| --------------------------- | ---------------------------------------------------------- |
| Personal                    | Phones, computers, bicycles and personal vehicles          |
| Household                   | Refrigerators, solar systems, pumps and appliances         |
| Community                   | Boreholes, community buildings and shared equipment        |
| Sole trader                 | Tools, machinery and commercial equipment                  |
| Transport                   | Vehicles, buses, trucks, trains and aircraft               |
| Agriculture                 | Tractors, irrigation systems and agricultural machinery    |
| Manufacturing               | Production lines, robots and industrial equipment          |
| Construction                | Heavy machinery, tools and temporary infrastructure        |
| Mining                      | Excavators, conveyors, pumps and processing plants         |
| Energy                      | Solar installations, turbines, generators and transformers |
| Telecommunications          | Towers, communication equipment and network facilities     |
| Healthcare                  | Medical equipment and hospital infrastructure              |
| Education                   | Laboratories, buildings and institutional equipment        |
| Water utilities             | Treatment plants, pipelines and pumping stations           |
| Government                  | Roads, bridges, public buildings and infrastructure        |
| Maritime                    | Vessels, engines, ports and maritime equipment             |
| Aviation                    | Aircraft components and ground equipment                   |
| Technology                  | Servers, hardware and physical data centre infrastructure  |
| International organisations | Distributed facilities and equipment                       |

Regulated and safety-critical environments shall require independently verified industry profiles and qualified personnel. A generic Maintenance implementation alone must not claim aviation, medical or nuclear regulatory certification.

### 5\. Maintenance authority boundaries

Assets

Transport

Manufacturing

Projects

Facilities

Equipment users

### Maintenance

Condition · Reliability · Planning · Work orders · Execution · Verification

Inventory

Procurement

Purchases

Costing

Payroll

Risk

### Accounting

Financial recognition and measurement

### Ledger Core

Authoritative posting integrity

Cross-domain collaboration shall be coordinated through Application. The diagram does not represent direct dependencies between sibling domain crates.

### 6\. Authoritative responsibility matrix

| Responsibility                       | Authoritative owner              |
| ------------------------------------ | -------------------------------- |
| Financial asset register             | Assets                           |
| Asset acquisition value              | Assets and Accounting            |
| Depreciation                         | Assets and approved calculations |
| Maintainable component configuration | Maintenance                      |
| Equipment condition                  | Maintenance                      |
| Maintenance plans                    | Maintenance                      |
| Maintenance work orders              | Maintenance                      |
| Failure and defect records           | Maintenance                      |
| Maintenance execution                | Maintenance                      |
| Technical maintenance verification   | Maintenance                      |
| Spare parts stock                    | Inventory                        |
| Spare parts acquisition              | Procurement and Purchases        |
| Contractor agreements                | Contracts                        |
| Contractor financial obligations     | Payables                         |
| Maintenance cost allocation          | Costing                          |
| Employee remuneration                | Payroll                          |
| Maintenance labour activity evidence | Maintenance                      |
| Production execution                 | Manufacturing                    |
| Vehicle dispatch                     | Transport                        |
| Major project administration         | Projects                         |
| Enterprise risk assessment           | Risk                             |
| Insurance claims                     | Insurance                        |
| Environmental measurement            | Environmental                    |
| General-purpose scheduling           | Automation                       |
| General-purpose approvals            | Workflow                         |
| Financial recognition                | Accounting                       |
| Financial posting integrity          | Ledger Core                      |
| Ledger reconciliation                | Ledger Services                  |

### Part III — Complete proposed directory architecture

### 7\. Master directory structure

```text
rust/crates/domains/maintenance/
├── Cargo.toml
├── README.md
├── MAINTENANCE-DESIGN.md
├── MAINTENANCE-CONTRACT.md
├── MAINTENANCE-INVARIANTS.md
├── MAINTENANCE-INTEGRATION.md
├── MAINTENANCE-SAFETY.md
├── MAINTENANCE-SECURITY.md
├── MAINTENANCE-MIGRATION.md
├── MAINTENANCE-VERIFICATION.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── policies/
│   ├── profiles/
│   ├── classifications/
│   ├── maintainable_objects/
│   ├── functional_locations/
│   ├── equipment/
│   ├── components/
│   ├── configurations/
│   ├── criticality/
│   ├── condition/
│   ├── meters/
│   ├── telemetry/
│   ├── inspections/
│   ├── diagnostics/
│   ├── defects/
│   ├── failures/
│   ├── reliability/
│   ├── maintainability/
│   ├── availability/
│   ├── maintenance_strategies/
│   ├── preventive/
│   ├── corrective/
│   ├── predictive/
│   ├── condition_based/
│   ├── risk_based/
│   ├── autonomous/
│   ├── proactive/
│   ├── emergency/
│   ├── deferred/
│   ├── opportunistic/
│   ├── maintenance_plans/
│   ├── task_library/
│   ├── scheduling/
│   ├── requests/
│   ├── work_orders/
│   ├── job_planning/
│   ├── resource_planning/
│   ├── workforce/
│   ├── tools/
│   ├── spare_parts/
│   ├── consumables/
│   ├── contractors/
│   ├── warranties/
│   ├── service_agreements/
│   ├── execution/
│   ├── downtime/
│   ├── shutdowns/
│   ├── turnarounds/
│   ├── overhauls/
│   ├── refurbishment/
│   ├── replacements/
│   ├── modifications/
│   ├── calibration/
│   ├── lubrication/
│   ├── cleaning/
│   ├── testing/
│   ├── quality/
│   ├── safety/
│   ├── permits/
│   ├── isolation/
│   ├── commissioning/
│   ├── return_to_service/
│   ├── preservation/
│   ├── decommissioning/
│   ├── lifecycle/
│   ├── obsolescence/
│   ├── reliability_engineering/
│   ├── maintenance_optimisation/
│   ├── maintenance_economics/
│   ├── actuarial_integration/
│   ├── sustainability/
│   ├── sector_profiles/
│   ├── controls/
│   ├── approvals/
│   ├── evidence/
│   ├── integration/
│   ├── reconciliation/
│   ├── persistence/
│   ├── queries/
│   ├── projections/
│   ├── metrics/
│   ├── intelligence/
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
│   ├── migration/
│   ├── performance/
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

This is the proposed mature structure, not the existing repository structure.

Directories shall be introduced as their substantive implementations become necessary. The implementation must not create hundreds of empty modules merely to reproduce the design tree.

### Part IV — Domain foundations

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
├── quantities.rs
├── durations.rs
├── effective_dates.rs
├── provenance.rs
├── uncertainty.rs
└── validation.rs
```

Shared identifiers, quantities, currencies, monetary values, dates and measurement units shall reuse Common.

Maintenance-specific types shall prevent invalid operational states and ambiguous measurements.

### 9\. Operational context

```text
src/context/
├── mod.rs
├── book.rs
├── organisation.rs
├── facility.rs
├── department.rs
├── maintenance_team.rs
├── operating_environment.rs
├── actor.rs
├── jurisdiction.rs
├── authority_evidence.rs
├── maintenance_context.rs
└── validation.rs
```

Every maintenance operation must belong to an authorised Book and applicable organisation context.

Cross-organisation maintenance services shall preserve the independent ownership of each participant's records.

### 10\. Policies

```text
src/policies/
├── mod.rs
├── policy_definition.rs
├── policy_registry.rs
├── policy_resolution.rs
├── effective_policy.rs
├── maintenance_policy.rs
├── inspection_policy.rs
├── condition_policy.rs
├── criticality_policy.rs
├── scheduling_policy.rs
├── deferral_policy.rs
├── emergency_policy.rs
├── safety_policy.rs
├── approval_policy.rs
├── offline_policy.rs
├── evidence_policy.rs
└── validation.rs
```

Maintenance intervals, approval requirements, risk thresholds and inspection requirements shall be configurable and effective-dated.

Manufacturer-mandated limits and applicable regulatory restrictions must not be silently overridden by ordinary configuration.

### 11\. Maintenance profiles

```text
src/profiles/
├── mod.rs
├── definition.rs
├── registry.rs
├── applicability.rs
├── resolution.rs
├── personal/
│   ├── mod.rs
│   └── requirements.rs
├── household/
│   ├── mod.rs
│   └── requirements.rs
├── commercial/
│   ├── mod.rs
│   └── requirements.rs
├── industrial/
│   ├── mod.rs
│   └── requirements.rs
├── safety_critical/
│   ├── mod.rs
│   └── requirements.rs
└── validation.rs
```

A household refrigerator must not require the same maintenance approval structure as an industrial pressure vessel.

### 12\. Classifications

```text
src/classifications/
├── mod.rs
├── equipment_classification.rs
├── component_classification.rs
├── maintenance_classification.rs
├── failure_classification.rs
├── defect_classification.rs
├── condition_classification.rs
├── criticality_classification.rs
├── work_classification.rs
├── resource_classification.rs
└── validation.rs
```

Classifications shall reference shared Common Classification infrastructure instead of introducing incompatible universal classification systems.

### Part V — Maintainable objects and equipment

### 13\. Maintainable objects

```text
src/maintainable_objects/
├── mod.rs
├── maintainable_object.rs
├── object_identity.rs
├── asset_reference.rs
├── equipment_reference.rs
├── ownership_reference.rs
├── custodian_reference.rs
├── operator_reference.rs
├── leased_object_reference.rs
├── third_party_object.rs
├── uncapitalised_object.rs
├── maintenance_eligibility.rs
└── validation.rs
```

Not every maintainable object is a recognised financial asset.

Maintenance must support leased equipment, borrowed machinery, customer-owned equipment, expensed tools and fully depreciated equipment.

It shall retain references to financial asset identities where applicable.

### 14\. Functional locations

```text
src/functional_locations/
├── mod.rs
├── functional_location.rs
├── location_hierarchy.rs
├── location_assignment.rs
├── facility_reference.rs
├── operating_area.rs
├── production_area.rs
├── equipment_position.rs
├── location_history.rs
└── validation.rs
```

Example hierarchy:

```text
Organisation
└── Facility
    └── Production area
        └── Production line
            └── Equipment position
                └── Maintainable component
```

Maintenance owns technical functional-location relationships, not the organisation's universal geographic or tenancy registry.

### 15\. Equipment

```text
src/equipment/
├── mod.rs
├── equipment_profile.rs
├── equipment_identity.rs
├── manufacturer_reference.rs
├── model_reference.rs
├── serial_reference.rs
├── technical_specification.rs
├── operating_limits.rs
├── operating_environment.rs
├── installation_reference.rs
├── service_history.rs
├── equipment_condition.rs
└── validation.rs
```

Equipment profiles shall describe technical maintenance characteristics rather than reproduce acquisition costs, depreciation or net book values.

### 16\. Components and assemblies

```text
src/components/
├── mod.rs
├── component.rs
├── component_identity.rs
├── assembly.rs
├── hierarchy.rs
├── parent_relationship.rs
├── installation.rs
├── removal.rs
├── replacement.rs
├── serial_tracking.rs
├── interchangeable_component.rs
├── life_limited_component.rs
├── component_history.rs
└── validation.rs
```

### Vehicle

Asset reference

Engine

Transmission

Electrical system

Filters

Bearings

Gearbox

Battery

Illustrative maintainable equipment hierarchy. Each component may have independent inspection and maintenance requirements.

Component hierarchies must support arbitrary practical nesting depths without cycles or invalid parent relationships.

### 17\. Technical configuration management

```text
src/configurations/
├── mod.rs
├── configuration.rs
├── configuration_revision.rs
├── approved_configuration.rs
├── installed_configuration.rs
├── configuration_baseline.rs
├── component_compatibility.rs
├── modification_reference.rs
├── configuration_history.rs
├── configuration_comparison.rs
└── verification.rs
```

The system shall preserve the actual installed configuration of maintainable equipment.

A replacement component must not be considered compatible merely because it has a similar name or physical appearance.

### Part VI — Condition monitoring and equipment health

### 18\. Equipment criticality

```text
src/criticality/
├── mod.rs
├── criticality_assessment.rs
├── consequence_profile.rs
├── operational_impact.rs
├── safety_impact.rs
├── environmental_impact.rs
├── financial_impact_reference.rs
├── service_impact.rs
├── redundancy_evidence.rs
├── risk_reference.rs
├── criticality_revision.rs
└── validation.rs
```

Criticality determines maintenance prioritisation based on the consequences of equipment failure.

Risk remains responsible for enterprise-wide risk methodology.

### 19\. Condition monitoring

```text
src/condition/
├── mod.rs
├── condition_observation.rs
├── condition_assessment.rs
├── condition_indicator.rs
├── condition_history.rs
├── deterioration_evidence.rs
├── operating_baseline.rs
├── threshold_reference.rs
├── trend_evidence.rs
├── uncertainty.rs
├── stale_observation.rs
└── verification.rs
```

Condition shall be represented by validated observations and assessments.

Missing condition evidence must remain unknown rather than automatically healthy.

### 20\. Meters and usage tracking

```text
src/meters/
├── mod.rs
├── meter_definition.rs
├── meter_identity.rs
├── meter_reading.rs
├── reading_source.rs
├── reading_quality.rs
├── operating_hours.rs
├── distance.rs
├── cycles.rs
├── starts.rs
├── energy_usage.rs
├── production_usage.rs
├── cumulative_usage.rs
├── meter_reset.rs
├── meter_rollover.rs
├── meter_replacement.rs
├── reading_correction.rs
└── validation.rs
```

Supported maintenance triggers may include distance travelled, operating hours, production cycles, starts, elapsed time, energy consumption and condition measurements.

The unit of measurement must be explicit.

### 20.1 Usage-based maintenance illustration

### Vehicle service interval

Last service

### 40,000 km

Current odometer

### 47,500 km

Service interval

### 10,000 km

Next service due

### 50,000 km

Distance remaining

### 2,500 km

Illustrative distance-only schedule. Actual service requirements may also depend on elapsed time, operating conditions and manufacturer instructions.

### 21\. Telemetry integration

```text
src/telemetry/
├── mod.rs
├── observation_reference.rs
├── sensor_reference.rs
├── measurement_mapping.rs
├── measurement_quality.rs
├── observation_window.rs
├── temperature/
│   ├── mod.rs
│   └── condition_evidence.rs
├── vibration/
│   ├── mod.rs
│   └── condition_evidence.rs
├── pressure/
│   ├── mod.rs
│   └── condition_evidence.rs
├── electrical/
│   ├── mod.rs
│   └── condition_evidence.rs
├── acoustic/
│   ├── mod.rs
│   └── condition_evidence.rs
├── lubrication/
│   ├── mod.rs
│   └── condition_evidence.rs
├── environmental/
│   ├── mod.rs
│   └── condition_evidence.rs
├── missing_observations.rs
├── anomaly_reference.rs
└── validation.rs
```

Platform Integrations shall own sensor connectivity, device protocols and data transport.

Maintenance shall interpret validated measurements in the context of equipment maintenance.

High-volume raw telemetry should remain in approved storage infrastructure. Maintenance shall retain relevant observations, derived condition evidence and provenance rather than duplicating the complete telemetry stream.

### Part VII — Inspections, diagnostics and failures

### 22\. Inspections

```text
src/inspections/
├── mod.rs
├── inspection_plan.rs
├── inspection_request.rs
├── inspection_checklist.rs
├── inspection_item.rs
├── inspection_result.rs
├── visual_inspection.rs
├── functional_inspection.rs
├── dimensional_inspection.rs
├── non_destructive_test_reference.rs
├── statutory_inspection.rs
├── inspection_evidence.rs
├── inspector_authority.rs
├── failed_inspection.rs
├── follow_up_requirement.rs
└── verification.rs
```

Inspection requirements shall support manufacturer instructions, statutory inspections, operator checks and internal maintenance policies.

### 23\. Technical diagnostics

```text
src/diagnostics/
├── mod.rs
├── diagnostic_request.rs
├── diagnostic_observation.rs
├── symptom.rs
├── fault_code_reference.rs
├── diagnostic_procedure.rs
├── diagnostic_hypothesis.rs
├── diagnostic_evidence.rs
├── fault_isolation.rs
├── diagnostic_confidence.rs
├── confirmed_fault.rs
├── unresolved_fault.rs
└── verification.rs
```

Diagnostic recommendations must distinguish confirmed faults from suspected faults.

Maintenance shall not invent equipment-specific repair procedures.

### 24\. Defect management

```text
src/defects/
├── mod.rs
├── defect.rs
├── defect_identity.rs
├── defect_report.rs
├── defect_severity.rs
├── defect_location.rs
├── defect_evidence.rs
├── defect_assessment.rs
├── defect_priority.rs
├── temporary_control_reference.rs
├── corrective_requirement.rs
├── defect_resolution.rs
├── recurrence.rs
└── verification.rs
```

Defects may exist without complete equipment failure.

A vehicle may have a defective component while remaining operational under an explicitly authorised restriction.

### 25\. Failure management

```text
src/failures/
├── mod.rs
├── failure_event.rs
├── failure_mode.rs
├── failure_mechanism.rs
├── failure_cause.rs
├── failure_effect.rs
├── functional_failure.rs
├── partial_failure.rs
├── intermittent_failure.rs
├── catastrophic_failure.rs
├── cascading_failure.rs
├── common_cause_failure.rs
├── failure_detection.rs
├── failure_confirmation.rs
├── failure_history.rs
└── verification.rs
```

Failure records shall preserve the difference between the observed symptom, failed function, suspected cause and independently confirmed root cause.

### Part VIII — Reliability, maintainability and availability

### 26\. Reliability management

```text
src/reliability/
├── mod.rs
├── reliability_context.rs
├── operating_exposure.rs
├── failure_population.rs
├── failure_interval.rs
├── survival_evidence.rs
├── reliability_estimate.rs
├── failure_rate_reference.rs
├── hazard_rate_reference.rs
├── reliability_growth.rs
├── reliability_target.rs
├── reliability_history.rs
└── verification.rs
```

Reliability shall measure the ability of equipment to perform its required function under specified operating conditions.

### 27\. Maintainability

```text
src/maintainability/
├── mod.rs
├── maintainability_assessment.rs
├── repair_duration.rs
├── restoration_duration.rs
├── diagnostic_duration.rs
├── access_constraints.rs
├── repairability.rs
├── modular_replacement.rs
├── resource_constraints.rs
├── maintainability_target.rs
└── verification.rs
```

### 28\. Availability

```text
src/availability/
├── mod.rs
├── availability_context.rs
├── operational_time.rs
├── required_service_time.rs
├── available_time.rs
├── unavailable_time.rs
├── planned_unavailability.rs
├── unplanned_unavailability.rs
├── restricted_availability.rs
├── availability_estimate.rs
├── availability_target.rs
└── verification.rs
```

Availability must distinguish equipment readiness from actual utilisation.

An available machine may remain idle because there is no production demand.

### 28.1 Reliability and availability metrics

| Metric                   | Meaning                                                        |
| ------------------------ | -------------------------------------------------------------- |
| MTBF                     | Mean time between failures for repairable equipment            |
| MTTF                     | Mean time to failure for applicable non-repairable populations |
| MTTR                     | Mean time to repair or restore, with the definition stated     |
| Failure rate             | Failures per applicable exposure unit                          |
| Operational availability | Available time relative to defined required service time       |
| Maintenance compliance   | Required maintenance completed within applicable deadlines     |
| Repeat failure rate      | Recurrence of defined failures                                 |
| Maintenance backlog      | Outstanding maintenance work                                   |
| Schedule compliance      | Scheduled work completed within the defined schedule           |

Maintenance owns the operational measurement definitions and evidence. Shared mathematical calculations shall reuse approved calculation and statistics components.

### 28.2 Availability illustration

### Equipment reliability illustration

Mean time between failures

### 500 hours

Mean time to repair

### 10 hours

Estimated inherent availabilityA=\\frac{MTBF}{MTBF+MTTR}Assumes a simplified repairable-system model. Excludes logistics, administrative and other downtime.

### Part IX — Maintenance strategies

### 29\. Strategy infrastructure

```text
src/maintenance_strategies/
├── mod.rs
├── strategy.rs
├── strategy_registry.rs
├── strategy_selection.rs
├── strategy_applicability.rs
├── strategy_combination.rs
├── strategy_revision.rs
├── manufacturer_requirements.rs
├── regulatory_requirements.rs
├── reliability_requirements.rs
├── strategy_effectiveness.rs
└── verification.rs
```

| Strategy        | Purpose                                                  |
| --------------- | -------------------------------------------------------- |
| Preventive      | Service equipment before anticipated deterioration       |
| Corrective      | Restore defective or failed equipment                    |
| Predictive      | Anticipate maintenance needs using forecasts             |
| Condition-based | Trigger work from measured equipment condition           |
| Risk-based      | Prioritise maintenance according to failure consequences |
| Autonomous      | Enable authorised routine operator maintenance           |
| Proactive       | Address underlying causes of deterioration               |
| Emergency       | Respond to urgent operational or safety failures         |
| Deferred        | Control explicitly authorised postponements              |
| Opportunistic   | Perform appropriate maintenance during existing downtime |
| Run-to-failure  | Permit failure where consequences and policies allow it  |

Multiple strategies may apply to one maintainable object.

### 30\. Preventive maintenance

```text
src/preventive/
├── mod.rs
├── preventive_plan.rs
├── interval_definition.rs
├── calendar_based/
│   ├── mod.rs
│   ├── interval.rs
│   └── due_assessment.rs
├── usage_based/
│   ├── mod.rs
│   ├── operating_hours.rs
│   ├── distance.rs
│   ├── cycles.rs
│   └── due_assessment.rs
├── combined_triggers/
│   ├── mod.rs
│   ├── earliest_due.rs
│   └── trigger_resolution.rs
├── service_completion.rs
├── missed_service.rs
└── verification.rs
```

Maintenance shall support whichever applicable trigger becomes due first, including combinations of time, distance and operating hours.

### 31\. Corrective maintenance

```text
src/corrective/
├── mod.rs
├── corrective_requirement.rs
├── defect_reference.rs
├── failure_reference.rs
├── repair_scope.rs
├── temporary_repair.rs
├── permanent_repair.rs
├── restoration_requirement.rs
├── repair_verification.rs
└── recurrence_review.rs
```

### 32\. Predictive maintenance

```text
src/predictive/
├── mod.rs
├── prediction_context.rs
├── feature_evidence.rs
├── deterioration_history.rs
├── remaining_useful_life_reference.rs
├── failure_probability_reference.rs
├── prediction_model_reference.rs
├── prediction_version.rs
├── confidence_interval.rs
├── prediction_validity.rs
├── prediction_explanation.rs
├── false_alarm_review.rs
├── model_drift_reference.rs
└── verification.rs
```

Predictive maintenance shall support deterministic statistical models without requiring AI.

Predictions shall preserve uncertainty, applicable operating conditions and model provenance.

A predicted remaining useful life is not a guarantee of safe operation.

### Illustrative equipment deterioration

Illustrative trend and uncertainty range, not an actual equipment diagnosis.

### 33\. Condition-based maintenance

```text
src/condition_based/
├── mod.rs
├── condition_trigger.rs
├── measurement_requirement.rs
├── threshold_policy.rs
├── threshold_crossing.rs
├── sustained_deviation.rs
├── hysteresis.rs
├── observation_freshness.rs
├── condition_confirmation.rs
├── maintenance_requirement.rs
└── verification.rs
```

Threshold hysteresis and observation quality shall prevent unstable readings from repeatedly generating duplicate work orders.

### 34\. Risk-based maintenance

```text
src/risk_based/
├── mod.rs
├── risk_context.rs
├── failure_probability_reference.rs
├── consequence_reference.rs
├── risk_assessment_reference.rs
├── risk_tolerance_reference.rs
├── inspection_priority.rs
├── intervention_priority.rs
├── residual_risk_reference.rs
└── verification.rs
```

### 35\. Autonomous maintenance

```text
src/autonomous/
├── mod.rs
├── operator_task.rs
├── operator_checklist.rs
├── routine_inspection.rs
├── routine_cleaning.rs
├── routine_lubrication.rs
├── authorised_minor_service.rs
├── operator_competence_reference.rs
├── escalation_requirement.rs
└── verification.rs
```

Autonomous maintenance means appropriately authorised operator maintenance, not unrestricted autonomous machinery control.

### 36\. Proactive maintenance

```text
src/proactive/
├── mod.rs
├── deterioration_source.rs
├── contamination_control.rs
├── alignment_requirement.rs
├── operating_condition_review.rs
├── recurring_defect_review.rs
├── root_cause_action.rs
├── improvement_reference.rs
└── verification.rs
```

### 37\. Emergency maintenance

```text
src/emergency/
├── mod.rs
├── emergency_request.rs
├── emergency_classification.rs
├── immediate_control_reference.rs
├── emergency_authority.rs
├── emergency_work_order.rs
├── escalation.rs
├── emergency_evidence.rs
├── retrospective_review.rs
└── verification.rs
```

Emergency maintenance shall not bypass applicable safety requirements.

### 38\. Deferred maintenance

```text
src/deferred/
├── mod.rs
├── deferral_request.rs
├── deferral_reason.rs
├── risk_assessment_reference.rs
├── operating_restriction.rs
├── temporary_control.rs
├── deferral_authority.rs
├── deferral_expiry.rs
├── review_requirement.rs
├── overdue_deferral.rs
└── verification.rs
```

Deferral must preserve the original due requirement, authorised extension and applicable operating restrictions.

### 39\. Opportunistic maintenance

```text
src/opportunistic/
├── mod.rs
├── maintenance_opportunity.rs
├── downtime_reference.rs
├── compatible_work.rs
├── resource_availability.rs
├── incremental_cost_reference.rs
├── scheduling_proposal.rs
└── verification.rs
```

### Part X — Maintenance planning and scheduling

### 40\. Maintenance plans

```text
src/maintenance_plans/
├── mod.rs
├── maintenance_plan.rs
├── plan_revision.rs
├── plan_scope.rs
├── maintainable_object_assignment.rs
├── maintenance_strategy_reference.rs
├── task_assignment.rs
├── trigger_definition.rs
├── resource_requirements.rs
├── inspection_requirements.rs
├── safety_requirements.rs
├── estimated_duration.rs
├── plan_activation.rs
├── plan_suspension.rs
├── plan_retirement.rs
└── verification.rs
```

### 41\. Maintenance task library

```text
src/task_library/
├── mod.rs
├── task_definition.rs
├── task_revision.rs
├── task_template.rs
├── manufacturer_procedure_reference.rs
├── procedure_document_reference.rs
├── task_sequence.rs
├── task_dependency.rs
├── required_competence.rs
├── required_tools.rs
├── required_parts.rs
├── required_consumables.rs
├── safety_requirements.rs
├── acceptance_criteria.rs
└── validation.rs
```

Task definitions shall be versioned and associated with applicable equipment configurations.

### 42\. Maintenance scheduling

```text
src/scheduling/
├── mod.rs
├── scheduling_requirement.rs
├── due_assessment.rs
├── maintenance_window.rs
├── operating_calendar_reference.rs
├── resource_calendar_reference.rs
├── schedule_proposal.rs
├── schedule_revision.rs
├── priority_resolution.rs
├── dependency_resolution.rs
├── conflicting_work.rs
├── capacity_constraints.rs
├── schedule_confirmation.rs
├── rescheduling.rs
├── overdue_work.rs
└── verification.rs
```

Maintenance owns the business requirements and approved maintenance schedule.

Automation and Runtime shall provide scheduling execution and resource management infrastructure.

### 42.1 Illustrative maintenance schedule

### Weekly maintenance schedule

Synthetic schedule showing coordinated maintenance windows across equipment.

### Part XI — Maintenance requests and work orders

### 43\. Maintenance requests

```text
src/requests/
├── mod.rs
├── maintenance_request.rs
├── request_identity.rs
├── request_source.rs
├── operator_request.rs
├── inspection_request.rs
├── failure_request.rs
├── scheduled_request.rs
├── condition_request.rs
├── customer_request_reference.rs
├── request_priority.rs
├── request_validation.rs
├── duplicate_request.rs
├── request_acceptance.rs
├── request_rejection.rs
└── conversion_to_work_order.rs
```

Multiple reports of the same defect shall be linked without automatically generating multiple repairs.

### 44\. Maintenance work orders

```text
src/work_orders/
├── mod.rs
├── work_order.rs
├── work_order_identity.rs
├── work_order_revision.rs
├── work_order_type.rs
├── work_scope.rs
├── equipment_reference.rs
├── maintenance_request_reference.rs
├── maintenance_plan_reference.rs
├── task_assignment.rs
├── priority.rs
├── estimated_duration.rs
├── required_completion.rs
├── dependencies.rs
├── work_order_creation.rs
├── work_order_release.rs
├── work_order_assignment.rs
├── work_order_suspension.rs
├── work_order_completion.rs
├── work_order_cancellation.rs
├── work_order_closure.rs
└── verification.rs
```

The maintenance work order is the primary operational execution aggregate.

It shall reference all applicable resources, inspections, safety requirements, approvals, actual work performed and authoritative financial receipts.

### 45\. Work order lifecycle

1

Requested

2

Assessed

3

Planned

4

Approved where required

5

Scheduled

6

Released for execution

7

In progress

8

Technically completed

9

Inspected and verified

10

Returned to service where authorised

11

Financially reconciled

12

Closed

Alternative states include rejected, deferred, awaiting parts, awaiting permit, suspended, failed verification and recovery required.

Technical completion, operational release and financial closure must remain separate.

### 46\. Job planning

```text
src/job_planning/
├── mod.rs
├── job_plan.rs
├── work_breakdown.rs
├── task_sequence.rs
├── dependency_graph.rs
├── estimated_labour.rs
├── estimated_materials.rs
├── estimated_tools.rs
├── estimated_duration.rs
├── cost_estimate_reference.rs
├── hazard_reference.rs
├── permit_requirements.rs
├── acceptance_requirements.rs
└── verification.rs
```

### Part XII — Maintenance resources

### 47\. Resource planning

```text
src/resource_planning/
├── mod.rs
├── resource_requirement.rs
├── resource_availability.rs
├── resource_assignment.rs
├── resource_conflict.rs
├── capacity_requirement.rs
├── resource_substitution.rs
├── reservation_reference.rs
├── resource_release.rs
└── reconciliation.rs
```

### 48\. Maintenance workforce

```text
src/workforce/
├── mod.rs
├── technician_reference.rs
├── maintenance_team_reference.rs
├── competence_requirement.rs
├── qualification_reference.rs
├── certification_reference.rs
├── authorisation_reference.rs
├── labour_assignment.rs
├── labour_activity.rs
├── actual_work_duration.rs
├── overtime_evidence.rs
├── contractor_labour_reference.rs
└── reconciliation.rs
```

Maintenance shall record labour performed against maintenance work.

Payroll remains responsible for employee remuneration, deductions and payroll liabilities.

### 49\. Maintenance tools

```text
src/tools/
├── mod.rs
├── tool_reference.rs
├── tool_requirement.rs
├── tool_availability_reference.rs
├── tool_assignment.rs
├── tool_condition_reference.rs
├── calibration_requirement.rs
├── tool_return_reference.rs
└── reconciliation.rs
```

### 50\. Spare parts

```text
src/spare_parts/
├── mod.rs
├── spare_part_reference.rs
├── equipment_part_relationship.rs
├── approved_part_reference.rs
├── compatible_part_reference.rs
├── substitute_part_reference.rs
├── part_requirement.rs
├── stock_availability_reference.rs
├── reservation_request.rs
├── issue_request.rs
├── issue_confirmation.rs
├── installation_evidence.rs
├── unused_part_return.rs
├── removed_part_reference.rs
├── repairable_spare_reference.rs
├── rotable_component_reference.rs
├── replenishment_requirement.rs
└── reconciliation.rs
```

Maintenance shall determine which parts are required for work.

Inventory remains authoritative for available stock, reservations, issues, returns and stock movements.

### 51\. Consumables

```text
src/consumables/
├── mod.rs
├── consumable_reference.rs
├── consumable_requirement.rs
├── lubricant_reference.rs
├── cleaning_material_reference.rs
├── chemical_reference.rs
├── consumption_evidence.rs
├── unused_material_return.rs
└── reconciliation.rs
```

### 52\. Contractors

```text
src/contractors/
├── mod.rs
├── contractor_reference.rs
├── qualification_reference.rs
├── contract_reference.rs
├── service_scope.rs
├── contractor_assignment.rs
├── contractor_work_evidence.rs
├── contractor_completion.rs
├── contractor_acceptance.rs
├── supplier_invoice_reference.rs
└── reconciliation.rs
```

Maintenance must not establish another supplier master, procurement engine or creditor ledger.

### 53\. Warranties

```text
src/warranties/
├── mod.rs
├── warranty_reference.rs
├── coverage_reference.rs
├── eligibility_evidence.rs
├── warranty_expiry.rs
├── warranty_condition.rs
├── maintenance_compliance_evidence.rs
├── warranty_claim_reference.rs
├── warranty_repair_reference.rs
└── reconciliation.rs
```

### 54\. Service agreements

```text
src/service_agreements/
├── mod.rs
├── agreement_reference.rs
├── service_level_reference.rs
├── response_time_requirement.rs
├── restoration_requirement.rs
├── scheduled_service_requirement.rs
├── service_performance_evidence.rs
├── service_breach_reference.rs
└── reconciliation.rs
```

Contracts remains authoritative for contractual obligations, remedies and agreement revisions.

### Part XIII — Maintenance execution

### 55\. Execution infrastructure

```text
src/execution/
├── mod.rs
├── execution_context.rs
├── execution_authority.rs
├── work_start.rs
├── work_progress.rs
├── task_execution.rs
├── task_completion.rs
├── actual_labour.rs
├── actual_materials.rs
├── actual_tools.rs
├── execution_observation.rs
├── additional_work_request.rs
├── scope_change.rs
├── work_interruption.rs
├── work_resumption.rs
├── completion_evidence.rs
└── verification.rs
```

### 56\. Downtime management

```text
src/downtime/
├── mod.rs
├── downtime_event.rs
├── downtime_start.rs
├── downtime_end.rs
├── planned_downtime.rs
├── unplanned_downtime.rs
├── partial_unavailability.rs
├── overlapping_downtime.rs
├── waiting_for_parts.rs
├── waiting_for_personnel.rs
├── waiting_for_authority.rs
├── repair_downtime.rs
├── testing_downtime.rs
├── downtime_attribution.rs
└── verification.rs
```

Overlapping downtime events must not be double-counted when calculating equipment unavailability.

### 57\. Shutdown maintenance

```text
src/shutdowns/
├── mod.rs
├── shutdown_reference.rs
├── shutdown_scope.rs
├── maintenance_window.rs
├── work_package.rs
├── equipment_dependency.rs
├── isolation_requirements.rs
├── shutdown_readiness.rs
├── execution_progress.rs
├── restart_requirements.rs
└── verification.rs
```

### 58\. Turnarounds

```text
src/turnarounds/
├── mod.rs
├── turnaround_reference.rs
├── turnaround_scope.rs
├── maintenance_work_packages.rs
├── resource_requirements.rs
├── critical_equipment_reference.rs
├── inspection_requirements.rs
├── progress_evidence.rs
├── completion_evidence.rs
└── reconciliation.rs
```

Large shutdowns and turnarounds may be administered as Projects. Maintenance shall retain authority over their maintenance-specific work packages and technical results.

### 59\. Overhauls

```text
src/overhauls/
├── mod.rs
├── overhaul_requirement.rs
├── overhaul_scope.rs
├── disassembly_evidence.rs
├── component_inspection.rs
├── replacement_evidence.rs
├── restoration_evidence.rs
├── reassembly_evidence.rs
├── testing_requirements.rs
├── revised_condition_assessment.rs
└── verification.rs
```

### 60\. Refurbishment

```text
src/refurbishment/
├── mod.rs
├── refurbishment_requirement.rs
├── restoration_scope.rs
├── condition_before.rs
├── condition_after.rs
├── performance_evidence.rs
├── expected_service_life_evidence.rs
├── financial_assessment_request.rs
└── verification.rs
```

### 61\. Component replacements

```text
src/replacements/
├── mod.rs
├── replacement_requirement.rs
├── removed_component.rs
├── replacement_component.rs
├── compatibility_evidence.rs
├── installation_evidence.rs
├── component_life_evidence.rs
├── removed_component_disposition.rs
├── asset_derecognition_reference.rs
└── reconciliation.rs
```

Replacing a component shall not erase its historical maintenance records.

### 62\. Technical modifications

```text
src/modifications/
├── mod.rs
├── modification_request.rs
├── engineering_change_reference.rs
├── configuration_impact.rs
├── compatibility_assessment.rs
├── safety_assessment_reference.rs
├── approval_evidence.rs
├── implementation_evidence.rs
├── configuration_revision.rs
└── verification.rs
```

Maintenance must not independently approve engineering modifications that require manufacturer, engineering or regulatory authority.

### Part XIV — Specialist maintenance activities

### 63\. Calibration

```text
src/calibration/
├── mod.rs
├── calibration_requirement.rs
├── calibration_interval.rs
├── calibration_reference.rs
├── reference_standard.rs
├── measurement_uncertainty.rs
├── as_found_result.rs
├── as_left_result.rs
├── tolerance_reference.rs
├── calibration_certificate.rs
├── out_of_tolerance.rs
├── affected_measurement_review.rs
└── verification.rs
```

### 64\. Lubrication

```text
src/lubrication/
├── mod.rs
├── lubrication_point.rs
├── lubricant_reference.rs
├── lubrication_requirement.rs
├── interval_reference.rs
├── quantity_requirement.rs
├── compatibility_reference.rs
├── application_evidence.rs
├── contamination_observation.rs
├── lubricant_analysis_reference.rs
└── verification.rs
```

### 65\. Cleaning and preservation activities

```text
src/cleaning/
├── mod.rs
├── cleaning_requirement.rs
├── cleaning_procedure_reference.rs
├── cleaning_material_reference.rs
├── contamination_evidence.rs
├── completion_evidence.rs
└── verification.rs
```

### 66\. Technical testing

```text
src/testing/
├── mod.rs
├── test_requirement.rs
├── test_procedure_reference.rs
├── test_context.rs
├── functional_test.rs
├── performance_test.rs
├── load_test_reference.rs
├── acceptance_test.rs
├── test_measurement.rs
├── test_result.rs
├── failed_test.rs
└── verification.rs
```

Equipment-specific testing must follow approved procedures. The generic Maintenance crate shall not invent physical test parameters.

### 67\. Maintenance quality

```text
src/quality/
├── mod.rs
├── quality_requirement.rs
├── workmanship_evidence.rs
├── inspection_reference.rs
├── acceptance_criteria.rs
├── nonconformance.rs
├── rework_requirement.rs
├── independent_verification.rs
├── quality_release.rs
└── reconciliation.rs
```

### Part XV — Safety and operational authority

### 68\. Maintenance safety

```text
src/safety/
├── mod.rs
├── hazard_reference.rs
├── task_hazard_assessment.rs
├── safety_requirement.rs
├── protective_equipment_reference.rs
├── personnel_competence.rs
├── operating_restriction.rs
├── safety_hold.rs
├── stop_work_authority.rs
├── incident_reference.rs
├── emergency_escalation.rs
├── safety_verification.rs
└── release_requirements.rs
```

Safety requirements shall be proportionate to the equipment, work and applicable jurisdiction.

Vimbai shall administer and verify safety evidence. It must not represent itself as a replacement for physical safety systems, qualified engineers or regulatory inspectors.

### 69\. Permit-to-work integration

```text
src/permits/
├── mod.rs
├── permit_requirement.rs
├── permit_reference.rs
├── permit_scope.rs
├── permit_authority.rs
├── permit_validity.rs
├── permit_conditions.rs
├── conflicting_permits.rs
├── permit_suspension.rs
├── permit_expiry.rs
├── permit_closure.rs
└── verification.rs
```

Permits must be bound to the applicable equipment, work scope, personnel, location and validity period.

### 70\. Equipment isolation evidence

```text
src/isolation/
├── mod.rs
├── isolation_requirement.rs
├── isolation_plan_reference.rs
├── energy_source_reference.rs
├── isolation_authority.rs
├── isolation_confirmation.rs
├── independent_verification.rs
├── isolation_status.rs
├── isolation_release_reference.rs
└── verification.rs
```

Maintenance shall record approved isolation evidence and enforce work-release prerequisites.

It shall not remotely energise, de-energise or control hazardous equipment merely because a software status changes.

### 71\. Commissioning

```text
src/commissioning/
├── mod.rs
├── commissioning_reference.rs
├── installation_evidence.rs
├── configuration_verification.rs
├── commissioning_test_reference.rs
├── operating_baseline.rs
├── maintenance_plan_activation.rs
├── handover_evidence.rs
└── verification.rs
```

### 72\. Return to service

```text
src/return_to_service/
├── mod.rs
├── release_request.rs
├── technical_completion_evidence.rs
├── inspection_confirmation.rs
├── testing_confirmation.rs
├── permit_closure_evidence.rs
├── isolation_release_evidence.rs
├── outstanding_defect_review.rs
├── operating_restrictions.rs
├── release_authority.rs
├── release_confirmation.rs
└── verification.rs
```

### Return-to-service decision

Maintenance work technically completed

Required inspections passed

Applicable tests passed

Safety holds resolved

Required permits and isolation records reconciled

Authorised release evidence obtained

Requirements satisfied

Eligible for authorised release

Requirements unresolved

Remain restricted or unavailable

A completed work order does not automatically establish that equipment is safe to operate.

### Part XVI — Equipment lifecycle and obsolescence

### 73\. Equipment preservation

```text
src/preservation/
├── mod.rs
├── preservation_plan.rs
├── storage_condition.rs
├── idle_equipment_requirements.rs
├── seasonal_preservation.rs
├── long_term_preservation.rs
├── periodic_inspection.rs
├── reactivation_requirement.rs
└── verification.rs
```

### 74\. Decommissioning

```text
src/decommissioning/
├── mod.rs
├── decommissioning_reference.rs
├── technical_withdrawal.rs
├── equipment_isolation_reference.rs
├── component_removal_evidence.rs
├── environmental_requirement_reference.rs
├── final_condition_evidence.rs
├── asset_disposal_reference.rs
└── reconciliation.rs
```

Assets and Accounting retain responsibility for financial disposal and derecognition.

### 75\. Lifecycle management

```text
src/lifecycle/
├── mod.rs
├── equipment_lifecycle.rs
├── maintenance_lifecycle.rs
├── component_lifecycle.rs
├── condition_lifecycle.rs
├── defect_lifecycle.rs
├── failure_lifecycle.rs
├── work_order_lifecycle.rs
├── configuration_lifecycle.rs
├── transition.rs
├── transition_guard.rs
└── verification.rs
```

### Independent lifecycle dimensions

| Dimension                | Example state                    |
| ------------------------ | -------------------------------- |
| Financial asset          | Fully depreciated                |
| Physical equipment       | Installed                        |
| Operational availability | Available                        |
| Technical condition      | Serviceable                      |
| Maintenance status       | Service due soon                 |
| Safety status            | Released                         |
| Work order               | Scheduled                        |
| Financial reconciliation | No outstanding maintenance costs |

These states must never be collapsed into one overloaded status field.

### 76\. Obsolescence

```text
src/obsolescence/
├── mod.rs
├── obsolescence_observation.rs
├── manufacturer_support_reference.rs
├── spare_part_availability.rs
├── component_discontinuation.rs
├── technical_support_expiry.rs
├── replacement_candidate.rs
├── compatibility_reference.rs
├── operational_risk_reference.rs
└── recommendation.rs
```

### Part XVII — Advanced reliability engineering

### 77\. Reliability engineering

```text
src/reliability_engineering/
├── mod.rs
├── functional_analysis/
│   ├── mod.rs
│   ├── required_function.rs
│   ├── performance_requirement.rs
│   └── functional_failure.rs
├── fmea/
│   ├── mod.rs
│   ├── failure_mode.rs
│   ├── failure_effect.rs
│   ├── failure_cause.rs
│   ├── detection_evidence.rs
│   └── mitigation_reference.rs
├── fmeca/
│   ├── mod.rs
│   ├── criticality_reference.rs
│   ├── consequence_assessment.rs
│   └── intervention_requirement.rs
├── root_cause/
│   ├── mod.rs
│   ├── investigation.rs
│   ├── causal_relationship.rs
│   ├── contributing_factor.rs
│   ├── evidence.rs
│   ├── corrective_action.rs
│   └── effectiveness_review.rs
├── fault_tree/
│   ├── mod.rs
│   ├── system_failure_reference.rs
│   ├── failure_relationship.rs
│   └── model_reference.rs
├── reliability_block/
│   ├── mod.rs
│   ├── component_relationship.rs
│   ├── redundancy_reference.rs
│   └── model_reference.rs
├── rcm/
│   ├── mod.rs
│   ├── functional_requirements.rs
│   ├── failure_consequences.rs
│   ├── task_applicability.rs
│   ├── strategy_selection.rs
│   └── review.rs
├── tpm/
│   ├── mod.rs
│   ├── equipment_losses.rs
│   ├── operator_participation.rs
│   ├── planned_maintenance.rs
│   └── improvement_reference.rs
└── verification.rs
```

Maintenance owns the application of reliability engineering to equipment and maintenance decisions.

Generic probability, graph analysis, statistical modelling and optimisation engines shall remain within their approved shared authorities.

### 78\. Maintenance optimisation

```text
src/maintenance_optimisation/
├── mod.rs
├── optimisation_context.rs
├── objective_definition.rs
├── safety_constraints.rs
├── regulatory_constraints.rs
├── reliability_constraints.rs
├── resource_constraints.rs
├── budget_reference.rs
├── maintenance_interval_proposal.rs
├── replacement_timing_proposal.rs
├── spare_part_requirement_proposal.rs
├── shutdown_window_proposal.rs
├── scenario_reference.rs
├── sensitivity_reference.rs
├── recommendation.rs
└── verification.rs
```

Optimisation shall consider reliability, maintenance cost, downtime, resource availability, operational demand and risk.

Cost minimisation must never override mandatory safety or regulatory constraints.

### Part XVIII — Maintenance economics and actuarial integration

### 79\. Maintenance economics

```text
src/maintenance_economics/
├── mod.rs
├── maintenance_cost_context.rs
├── labour_cost_reference.rs
├── material_cost_reference.rs
├── contractor_cost_reference.rs
├── tool_cost_reference.rs
├── overhead_cost_reference.rs
├── downtime_cost_reference.rs
├── warranty_recovery_reference.rs
├── lifecycle_cost_reference.rs
├── total_cost_of_ownership_reference.rs
├── repair_or_replace/
│   ├── mod.rs
│   ├── repair_scenario.rs
│   ├── replacement_scenario.rs
│   ├── remaining_life_reference.rs
│   ├── cash_flow_reference.rs
│   ├── residual_value_reference.rs
│   ├── risk_reference.rs
│   └── comparison_reference.rs
├── budget_variance_reference.rs
└── reconciliation.rs
```

Costing, Finance, Assets and Accounting shall remain authoritative for their respective calculations and financial determinations.

### 79.1 Repair versus replacement illustration

### Maintenance economic comparison

Immediate repair cost

$2,000

Replacement cost

$10,000

Existing equipment annual maintenance

$3,000

Replacement annual maintenance

$1,000

Comparison period

### 5 years

Repair and retain

### $17,000

Replace equipment

### $15,000

Undiscounted illustrative maintenance expenditure only. A complete decision also considers useful life, safety, downtime, energy consumption, residual value, financing and uncertainty.

### 80\. Actuarial integration

```text
src/actuarial_integration/
├── mod.rs
├── equipment_population.rs
├── exposure_definition.rs
├── failure_observations.rs
├── censored_observations.rs
├── survival_model_reference.rs
├── hazard_model_reference.rs
├── weibull_model_reference.rs
├── exponential_model_reference.rs
├── competing_risk_reference.rs
├── failure_frequency_reference.rs
├── repair_severity_reference.rs
├── expected_maintenance_cost_reference.rs
├── warranty_exposure_reference.rs
├── remaining_useful_life_reference.rs
├── uncertainty_reference.rs
├── scenario_reference.rs
├── model_validation_reference.rs
└── verification.rs
```

Actuarial and statistical methods may support:

| Application                  | Purpose                                               |
| ---------------------------- | ----------------------------------------------------- |
| Survival analysis            | Estimate equipment survival under defined conditions  |
| Weibull modelling            | Analyse applicable deterioration and failure patterns |
| Hazard modelling             | Estimate conditional failure intensity                |
| Frequency-severity modelling | Estimate maintenance expenditure distributions        |
| Remaining useful life        | Estimate the distribution of remaining service life   |
| Warranty modelling           | Assess expected warranty exposure                     |
| Monte Carlo scenarios        | Examine uncertainty in future maintenance costs       |
| Renewal modelling            | Evaluate recurring failure and replacement cycles     |

The proposed Common Actuarial and Statistics components shall own reusable mathematical models.

Maintenance shall provide equipment-specific observations, exposure definitions, model applicability and operational interpretation.

For example, a Weibull survival model may be expressed as:

S(t)=e^{-(t/\\eta)^\\beta}

Where represents operating exposure, is the scale parameter and is the shape parameter.

Maintenance must not assume that every equipment population follows a Weibull distribution. Model selection and validation are mandatory.

### Part XIX — Environmental sustainability

### 81\. Sustainable maintenance

```text
src/sustainability/
├── mod.rs
├── energy_efficiency_evidence.rs
├── equipment_efficiency_history.rs
├── leakage_observation.rs
├── resource_consumption_evidence.rs
├── lubricant_consumption_evidence.rs
├── waste_generation_evidence.rs
├── reusable_component_reference.rs
├── remanufactured_component_reference.rs
├── lifecycle_extension_evidence.rs
├── environmental_incident_reference.rs
└── reconciliation.rs
```

Maintenance shall provide environmental evidence supporting:

* Reduced energy consumption.

* Extended equipment service life.

* Reduced material waste.

* Leak detection and correction.

* Component repair and reuse.

* Sustainable replacement decisions.

Environmental remains authoritative for emissions calculations and environmental accounting.

### Part XX — Industry-specific maintenance

### 82\. Sector profiles

```text
src/sector_profiles/
├── mod.rs
├── profile_registry.rs
├── profile_requirements.rs
├── applicability.rs
├── household/
│   ├── mod.rs
│   ├── appliances.rs
│   ├── solar_equipment.rs
│   └── water_equipment.rs
├── automotive/
│   ├── mod.rs
│   ├── vehicle_service.rs
│   ├── component_requirements.rs
│   └── usage_triggers.rs
├── transport/
│   ├── mod.rs
│   ├── fleet_requirements.rs
│   ├── rail_requirements.rs
│   ├── maritime_requirements.rs
│   └── aviation_requirements.rs
├── manufacturing/
│   ├── mod.rs
│   ├── production_equipment.rs
│   ├── production_windows.rs
│   └── reliability_requirements.rs
├── agriculture/
│   ├── mod.rs
│   ├── agricultural_machinery.rs
│   ├── irrigation_equipment.rs
│   └── seasonal_requirements.rs
├── mining/
│   ├── mod.rs
│   ├── mobile_equipment.rs
│   ├── processing_equipment.rs
│   └── harsh_environment.rs
├── energy/
│   ├── mod.rs
│   ├── generation_equipment.rs
│   ├── renewable_equipment.rs
│   ├── storage_equipment.rs
│   └── distribution_equipment.rs
├── healthcare/
│   ├── mod.rs
│   ├── medical_equipment.rs
│   ├── calibration_requirements.rs
│   └── clinical_release_requirements.rs
├── buildings/
│   ├── mod.rs
│   ├── electrical_systems.rs
│   ├── water_systems.rs
│   ├── ventilation_systems.rs
│   └── structural_inspection_reference.rs
├── infrastructure/
│   ├── mod.rs
│   ├── roads.rs
│   ├── bridges.rs
│   ├── pipelines.rs
│   └── public_facilities.rs
├── telecommunications/
│   ├── mod.rs
│   ├── communication_equipment.rs
│   ├── power_equipment.rs
│   └── site_requirements.rs
├── technology/
│   ├── mod.rs
│   ├── hardware_equipment.rs
│   ├── data_centre_equipment.rs
│   └── cooling_equipment.rs
└── verification.rs
```

These modules shall provide profile bindings, applicability rules and maintenance-specific requirements.

They shall not contain separate maintenance engines.

Industry requirements should be represented through versioned, authorised reference data wherever possible.

### Part XXI — Controls, approvals and evidence

### 83\. Maintenance controls

```text
src/controls/
├── mod.rs
├── control_definition.rs
├── work_authority_control.rs
├── duplicate_work_control.rs
├── overdue_maintenance_control.rs
├── competence_control.rs
├── safety_release_control.rs
├── spare_part_compatibility_control.rs
├── expenditure_control_reference.rs
├── deferral_control.rs
├── configuration_change_control.rs
├── segregation_of_duties.rs
└── verification.rs
```

### 84\. Approvals

```text
src/approvals/
├── mod.rs
├── approval_requirement.rs
├── maintenance_plan_approval.rs
├── work_order_approval.rs
├── emergency_approval.rs
├── deferral_approval.rs
├── scope_change_approval.rs
├── contractor_approval.rs
├── technical_completion_approval.rs
├── return_to_service_approval.rs
├── approval_evidence.rs
└── validation.rs
```

Workflow shall own general-purpose approval routing.

Maintenance shall determine the business prerequisites requiring approval.

### 85\. Evidence

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── observation_evidence.rs
├── inspection_evidence.rs
├── diagnostic_evidence.rs
├── failure_evidence.rs
├── work_execution_evidence.rs
├── labour_evidence.rs
├── material_evidence.rs
├── contractor_evidence.rs
├── testing_evidence.rs
├── calibration_evidence.rs
├── safety_evidence.rs
├── approval_evidence.rs
├── release_evidence.rs
├── provenance.rs
├── integrity_reference.rs
└── verification.rs
```

Maintenance evidence may include photographs, sensor observations, signed inspection records, service reports, certificates, manufacturer documents and technician confirmations.

Platform Documents owns document storage and integrity. Multimodal owns document and image extraction.

### Part XXII — Cross-domain integration

### 86\. Integration architecture

```text
src/integration/
├── mod.rs
├── assets/
│   ├── mod.rs
│   ├── asset_reference.rs
│   ├── asset_status_evidence.rs
│   ├── useful_life_review_request.rs
│   ├── component_replacement_evidence.rs
│   └── reconciliation.rs
├── inventory/
│   ├── mod.rs
│   ├── part_requirement.rs
│   ├── reservation_request.rs
│   ├── issue_confirmation.rs
│   ├── return_confirmation.rs
│   └── reconciliation.rs
├── procurement/
│   ├── mod.rs
│   ├── acquisition_requirement.rs
│   ├── contractor_requirement.rs
│   └── reconciliation.rs
├── purchases/
│   ├── mod.rs
│   ├── acquisition_reference.rs
│   ├── received_service_evidence.rs
│   └── reconciliation.rs
├── costing/
│   ├── mod.rs
│   ├── cost_object_reference.rs
│   ├── labour_cost_evidence.rs
│   ├── material_cost_evidence.rs
│   ├── contractor_cost_evidence.rs
│   └── reconciliation.rs
├── accounting/
│   ├── mod.rs
│   ├── maintenance_expense_evidence.rs
│   ├── capitalisation_assessment_request.rs
│   ├── component_derecognition_reference.rs
│   ├── provision_reference.rs
│   ├── financial_commitment_receipt.rs
│   └── reconciliation.rs
├── transport/
│   ├── mod.rs
│   ├── vehicle_reference.rs
│   ├── usage_evidence.rs
│   ├── operational_restriction.rs
│   └── release_evidence.rs
├── manufacturing/
│   ├── mod.rs
│   ├── equipment_reference.rs
│   ├── production_usage.rs
│   ├── maintenance_window.rs
│   └── availability_evidence.rs
├── projects/
│   ├── mod.rs
│   ├── project_reference.rs
│   ├── maintenance_work_package.rs
│   └── completion_evidence.rs
├── payroll/
│   ├── mod.rs
│   ├── employee_reference.rs
│   ├── labour_activity_evidence.rs
│   └── reconciliation.rs
├── budgeting/
│   ├── mod.rs
│   ├── maintenance_budget_reference.rs
│   ├── expenditure_requirement.rs
│   └── reconciliation.rs
├── contracts/
│   ├── mod.rs
│   ├── service_agreement_reference.rs
│   ├── warranty_reference.rs
│   └── performance_evidence.rs
├── insurance/
│   ├── mod.rs
│   ├── insured_equipment_reference.rs
│   ├── damage_evidence.rs
│   └── claim_reference.rs
├── risk/
│   ├── mod.rs
│   ├── risk_assessment_reference.rs
│   └── failure_evidence.rs
├── environmental/
│   ├── mod.rs
│   ├── resource_consumption_evidence.rs
│   └── environmental_observation.rs
├── automation/
│   ├── mod.rs
│   ├── scheduling_requirement.rs
│   └── scheduled_operation_reference.rs
├── workflow/
│   ├── mod.rs
│   ├── approval_requirement.rs
│   └── approval_receipt.rs
├── multimodal/
│   ├── mod.rs
│   ├── captured_document_reference.rs
│   └── extracted_observation.rs
├── operation_identity.rs
├── authority_receipts.rs
├── failure_semantics.rs
└── compatibility.rs
```

These modules shall contain Maintenance-facing contracts and validated references, not copies of neighbouring domain implementations.

### 87\. Dependency rules

The inspected repository dependency-rules document establishes R5:

> A domain may not import another domain. Two domains talk through a published surface.

Therefore, Maintenance shall not directly depend on sibling domain crates.

Application shall coordinate operations involving Maintenance, Assets, Inventory, Costing, Accounting and other domains.

### Proposed Cargo manifest

```toml
[package]
name = "vimbai_service_maintenance"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde = { workspace = true }
serde_json = { workspace = true }
```

The final manifest shall be reconciled against the actual workspace dependency configuration.

The crate root shall enforce:

```rust
#![forbid(unsafe_code)]
```

This proposed manifest has not been compiled.

### Part XXIII — Continuous financial processing

### 88\. Financial treatment boundaries

Maintenance shall provide operational facts supporting financial recognition without independently determining journal accounts.

| Maintenance activity        | Potential financial treatment                                      |
| --------------------------- | ------------------------------------------------------------------ |
| Routine servicing           | Operating expense                                                  |
| Spare parts consumed        | Inventory reduction and applicable cost recognition                |
| Technician labour           | Labour expense or applicable cost allocation                       |
| Major component replacement | Capitalisation assessment and possible component derecognition     |
| Major inspection            | Capitalisation assessment under applicable accounting requirements |
| Contractor maintenance      | Expense or asset cost with corresponding settlement or liability   |
| Warranty repair             | Assessment of applicable warranty recovery                         |
| Equipment damage            | Impairment or insurance assessment                                 |
| Useful life extension       | Review of accounting estimates                                     |
| Future planned maintenance  | Budget or forecast, not automatically a recognised liability       |

These are possible accounting treatments, not hardcoded Maintenance posting rules.

### 89\. Maintenance cost example

Assume an organisation services a machine using spare parts, internal labour and contractor services.

Illustrative maintenance work order

### $1,250.00

Spare parts consumed

$450.00

Internal labour allocated

$300.00

Contractor services

$400.00

Other allocated costs

$100.00

Costing confirms the work-order cost. Accounting determines the appropriate recognition and avoids duplicating costs already recognised through payroll, inventory or supplier invoices.

### 90\. End-to-end processing

1

Maintenance requirement identified

2

Work order created and authorised

3

Resources requested from their authoritative domains

4

Technician records actual work and resource consumption

5

Inventory confirms spare part movements

6

Costing confirms applicable maintenance costs

7

Accounting determines recognition and measurement

8

Approved ledger pathway commits financial effects

9

Maintenance receives and reconciles authority receipts

10

Reporting exposes current recognised financial results

Users shall not have to wait until month-end to view maintenance expenditure already recognised and committed.

Financial recognition may occur while maintenance work remains in progress, depending on the applicable accounting treatment.

### Part XXIV — Reconciliation and persistence

### 91\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── work_order_reconciliation.rs
├── task_reconciliation.rs
├── labour_reconciliation.rs
├── material_reconciliation.rs
├── tool_reconciliation.rs
├── contractor_reconciliation.rs
├── purchase_reconciliation.rs
├── inventory_reconciliation.rs
├── costing_reconciliation.rs
├── asset_reconciliation.rs
├── accounting_reconciliation.rs
├── configuration_reconciliation.rs
├── release_reconciliation.rs
├── discrepancy.rs
├── resolution.rs
└── verification.rs
```

Maintenance reconciliation establishes agreement between operational records and the relevant authorities.

Ledger Services retains financial ledger reconciliation authority.

### 92\. Persistence

```text
src/persistence/
├── mod.rs
├── repositories/
│   ├── mod.rs
│   ├── maintainable_objects.rs
│   ├── equipment_profiles.rs
│   ├── component_relationships.rs
│   ├── configurations.rs
│   ├── condition_observations.rs
│   ├── meter_readings.rs
│   ├── maintenance_plans.rs
│   ├── work_orders.rs
│   ├── execution_records.rs
│   ├── defects.rs
│   ├── failures.rs
│   ├── inspections.rs
│   └── reconciliation.rs
├── transaction_requirements.rs
├── revision_control.rs
├── operation_state.rs
├── idempotency_records.rs
├── snapshot_reference.rs
├── pagination.rs
└── consistency.rs
```

Database adapters shall remain responsible for SQLite, PostgreSQL, transaction isolation, durability and storage implementation.

Maintenance must not create another database engine.

### 93\. Queries

```text
src/queries/
├── mod.rs
├── equipment_maintenance_history.rs
├── component_history.rs
├── condition_history.rs
├── meter_history.rs
├── due_maintenance.rs
├── overdue_maintenance.rs
├── open_work_orders.rs
├── maintenance_backlog.rs
├── failure_history.rs
├── inspection_history.rs
├── resource_requirements.rs
├── maintenance_cost_references.rs
├── equipment_availability.rs
├── reconciliation_status.rs
├── historical_snapshot.rs
└── pagination.rs
```

Queries shall support historical snapshots and complete paginated retrieval.

No fixed 500-record or 1,000-record ceiling shall silently truncate authoritative maintenance history.

### 94\. Projections

```text
src/projections/
├── mod.rs
├── maintenance_dashboard.rs
├── equipment_health_overview.rs
├── maintenance_calendar.rs
├── work_order_overview.rs
├── overdue_work_overview.rs
├── failure_overview.rs
├── availability_overview.rs
├── resource_overview.rs
├── maintenance_cost_overview.rs
└── rebuild.rs
```

Projections must be reconstructable and must not become independent authoritative records.

### Part XXV — Maintenance metrics and intelligence

### 95\. Metrics

```text
src/metrics/
├── mod.rs
├── metric_definition.rs
├── metric_context.rs
├── operating_exposure.rs
├── reliability_metrics.rs
├── availability_metrics.rs
├── maintainability_metrics.rs
├── maintenance_compliance.rs
├── schedule_compliance.rs
├── backlog_metrics.rs
├── emergency_work_ratio.rs
├── preventive_work_ratio.rs
├── repeat_failure_metrics.rs
├── maintenance_cost_reference.rs
├── equipment_effectiveness_reference.rs
└── verification.rs
```

### Overall Equipment Effectiveness

Manufacturing may consume Maintenance availability evidence when determining OEE.

OEE=Availability\\times Performance\\times Quality

### Equipment effectiveness illustration

Availability

### 90%

Performance

### 95%

Quality

### 98%

Overall Equipment Effectiveness

### 83.79%

Maintenance supplies relevant availability and downtime evidence. Manufacturing retains production performance and quality measurement authority.

### 96\. Maintenance intelligence

```text
src/intelligence/
├── mod.rs
├── intelligence_context.rs
├── overdue_service_signals.rs
├── recurring_failure_signals.rs
├── deterioration_signals.rs
├── abnormal_consumption_signals.rs
├── excessive_downtime_signals.rs
├── abnormal_repair_cost_signals.rs
├── spare_part_shortage_signals.rs
├── warranty_opportunity_signals.rs
├── maintenance_interval_review.rs
├── replacement_opportunity_signals.rs
├── resource_conflict_signals.rs
├── safety_hold_signals.rs
├── recommendation_context.rs
├── recommendation_explanation.rs
├── recommendation_validation.rs
└── feedback.rs
```

Vimbai should be capable of identifying equipment that repeatedly fails after repairs, vehicles with rising maintenance costs, machines approaching scheduled service and components with unusual deterioration.

This intelligence shall work through deterministic rules, validated observations and approved statistical models.

Platform Intelligence shall provide the general intelligence infrastructure.

Recommendations must remain distinct from authorised maintenance decisions.

### Part XXVI — Domain events

### 97\. Maintenance events

```text
src/events/
├── mod.rs
├── definitions.rs
├── envelope_reference.rs
├── equipment_events.rs
├── condition_events.rs
├── meter_events.rs
├── inspection_events.rs
├── defect_events.rs
├── failure_events.rs
├── maintenance_plan_events.rs
├── work_order_events.rs
├── execution_events.rs
├── downtime_events.rs
├── component_events.rs
├── safety_events.rs
├── release_events.rs
├── reconciliation_events.rs
├── event_version.rs
└── validation.rs
```

Proposed event names:

```text
maintenance.condition.observed
maintenance.condition.deteriorated
maintenance.meter.reading_recorded
maintenance.inspection.completed
maintenance.inspection.failed
maintenance.defect.reported
maintenance.failure.confirmed
maintenance.service.due
maintenance.service.overdue
maintenance.work_order.created
maintenance.work_order.approved
maintenance.work_order.released
maintenance.work_order.started
maintenance.work_order.suspended
maintenance.work_order.completed
maintenance.component.replaced
maintenance.downtime.started
maintenance.downtime.ended
maintenance.safety_hold.applied
maintenance.safety_hold.resolved
maintenance.equipment.release_confirmed
maintenance.work_order.reconciled
maintenance.work_order.closed
```

Platform Events owns delivery infrastructure.

Repeated event delivery must not duplicate work orders, material issues or financial consequences.

### Part XXVII — Offline-first maintenance

### 98\. Offline infrastructure

```text
src/offline/
├── mod.rs
├── capabilities.rs
├── local_authority.rs
├── delegated_authority.rs
├── cached_equipment_profiles.rs
├── cached_maintenance_plans.rs
├── cached_procedure_references.rs
├── cached_work_orders.rs
├── offline_inspection.rs
├── offline_meter_reading.rs
├── offline_defect_reporting.rs
├── offline_work_execution.rs
├── offline_evidence_capture.rs
├── pending_resource_operations.rs
├── authority_expiry.rs
├── safety_restrictions.rs
└── verification.rs
```

Maintenance must remain usable in environments with no internet connection, including farms, mines, rural communities and remote industrial facilities.

| Operation                                | Offline treatment                                        |
| ---------------------------------------- | -------------------------------------------------------- |
| Record equipment condition               | Permitted                                                |
| Record meter reading                     | Permitted                                                |
| Photograph a defect                      | Permitted                                                |
| Record completed maintenance work        | Permitted under applicable authority                     |
| Consume locally controlled spare parts   | Requires local Inventory authority                       |
| Consume centrally controlled spare parts | Requires delegated authority or pending confirmation     |
| Approve safety-critical work             | Requires valid applicable authority                      |
| Release safety-critical equipment        | Requires verified prerequisites and applicable authority |
| Commit local maintenance expenses        | Permitted when the local Book is authoritative           |
| Confirm remote financial effects         | Requires authoritative remote commitment evidence        |

Loss of internet connectivity must not automatically prevent locally authorised maintenance.

However, missing remote authority must not be interpreted as permission.

### 99\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── maintenance_operation_exchange.rs
├── equipment_revision_exchange.rs
├── meter_observation_exchange.rs
├── condition_observation_exchange.rs
├── work_order_exchange.rs
├── inspection_exchange.rs
├── execution_evidence_exchange.rs
├── component_change_exchange.rs
├── authority_receipt_exchange.rs
├── dependency_tracking.rs
├── conflict_classification.rs
├── conflict_resolution.rs
└── verification.rs
```

Last-write-wins shall not silently resolve conflicting component installations, work-order completions, safety holds or equipment release decisions.

### Part XXVIII — Concurrency, distributed and federated operation

### 100\. Concurrency

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── operation_preconditions.rs
├── equipment_work_claim.rs
├── work_order_assignment_claim.rs
├── task_completion_claim.rs
├── component_installation_claim.rs
├── meter_sequence_control.rs
├── maintenance_window_claim.rs
├── release_conflict.rs
├── conflict_detection.rs
└── verification.rs
```

Two technicians must not simultaneously install different components into the same exclusive equipment position without conflict detection.

Compatible concurrent maintenance work shall remain possible.

Concurrency control must operate at the appropriate equipment, component, work-order or resource scope rather than locking an entire organisation.

### 101\. Distributed maintenance

```text
src/distributed/
├── mod.rs
├── organisation_partition.rs
├── facility_partition.rs
├── equipment_partition.rs
├── maintenance_authority_assignment.rs
├── remote_work_order.rs
├── cross_facility_coordination.rs
├── distributed_resource_reference.rs
├── coordination_state.rs
├── partial_failure.rs
└── reconciliation.rs
```

### Organisation maintenance coordination

Facility A

Operational

Independent work execution

Facility B

Connection unavailable

Local authorised operation

Facility C

Operational

Independent work execution

Failure in one facility shall not automatically prevent maintenance in unrelated facilities.

### 102\. Federated maintenance

```text
src/federation/
├── mod.rs
├── participant_reference.rs
├── maintenance_agreement_reference.rs
├── equipment_owner_reference.rs
├── service_provider_reference.rs
├── shared_work_reference.rs
├── shared_inspection_evidence.rs
├── shared_completion_evidence.rs
├── shared_certificate_reference.rs
├── external_authority.rs
├── trust_evidence.rs
├── selective_disclosure.rs
└── reconciliation.rs
```

An equipment owner and independent maintenance contractor may exchange work requests, inspection results and completion evidence while maintaining separate Books and financial records.

Federation shall not grant unrestricted access to another organisation's maintenance history.

### Part XXIX — Resilience and recovery

### 103\. Resilience

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── interrupted_execution.rs
├── connectivity_failure.rs
├── power_interruption.rs
├── storage_failure_reference.rs
├── sensor_failure.rs
├── resource_authority_failure.rs
├── financial_authority_failure.rs
├── degraded_operation.rs
├── retry_eligibility.rs
├── isolation.rs
└── continuity.rs
```

### 104\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_work_order.rs
├── interrupted_inspection.rs
├── interrupted_component_change.rs
├── interrupted_material_issue.rs
├── interrupted_labour_record.rs
├── missing_inventory_receipt.rs
├── missing_costing_receipt.rs
├── missing_financial_receipt.rs
├── unresolved_release_operation.rs
├── orphaned_operation.rs
├── compensation_request.rs
├── replay_validation.rs
├── reconciliation_recovery.rs
├── projection_rebuild.rs
└── recovery_verification.rs
```

### Recovery scenario

A technician records the consumption of a replacement bearing. Inventory commits the stock issue, but the device loses power before Maintenance receives confirmation.

On restart, Maintenance shall recover the original operation identity, query Inventory for the authoritative outcome, recover the receipt and reconcile the work order.

It must not issue another bearing simply because its local operation remains pending.

The same principle applies to labour costs, contractor expenses and financial commitments.

Cross-authority operations shall preserve durable coordination state. Where a shared atomic transaction is unavailable, Vimbai must not falsely claim distributed atomicity.

### Part XXX — Security, privacy and compliance

### 105\. Maintenance security

```text
src/security/
├── mod.rs
├── operation_permissions.rs
├── equipment_access.rs
├── work_order_access.rs
├── technician_authority.rs
├── inspection_authority.rs
├── configuration_change_authority.rs
├── safety_release_authority.rs
├── contractor_access.rs
├── evidence_access.rs
├── segregation_of_duties.rs
├── external_evidence_validation.rs
├── replay_protection_requirements.rs
└── security_evidence.rs
```

Identity, RBAC, ABAC and Security shall provide authoritative security decisions.

Maintenance shall define the business-specific permissions required for its operations.

### 106\. Privacy

```text
src/privacy/
├── mod.rs
├── equipment_information_classification.rs
├── facility_information_classification.rs
├── technician_information.rs
├── contractor_information.rs
├── confidential_configuration.rs
├── sensitive_location_reference.rs
├── selective_disclosure.rs
├── redaction_requirements.rs
├── retention_reference.rs
└── export_validation.rs
```

Industrial maintenance records may expose sensitive equipment configurations, operational vulnerabilities and critical infrastructure locations.

Such records must receive appropriate access protection.

### 107\. Compliance

```text
src/compliance/
├── mod.rs
├── jurisdiction_reference.rs
├── regulatory_requirement_reference.rs
├── statutory_inspection_reference.rs
├── equipment_certification_reference.rs
├── personnel_certification_reference.rs
├── manufacturer_requirement_reference.rs
├── environmental_requirement_reference.rs
├── safety_requirement_reference.rs
├── documentation_requirements.rs
├── retention_requirements.rs
└── compliance_evidence.rs
```

Potential standards and frameworks include:

| Standard         | Applicable subject                                  |
| ---------------- | --------------------------------------------------- |
| ISO 55000 series | Asset management                                    |
| ISO 14224        | Equipment reliability and maintenance data          |
| ISO 17359        | Condition monitoring                                |
| ISO 13374 series | Condition monitoring data processing                |
| ISO 13381 series | Prognostics                                         |
| IEC 60812        | Failure mode and effects analysis                   |
| IEC 60300 series | Dependability management                            |
| ISO 45001        | Occupational health and safety management           |
| ISO 14001        | Environmental management                            |
| ISO 9001         | Quality management                                  |
| EN 13306         | Maintenance terminology                             |
| EN 15341         | Maintenance performance indicators                  |
| SAE JA1011       | Reliability-centred maintenance evaluation criteria |

These are proposed alignment targets. Compliance shall require assessment against the applicable edition, scope and jurisdiction.

### Part XXXI — Interoperability and migration

### 108\. Interoperability

```text
src/interoperability/
├── mod.rs
├── equipment_mapping.rs
├── component_mapping.rs
├── maintenance_plan_mapping.rs
├── work_order_mapping.rs
├── inspection_mapping.rs
├── failure_mapping.rs
├── meter_mapping.rs
├── condition_mapping.rs
├── certificate_mapping.rs
├── resource_mapping.rs
├── unit_mapping.rs
├── compatibility.rs
└── validation.rs
```

Potential integration environments include industrial control systems, existing CMMS and EAM systems, fleet management systems, building management systems, ERP platforms and IoT devices.

Platform Integrations shall own external protocols and connectors, including applicable OPC UA, MQTT and other industrial interfaces.

Maintenance shall consume validated operational evidence without becoming an industrial network controller.

### 109\. Migration

```text
src/migration/
├── mod.rs
├── source_mapping.rs
├── asset_reference_mapping.rs
├── equipment_mapping.rs
├── component_mapping.rs
├── historical_service_mapping.rs
├── work_order_mapping.rs
├── inspection_mapping.rs
├── failure_history_mapping.rs
├── meter_history_mapping.rs
├── spare_part_mapping.rs
├── cost_reference_mapping.rs
├── duplicate_detection.rs
├── migration_validation.rs
└── reconciliation.rs
```

Maintenance shall support migration from handwritten service books, paper inspection forms, spreadsheets, legacy asset registers and existing maintenance management systems.

Data shall own migration pipelines. Multimodal shall own document extraction.

Maintenance shall own maintenance-specific interpretation and reconciliation.

Historical maintenance expenditure must not be reposted simply because its operational history is imported.

### Part XXXII — Performance and independent verification

### 110\. Performance

```text
src/performance/
├── mod.rs
├── resource_requirements.rs
├── equipment_query_requirements.rs
├── work_order_query_requirements.rs
├── condition_stream_requirements.rs
├── meter_stream_requirements.rs
├── bulk_inspection_requirements.rs
├── scheduling_workload.rs
├── reconciliation_workload.rs
├── backpressure_requirements.rs
└── performance_evidence.rs
```

Maintenance shall scale from one household appliance to distributed organisations with millions of maintainable components.

High-volume telemetry must use bounded streaming and appropriate backpressure.

Resource constraints shall be configurable rather than arbitrary universal business limits.

### 111\. Independent verification

```text
src/verification/
├── mod.rs
├── invariant_verification.rs
├── equipment_identity_verification.rs
├── component_hierarchy_verification.rs
├── configuration_verification.rs
├── meter_verification.rs
├── condition_verification.rs
├── maintenance_plan_verification.rs
├── work_order_verification.rs
├── execution_verification.rs
├── inspection_verification.rs
├── resource_reference_verification.rs
├── safety_release_verification.rs
├── financial_reference_verification.rs
├── recovery_verification.rs
└── independent_verification.rs
```

Independent verification must establish that maintenance history, equipment configuration, resource consumption, technical completion and financial references agree with their respective authoritative records.

### Part XXXIII — Core domain model

### 112\. Proposed primary types

```text
MaintainableObjectId
EquipmentId
ComponentId
FunctionalLocationId
MaintenanceContext
EquipmentProfile
EquipmentConfiguration
ConfigurationRevision
ConditionObservation
ConditionAssessment
MeterDefinition
MeterReading
MaintenanceStrategy
MaintenancePlan
MaintenanceTrigger
MaintenanceTask
MaintenanceRequest
MaintenanceWorkOrder
WorkOrderRevision
MaintenanceExecution
MaintenanceResourceRequirement
Inspection
InspectionResult
Defect
FailureEvent
ReliabilityAssessment
MaintenanceWindow
DowntimeEvent
MaintenanceDeferral
SafetyHold
ReturnToServiceEvidence
MaintenanceOperation
AuthorityReceipt
MaintenanceReconciliation
```

### 113\. Illustrative work order aggregate

```rust
pub struct MaintenanceWorkOrder {
    pub id: WorkOrderId,
    pub book: BookReference,
    pub organisation: Option<OrganisationReference>,
    pub equipment: MaintainableObjectReference,
    pub source: MaintenanceSource,
    pub strategy: MaintenanceStrategyReference,
    pub scope: WorkScopeReference,
    pub priority: MaintenancePriority,
    pub plan_revision: Option<PlanRevisionReference>,
    pub execution_status: ExecutionStatus,
    pub safety_status: SafetyStatus,
    pub verification_status: VerificationStatus,
    pub resource_status: ResourceStatus,
    pub financial_status: FinancialStatus,
    pub reconciliation_status: ReconciliationStatus,
    pub revision: Revision,
}
```

This is a conceptual type model, not compiled repository code.

Authoritative constructors and transition methods shall enforce invariants rather than allowing unrestricted mutation of confirmed records.

### 114\. Time and measurement semantics

| Concept               | Required treatment                             |
| --------------------- | ---------------------------------------------- |
| Operating hours       | Validated cumulative or interval measurements  |
| Distance              | Exact quantity with explicit unit              |
| Equipment cycles      | Validated count                                |
| Temperature           | Measurement with unit and applicable precision |
| Pressure              | Measurement with unit and calibration evidence |
| Financial cost        | Authoritative exact Money representation       |
| Maintenance interval  | Explicit time or usage basis                   |
| Condition observation | Timestamp, source and quality                  |
| Failure probability   | Validated model estimate and uncertainty       |
| Missing observation   | Unknown, not zero                              |
| Maintenance due date  | Reproducible from the applicable plan revision |

Maintenance shall distinguish observation time, recording time, execution time, effective time and synchronisation time.

### Part XXXIV — Configuration and documentation

### 115\. Configuration structure

```text
config/
├── profiles/
│   ├── personal/
│   ├── household/
│   ├── commercial/
│   ├── industrial/
│   └── safety_critical/
├── strategies/
├── maintenance_policies/
├── inspection_policies/
├── condition_policies/
├── criticality_policies/
├── scheduling_policies/
├── safety_policies/
├── deferral_policies/
├── evidence_requirements/
└── README.md
```

### 116\. Reference data

```text
reference_data/
├── equipment_profiles/
├── component_profiles/
├── maintenance_task_templates/
├── failure_classification_references/
├── condition_classification_references/
├── manufacturer_requirement_references/
├── inspection_requirement_references/
├── industry_profiles/
├── provenance/
└── README.md
```

Reference data shall preserve source, version, applicability, effective dates and licensing requirements.

Vimbai must not invent manufacturer service intervals for equipment whose maintenance requirements are unknown.

### 117\. Schemas

```text
schemas/
├── maintainable_objects/
├── equipment_profiles/
├── components/
├── configurations/
├── condition_observations/
├── meter_readings/
├── maintenance_plans/
├── maintenance_requests/
├── work_orders/
├── inspections/
├── defects/
├── failures/
├── execution/
├── safety_evidence/
├── release_evidence/
├── reconciliation/
└── events/
```

Public API contracts shall remain reconciled with the existing root contract infrastructure.

### 118\. Documentation

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── authority-boundaries.md
│   ├── dependency-rules.md
│   ├── domain-model.md
│   ├── lifecycle-model.md
│   └── consistency-model.md
├── equipment/
│   ├── maintainable-objects.md
│   ├── component-hierarchies.md
│   ├── configurations.md
│   └── functional-locations.md
├── strategies/
│   ├── preventive.md
│   ├── corrective.md
│   ├── predictive.md
│   ├── condition-based.md
│   ├── risk-based.md
│   └── deferred.md
├── planning/
│   ├── maintenance-plans.md
│   ├── scheduling.md
│   ├── work-orders.md
│   └── resource-planning.md
├── reliability/
│   ├── failure-analysis.md
│   ├── reliability-centred-maintenance.md
│   ├── maintainability.md
│   ├── availability.md
│   └── actuarial-integration.md
├── execution/
├── safety/
├── integration/
├── financial-processing/
├── offline/
├── concurrency/
├── distributed/
├── recovery/
├── security/
├── compliance/
├── migration/
├── testing/
├── decisions/
└── components/
    └── README.md
```

Every implemented source file shall have corresponding engineering documentation describing its responsibility, dependencies, inputs, outputs, invariants, security requirements, failure behaviour and verification requirements.

### Part XXXV — User experience

### 119\. Personal and household maintenance

### My maintenance

Illustrative

Vehicle

Next service in 2,500 km

Scheduled

Solar system

Inspection due this week

Due soon

Water pump

Last inspection completed

Serviceable

Refrigerator

No maintenance currently due

Up to date

Record maintenance

Proposed interface with synthetic equipment information.

An individual shall be able to record servicing without creating a complex industrial work order.

### 120\. Enterprise maintenance workspace

### Maintenance operations

Illustrative enterprise workspace

Maintainable equipment

### 2,480

Open work orders

### 184

Overdue maintenance

### 23

Operational availability

### 96.8%

### Monthly maintenance expenditure

Equipment

Work orders

Inspections

Schedule

Failures

Spare parts

Reliability

Costs

Reports

Synthetic figures. This is not an existing Vimbai application screenshot.

### Part XXXVI — Testing and engineering assurance

### 121\. Test architecture

```text
tests/
├── unit/
│   ├── equipment/
│   ├── components/
│   ├── configurations/
│   ├── condition/
│   ├── meters/
│   ├── maintenance_plans/
│   ├── work_orders/
│   ├── inspections/
│   ├── failures/
│   ├── execution/
│   └── safety/
├── property/
│   ├── hierarchy_acyclicity.rs
│   ├── component_identity.rs
│   ├── meter_monotonicity.rs
│   ├── maintenance_due_determinism.rs
│   ├── work_order_lifecycle.rs
│   ├── resource_conservation.rs
│   ├── downtime_interval_union.rs
│   ├── idempotency.rs
│   └── release_invariants.rs
├── integration/
│   ├── assets/
│   ├── inventory/
│   ├── procurement/
│   ├── purchases/
│   ├── costing/
│   ├── accounting/
│   ├── transport/
│   ├── manufacturing/
│   └── projects/
├── concurrency/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── recovery/
├── security/
├── safety/
├── migration/
├── interoperability/
├── performance/
└── conformance/
```

Cross-domain tests shall use the approved Application or integrity-suite architecture rather than violate R5.

Nested test modules shall be explicitly registered with the Rust test harness.

### 122\. Benchmarks

```text
benches/
├── equipment_lookup.rs
├── component_hierarchy.rs
├── meter_ingestion.rs
├── condition_ingestion.rs
├── maintenance_due_assessment.rs
├── work_order_creation.rs
├── work_order_queries.rs
├── maintenance_scheduling.rs
├── failure_history.rs
├── concurrent_execution.rs
├── downtime_reconciliation.rs
└── large_equipment_population.rs
```

### 123\. Verification evidence

```text
verification/
├── requirements-matrix.md
├── invariants-matrix.md
├── ownership-matrix.md
├── safety-matrix.md
├── integration-matrix.md
├── security-matrix.md
├── failure-matrix.md
├── migration-matrix.md
├── performance-matrix.md
└── readiness-assessment.md

evidence/
├── test-results/
├── conformance/
├── benchmarks/
├── safety/
├── security/
├── recovery/
├── migration/
└── release/
```

All evidence shall be reproducible and associated with an exact repository commit.

### Part XXXVII — Mandatory Maintenance invariants

### 124\. Normative invariants

| ID      | Mandatory invariant                                                                |
| ------- | ---------------------------------------------------------------------------------- |
| MNT-001 | Every maintenance operation belongs to an authorised Book.                         |
| MNT-002 | Organisation isolation is enforced.                                                |
| MNT-003 | Maintainable object identities remain stable.                                      |
| MNT-004 | Financial asset records are not duplicated.                                        |
| MNT-005 | Component hierarchies cannot contain cycles.                                       |
| MNT-006 | Exclusive equipment positions cannot contain conflicting installed components.     |
| MNT-007 | Configuration revisions remain traceable.                                          |
| MNT-008 | Financial depreciation does not determine physical equipment condition.            |
| MNT-009 | Fully depreciated equipment may remain operational.                                |
| MNT-010 | Physical disposal remains distinct from financial depreciation.                    |
| MNT-011 | Measurements require valid units.                                                  |
| MNT-012 | Missing measurements do not silently become zero.                                  |
| MNT-013 | Missing condition evidence does not establish healthy equipment.                   |
| MNT-014 | Meter resets and replacements preserve historical exposure.                        |
| MNT-015 | Maintenance due calculations are reproducible.                                     |
| MNT-016 | Manufacturer and regulatory requirements remain traceable.                         |
| MNT-017 | Maintenance policies are versioned.                                                |
| MNT-018 | Maintenance plans preserve historical revisions.                                   |
| MNT-019 | Duplicate triggers cannot duplicate work orders.                                   |
| MNT-020 | Failure observations remain distinct from confirmed causes.                        |
| MNT-021 | Predictive estimates preserve uncertainty.                                         |
| MNT-022 | Predictions do not establish equipment safety.                                     |
| MNT-023 | Maintenance recommendations do not constitute approval.                            |
| MNT-024 | Work-order approvals bind to applicable revisions.                                 |
| MNT-025 | Invalid lifecycle transitions are rejected.                                        |
| MNT-026 | Technician competence requirements are enforced.                                   |
| MNT-027 | Required safety holds prevent unauthorised release.                                |
| MNT-028 | Emergency work cannot silently bypass mandatory safety controls.                   |
| MNT-029 | Deferrals require applicable authority.                                            |
| MNT-030 | Deferrals preserve original maintenance deadlines.                                 |
| MNT-031 | Expired permits cannot authorise new work.                                         |
| MNT-032 | Isolation status requires authoritative evidence.                                  |
| MNT-033 | Technical completion does not automatically authorise operation.                   |
| MNT-034 | Return to service requires applicable release evidence.                            |
| MNT-035 | Failed inspections remain traceable.                                               |
| MNT-036 | Failed tests cannot silently become successful tests.                              |
| MNT-037 | Component replacement preserves removed-component history.                         |
| MNT-038 | Replacement compatibility requires validated evidence.                             |
| MNT-039 | Inventory remains authoritative for stock quantities.                              |
| MNT-040 | Maintenance cannot duplicate spare part issues.                                    |
| MNT-041 | Procurement remains authoritative for sourcing and orders.                         |
| MNT-042 | Purchases remains authoritative for executed acquisitions.                         |
| MNT-043 | Costing remains authoritative for cost allocation.                                 |
| MNT-044 | Payroll remains authoritative for employee remuneration.                           |
| MNT-045 | Maintenance labour evidence cannot duplicate payroll expense.                      |
| MNT-046 | Contracts remains authoritative for service agreements.                            |
| MNT-047 | Assets remains authoritative for financial asset lifecycle.                        |
| MNT-048 | Accounting remains authoritative for financial recognition.                        |
| MNT-049 | Ledger Core remains the sole posting integrity authority.                          |
| MNT-050 | Maintenance does not independently post journal entries.                           |
| MNT-051 | Maintenance costs use exact monetary representations.                              |
| MNT-052 | Historical migration cannot duplicate financial postings.                          |
| MNT-053 | Overlapping downtime cannot be double-counted.                                     |
| MNT-054 | Availability remains distinct from utilisation.                                    |
| MNT-055 | Operational metric definitions preserve their measurement basis.                   |
| MNT-056 | Concurrent operations detect conflicting revisions.                                |
| MNT-057 | Duplicate operation requests are idempotent.                                       |
| MNT-058 | Unknown operation outcomes remain distinguishable.                                 |
| MNT-059 | Recovery cannot duplicate committed resource effects.                              |
| MNT-060 | Recovery cannot duplicate financial commitments.                                   |
| MNT-061 | Offline operations respect applicable authority.                                   |
| MNT-062 | Synchronisation cannot silently overwrite confirmed history.                       |
| MNT-063 | Federated participants retain independent authority.                               |
| MNT-064 | External evidence requires validation.                                             |
| MNT-065 | Confidential maintenance information requires authority.                           |
| MNT-066 | Projections remain reconstructable.                                                |
| MNT-067 | Queries cannot silently truncate authoritative history.                            |
| MNT-068 | Arbitrary universal business capacity ceilings are prohibited.                     |
| MNT-069 | Resource protection limits remain configurable.                                    |
| MNT-070 | Safety-critical restrictions cannot be removed through ordinary optimisation.      |
| MNT-071 | Failure in one organisation cannot automatically disable unrelated organisations.  |
| MNT-072 | Independent verification is supported.                                             |
| MNT-073 | Maintenance closure requires applicable reconciliation evidence.                   |
| MNT-074 | Maintenance does not duplicate sibling domain authorities.                         |
| MNT-075 | Software status changes cannot independently actuate hazardous physical equipment. |

### Part XXXVIII — Implementation roadmap

### 125\. Implementation sequence

| Stage | Deliverable                                          |
| ----- | ---------------------------------------------------- |
| 1     | Repository governance reconciliation                 |
| 2     | Assets and Maintenance ownership reconciliation      |
| 3     | Transport and Manufacturing ownership reconciliation |
| 4     | Normative Maintenance contract                       |
| 5     | Crate registration and foundations                   |
| 6     | Book-scoped operational context                      |
| 7     | Maintainable object identities                       |
| 8     | Equipment profiles                                   |
| 9     | Functional locations                                 |
| 10    | Component hierarchies                                |
| 11    | Configuration management                             |
| 12    | Maintenance policies                                 |
| 13    | Maintenance requests                                 |
| 14    | Maintenance work orders                              |
| 15    | Maintenance task library                             |
| 16    | Preventive maintenance                               |
| 17    | Corrective maintenance                               |
| 18    | Meter readings                                       |
| 19    | Maintenance plans                                    |
| 20    | Maintenance scheduling                               |
| 21    | Work execution                                       |
| 22    | Safety and approval prerequisites                    |
| 23    | Inspection management                                |
| 24    | Technical completion                                 |
| 25    | Return-to-service controls                           |
| 26    | Inventory integration                                |
| 27    | Costing integration                                  |
| 28    | Accounting integration                               |
| 29    | Financial and operational reconciliation             |
| 30    | Offline end-to-end vertical slice                    |
| 31    | Condition monitoring                                 |
| 32    | Defect management                                    |
| 33    | Failure management                                   |
| 34    | Downtime management                                  |
| 35    | Reliability metrics                                  |
| 36    | Availability metrics                                 |
| 37    | Maintainability metrics                              |
| 38    | Condition-based maintenance                          |
| 39    | Predictive maintenance                               |
| 40    | Risk-based maintenance                               |
| 41    | Autonomous maintenance                               |
| 42    | Proactive maintenance                                |
| 43    | Emergency and deferred maintenance                   |
| 44    | Opportunistic maintenance                            |
| 45    | Workforce and tool coordination                      |
| 46    | Spare parts and consumables                          |
| 47    | Contractor coordination                              |
| 48    | Warranty and service agreements                      |
| 49    | Procurement and Purchases integration                |
| 50    | Shutdowns and turnarounds                            |
| 51    | Overhauls and refurbishment                          |
| 52    | Component replacements                               |
| 53    | Technical modifications                              |
| 54    | Calibration and lubrication                          |
| 55    | Testing and quality                                  |
| 56    | Equipment preservation                               |
| 57    | Obsolescence management                              |
| 58    | Reliability engineering                              |
| 59    | Maintenance optimisation                             |
| 60    | Maintenance economics                                |
| 61    | Actuarial integration                                |
| 62    | Environmental integration                            |
| 63    | Industry-specific profiles                           |
| 64    | Maintenance intelligence                             |
| 65    | Synchronisation verification                         |
| 66    | Concurrency verification                             |
| 67    | Distributed operation                                |
| 68    | Federated operation                                  |
| 69    | Resilience and crash recovery                        |
| 70    | Migration and interoperability                       |
| 71    | User interface integration                           |
| 72    | Cross-backend conformance                            |
| 73    | Security and safety verification                     |
| 74    | Performance and scale verification                   |
| 75    | Independent readiness assessment                     |

Security, transactional correctness, recovery and safety prerequisites must be implemented from the first operational vertical slice, not postponed until the final stages.

### 126\. First end-to-end vertical slice

The first production-capable implementation should support an ordinary vehicle or equipment service.

1

Reference an existing asset or maintainable object

2

Record operating usage

3

Determine whether maintenance is due

4

Create and authorise a maintenance work order

5

Record actual servicing

6

Confirm spare parts consumed through Inventory

7

Confirm applicable maintenance costs through Costing

8

Verify technical completion and release requirements

9

Process applicable financial recognition through Accounting

10

Recover authoritative commitment receipts

11

Reconcile and update maintenance history

The same foundational implementation shall subsequently support industrial equipment, production lines, buildings, utilities and distributed fleets.

### Part XXXIX — D4 readiness requirements

### 127\. Proposed acceptance gates

### Maintenance readiness checklist

### 0/40

0% manually marked complete. This checklist does not execute repository verification.

Repository governance reconciled

Assets ownership boundaries reconciled

Transport ownership boundaries reconciled

Manufacturing ownership boundaries reconciled

Normative Maintenance contract approved

Safe Rust enforced

Book and organisation isolation verified

Maintainable object identity verified

Component hierarchy correctness verified

Configuration revision correctness verified

Measurement and meter correctness verified

Maintenance due calculations verified

Maintenance plan lifecycle verified

Work-order lifecycle verified

Duplicate work prevention verified

Condition and inspection correctness verified

Failure and defect history verified

Resource coordination verified

Inventory integration verified

Procurement and Purchases integration verified

Costing integration verified

Accounting integration verified

Ledger commitment references verified

Maintenance financial reconciliation verified

Safety prerequisites verified

Return-to-service controls verified

Reliability metrics verified

Actuarial model applicability verified

Offline authority verified

Synchronisation conflicts verified

Concurrency verified

Distributed failure isolation verified

Federated authority verified

Crash recovery verified

Security and privacy verified

Cross-backend conformance verified

Migration correctness verified

Performance and scalability evidence completed

Per-file engineering documentation completed

Independent D4 assessment approved

Copy checklist

Reset

### Part XL — Final architectural specification

### 128\. Required reconciliation with existing crates

| Existing component | Required treatment                                                                      |
| ------------------ | --------------------------------------------------------------------------------------- |
| Assets             | Separate financial status from operational condition and delegate maintenance execution |
| Transport          | Consume maintenance schedules, restrictions and release evidence                        |
| Manufacturing      | Consume equipment availability and coordinate maintenance windows                       |
| Projects           | Reference maintenance work packages during major overhauls                              |
| Inventory          | Provide authoritative spare part reservations, issues and returns                       |
| Procurement        | Process maintenance acquisition requirements                                            |
| Purchases          | Provide actual acquisition and contractor service evidence                              |
| Costing            | Provide maintenance cost objects and allocations                                        |
| Accounting         | Determine expense, capitalisation and other financial treatments                        |
| Automation         | Execute maintenance scheduling requirements                                             |
| Workflow           | Execute applicable maintenance approval processes                                       |
| Risk               | Provide authoritative risk assessment methodology                                       |
| Environmental      | Consume maintenance environmental evidence                                              |
| Intelligence       | Provide reusable intelligence infrastructure                                            |

The existing fixed asset status behaviour requires particular attention before Maintenance integration.

An accounting asset reaching its residual value must not automatically cause equipment withdrawal, cancellation of maintenance plans or removal from the operational equipment population.

### 129\. What must never be duplicated

Maintenance shall not contain another:

* Financial ledger or journal engine.

* Financial asset register.

* Inventory balance engine.

* Procurement system.

* Supplier or employee master database.

* Payroll engine.

* General-purpose costing engine.

* Statistical or actuarial calculation library.

* Transportation dispatch engine.

* Manufacturing execution engine.

* Project management engine.

* Workflow or automation engine.

* Database engine.

* Authentication or cryptographic engine.

* General-purpose distributed runtime.

### 130\. Final authority statement

Maintenance owns how maintainable objects are inspected, serviced, repaired, monitored, restored, technically verified and maintained throughout their operational lives.

Assets owns financial asset administration.

Maintenance owns operational equipment condition and maintenance execution.

Inventory owns spare parts and material movements.

Transport and Manufacturing own their respective operational activities.

Costing determines maintenance costs.

Accounting determines financial recognition.

Ledger Core preserves authoritative financial posting integrity.

### 131\. Repository verification status

| Verification activity                       | Status                       |
| ------------------------------------------- | ---------------------------- |
| Actual repository accessed                  | Completed                    |
| Commit pinned                               | Completed                    |
| All 339 domain directory entries inspected  | Completed                    |
| Maintenance directory existence checked     | Confirmed absent             |
| Relevant Assets source inspected            | Completed, partial source    |
| Relevant Costing source inspected           | Completed, partial source    |
| Relevant Automation source inspected        | Completed, partial source    |
| Five neighbouring domain designs inspected  | Completed, opening sections  |
| Dependency rules inspected                  | Relevant R5 section verified |
| Complete neighbouring design reconciliation | Pending                      |
| Complete workspace consumer audit           | Pending                      |
| Implementation                              | Not performed                |
| Compilation and conformance tests           | Not performed                |
| D4 certification                            | Not established              |
| Repository modification or pull request     | Not performed                |

The proposed independent Maintenance crate is architecturally justified because equipment condition, maintenance strategies, technical work orders, reliability engineering and return-to-service administration form a distinct operational responsibility.

However, the complete neighbouring design documents and existing consumers must still be audited before approving implementation. The directory structure, package name, interfaces and event definitions above are proposed additions, not existing repository features.

The intended result is one universal Maintenance and Reliability Management infrastructure capable of maintaining anything from a household solar installation to an international industrial network, with continuous financial integration, offline operation, concurrency, resilience, independent verification and no duplication of existing financial authorities.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 083 implementation handoff reconciliation.** Verified exact usage across meter epochs gates one due cycle; unqualified evidence is Unknown. See [operation contracts](../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Maintenance retains equipment/work order authority; completing service does not certify production yield or approved job costs. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** A work order closure, last maintenance date or inspection alone does not retire the asset or change carrying value. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md:1362](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md#L1362).

Observed source: Pinned master declares Maintenance work orders. Archived additions retain independent ordinary civilian work report, acceptance and administrative return-document references, and explicit exclusion of physical equipment control and facility procedures. Historical counts and tested-state statements are not current completion.

Required boundary: For ordinary office furniture service records, a proposed work order and completed-work note must be separate from external acceptance and any independent disposition or cost evidence. Preserve exact record revision and owner IDs; the reader must not prescribe servicing procedure, operate equipment, assess safety or qualify release.

**File-specific proposed acceptance (NotRun):** Fictional office desk service work order W has reported completed note C and no independently reviewed acceptance report. Read view shows completed report, review disposition unresolved and cost unknown; new revision W@2 does not alter W@1 history or change equipment state.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns proposed maintenance planning and completion authority.

## Does not own

This file does not own adjacent domain decisions or independent ledger commitment.

## Invariants

Revision 58 source observation at 2187ba166dcc (blob be11aae52cad4fb5b771a0a0b9f2e722ca803de5): Maintenance directory has design documents and no crate manifest at the pin.

Proposed qualified behavior: Proposed work order, service acceptance and physical condition remain separate from depreciation/asset status; no claim of deployed maintenance provider.

Revision 52 source observation at 2187ba166dcc (blob be11aae52cad4fb5b771a0a0b9f2e722ca803de5): Maintenance directory is design-only; assets and costing provide neighboring runtime.

Proposed readiness behavior: Do not infer readiness from a closed work order or financial retirement from device condition; bind validated release evidence.

Revision 22 source observation at 2187ba166dcc (blob be11aae52cad4fb5b771a0a0b9f2e722ca803de5): The pinned Maintenance directory is design-only; no Rust implementation is claimed here.

Proposed protected behavior: Use versioned meter generations and threshold occurrences to emit one candidate work order. A meter replacement uses verified prior reading and explicit reset offset. Distinguish operational close, fitness/readiness check and Accounting treatment. Parts issue requires Inventory evidence; labor requires approved time.

Keep existing compatibility data and distinguish actual observations from proposed effects.

## Integration

```text
verified scope, exact values and owner evidence
   ↓
asset, maintenance or accounting owner module
   ↓
authorized consumer
```

## Scalability

No semantic limit is imposed on eligible record counts or amount precision. Bound staged working sets and concurrent operations.

## Determinism

Use immutable source revisions and deterministic ordering.

## Resource safety

Use Safe Rust and native concurrency; release allocations and transaction resources on failure.

## Errors

Distinguish invalid, refused, conflict, incomplete and unknown.

## Serialization

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Protected representation: Freeze asset component, trigger and work identity, original meter observations, exact resources and close/inspection receipts.

Keep exact Money, scoped IDs and versioned receipt types.

## Testing

Proposed acceptance IDs ASR03, ASR04, ASR13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs OP07, OP08, OP09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs FA17, FA18, FA19 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Preserve existing compatibility tests; new readiness cases are NotRun.


---




#### Revision 80: Verifiable maintenance, component change and return-to-service records

**Status:** planned. The Maintenance directory at the pin contains design documents, not a compiled domain crate. MA80 acceptance cases are NotRun. This design records and qualifies evidence; it never controls equipment or supersedes facility procedure.

1. Identify Book, maintainable object, actual equipment and component configuration, task and operation using stable IDs, explicit unit and effective time, evidence digest and original source/authority revision. A late observation does not replace newer proof. A 998→3 reading means 5 only with a verified modulus of 1,000 and qualified interval evidence. Missing, disputed and measured zero remain separate. In migration, reject wrong asset/serial/Book links even when totals agree.
2. Commit complete request-to-order linkage and durable result together under expected-version check. Equivalent repeat returns original result; changed meaning conflicts. Inventory owns reservation, issue and return; Maintenance observes the original owner receipts. Costing owns charge aggregates. Accounting and ledger own actual financial effects. Store transactional intent and resulting owner references, keep pending on loss of reply, and query the original operation rather than recreating it. Do not promote physical installation, inventory issue and charge/posted evidence into one status.
3. Approval, inspection and independent acceptance tests are scoped to the exact work, object, configuration and current authority. Work completed does not imply eligible release. Failed testing preserves original evidence and starts an independent linked rework request. A component swap invalidates affected old proof. Where mandated, require separate applicable permit closure, authorized disposition of restrictions and verified unresolved-defect review. This application records readiness evidence, but installed equipment remains under its facility owner's controls.
4. Calculate physical downtime as the union of admitted overlapping unavailable intervals for the same object and basis, retaining cause overlaps; two two-hour intervals overlapping one hour represent three distinct hours unavailable. Use stable ordering, measured versus missing partitions, and privacy-scoped views. Qualify native concurrency and lost-reply paths in an isolated backend before enabling any writes for release. A projection cannot promote an uncertain owner effect.
## Ownership

This section owns the Rev120 crosswalk for the first Maintenance foundation/planning batch across 32 families.

## Does not own

Maintenance does not own physical equipment control, financial recognition, transactions, custody, or permission grants.

## Invariants

At `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` there are 1,135 checked planned Rust paths. This revision adds 332 path-local companions and one acceptance specification. Earlier master content and existing companions remain intact.

## Integration

```text
Maintenance design path inventory and verified adjacent sources
   ↓
Maintenance Rev120 implementation handoff
   ↓
Maintenance implementers and reviewers
```

## Scalability

No semantic limit is imposed on eligible Maintenance dimensions. Enforce explicit operational budgets and logical pagination.

## Determinism

Pin stable context, observation and policy editions before proposing or confirming work; reconcile original operation IDs on interruption.

## Resource safety

Require safe Rust and owner-qualified controls. No code, active configuration or workflow is shipped.

## Errors

Distinguish candidate, authorised, scheduled, executed, accepted and returned-to-service states.

## Serialization

Version new contracts without changing existing API, source or trusted owner evidence.

## Testing

See [MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md](MAINTENANCE-FOUNDATION-AND-PLANNING-ACCEPTANCE-120.md) for nine proposed unrun cases. Adjacent baseline tests do not exercise these future modules.

## Ownership

This section owns the Rev121 Maintenance extension across 34 execution, release and evidence families.

## Does not own

The design does not own equipment control, physical work procedures, legal or safety decisions, custody, or accounting.

## Invariants

At pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` this batch adds 348 planned Rust-path companions and one suite specification. Earlier master text and prior designs remain byte-preserved. 322 of 1,135 checked Maintenance Rust paths still lack a companion or source.

## Integration

```text
Maintenance planned paths and verified neighboring owner behavior
   ↓
Maintenance Rev121 execution and release designs
   ↓
Maintenance implementers
```

## Scalability

No semantic limit is imposed on valid Maintenance inputs. Apply operational work budgets without changing financial or equipment evidence meaning.

## Determinism

Use immutable historical evidence and authoritative stable IDs to recover lost replies without duplicate effects.

## Resource safety

Use safe Rust and independent governing evidence. No source, workflows or configuration are shipped.

## Errors

Do not treat unknown, unavailable, observed and owner-verified outcomes as interchangeable.

## Serialization

Preserve prior representations and version new fields, including exact units and evidence references.

## Testing

See [MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md](MAINTENANCE-EXECUTION-AND-RELEASE-ACCEPTANCE-121.md) for eight proposed unrun scenarios. Static and adjacent tests cannot qualify unimplemented Maintenance behavior.


## Ownership

This section owns the Rev122 completion of the Maintenance file-level design inventory, including analytics, sector profiles and authority integrations.

## Does not own

It does not own physical equipment operation, independent sector authorization, accounting, model implementation or changes to existing behavior.

## Invariants

Against pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, all 1,135 distinct planned Maintenance Rust paths in the checked trees have a companion or corresponding tracked source. Rev122 adds 322 planned-path companions and one acceptance specification; earlier contracts and baseline source remain unchanged.

## Integration

```text
planned Maintenance inventory and pinned neighboring owner behavior
   ↓
Rev122 qualified evidence and advisory contracts
   ↓
Maintenance implementers and acceptance reviewers
```

## Scalability

No semantic limit is imposed on valid Maintenance history; use resumable snapshots and governed per-call resource budgets.

## Determinism

Pin profile, calendar, model, observation and owner evidence editions. Retry an unknown operation by reconciliation using the same identity.

## Resource safety

Use safe Rust, read-only civilian equipment evidence, isolated tests and no active control integration.

## Errors

Never equate missing evidence with zero, estimates with actuals, or completion with authorized service release.

## Serialization

Version each new contract and preserve existing canonical representations, amounts, scope and source provenance.

## Testing

See [MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md](MAINTENANCE-ANALYTICS-AND-INTEGRATION-ACCEPTANCE-122.md) for ten proposed NotRun cases. Maintenance has no executable crate at this snapshot.

### Rev176: Maintenance file-level implementation readiness

The pinned map contains 1,467 Rust paths. This overlay adds 317 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](MAINTENANCE-ACCEPTANCE-176.md) documents the qualified boundary; new acceptance is NotRun. Existing source and prior designs stay unchanged.
