**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Cost Accounting, Cost Management and Economic Resource Costing Infrastructure

### COSTING-DESIGN.md

| Property                | Specification                                                        |
| ----------------------- | -------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                               |
| Crate directory         | rust/crates/domains/costing/                                         |
| Architecture layer      | Business domain                                                      |
| Implementation          | Safe Rust                                                            |
| Target design readiness | D4                                                                   |
| Design approach         | Expand the existing implementation                                   |
| Processing              | Continuous, transactional and historical                             |
| Deployment              | Offline-first, self-hosted, cloud, distributed and federated         |
| Scale                   | Individuals to multinational organisations and sovereign governments |
| Design status           | Proposed architectural expansion                                     |

### 1\. Actual repository verification

I accessed the actual Vimbai repository through the Mukandara Repository Manager.

The inspection is pinned to commit:

```text
4274bbe551c44df525cd612f89503071c75b678f
```

[View the existing Costing crate at this commit](https://github.com/Benwellonedge28/Vimbai/tree/4274bbe551c44df525cd612f89503071c75b678f/rust/crates/domains/costing).

### 1.1 Verified existing directory structure

```text
rust/crates/domains/costing/
├── Cargo.toml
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

| Existing file          | Size          |
| ---------------------- | ------------- |
| Cargo.toml             | 631 bytes     |
| lib.rs                 | 1,092 bytes   |
| absorption.rs          | 10,274 bytes  |
| basis_apportionment.rs | 13,602 bytes  |
| cost_calculations.rs   | 15,360 bytes  |
| cvp.rs                 | 26,722 bytes  |
| job_costing.rs         | 8,910 bytes   |
| overhead_absorption.rs | 17,662 bytes  |
| price_reduction.rs     | 17,317 bytes  |
| statement.rs           | 16,854 bytes  |
| Total                  | 128,424 bytes |

The Costing crate already exists and contains substantial implementation.

There is no `COSTING-DESIGN.md` in the inspected directory.

The existing crate shall be strengthened rather than introducing a separate Costing V2 implementation.

### 1.2 Verified package identity and dependencies

The existing Cargo package is:

```toml
[package]
name = "vimbai_service_costing"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
vimbai_cost_accounting = { path = "../../calculations/cost_accounting" }
serde_json = { workspace = true }
```

The existing package identity shall be retained.

The current `lib.rs` already enforces safe Rust:

```rust
#![forbid(unsafe_code)]

pub mod absorption;
pub mod basis_apportionment;
pub mod cost_calculations;
pub mod cvp;
pub mod job_costing;
pub mod overhead_absorption;
pub mod price_reduction;
pub mod statement;
```

### 1.3 Important discovery: existing Cost Accounting calculation crate

Vimbai already has a separate calculation crate at:

```text
rust/crates/calculations/cost_accounting/
```

[View the existing Cost Accounting calculation crate](https://github.com/Benwellonedge28/Vimbai/tree/4274bbe551c44df525cd612f89503071c75b678f/rust/crates/calculations/cost_accounting).

Its verified directory structure includes:

```text
calculations/cost_accounting/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── absorption.rs
    ├── activity_based.rs
    ├── actual_cost.rs
    ├── budgeted_cost.rs
    ├── cost_accounting_core.rs
    ├── cost_centre.rs
    ├── cost_of_capital.rs
    ├── equivalent_units.rs
    ├── job_costing.rs
    ├── labour_variance.rs
    ├── lifecycle.rs
    ├── limiting_factor.rs
    ├── make_or_buy.rs
    ├── margin_safety.rs
    ├── marginal.rs
    ├── material_variance.rs
    ├── order_acceptance.rs
    ├── overhead.rs
    ├── overhead_apportionment.rs
    ├── overhead_variance.rs
    ├── prime_cost.rs
    ├── standard_cost.rs
    ├── target_cost.rs
    ├── target_costing.rs
    ├── throughput.rs
    ├── total_production_cost.rs
    └── wire.rs
```

This discovery is fundamental to the design.

The Costing domain must not duplicate the mathematical implementations already belonging to `vimbai_cost_accounting`.

The intended separation is:

| Crate                        | Responsibility                                                                                                           |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| domains/costing              | Cost objects, cost records, methodologies, allocations, costing operations, lifecycle, evidence and management decisions |
| calculations/cost_accounting | Pure reusable costing calculations                                                                                       |
| domains/accounting           | Financial recognition, accounting policies and financial statements                                                      |
| kernel/ledger-core           | Authoritative financial recording invariants                                                                             |
| common                       | Exact monetary arithmetic and shared foundations                                                                         |

The existing Job Costing module already follows this separation by re-exporting the `settle` function and `JobSettlement` type from the calculation crate.

This approach shall be extended throughout the Costing domain.

### 1.4 Verified strengths and weaknesses

| Existing source        | Verified behaviour                                         | Required architectural treatment                                |
| ---------------------- | ---------------------------------------------------------- | --------------------------------------------------------------- |
| absorption.rs          | Product costs stored within Book scope                     | Preserve Book isolation                                         |
| absorption.rs          | Retrieves only 500 records before filtering                | Complete paginated queries                                      |
| absorption.rs          | Latest cost selected by store ordering                     | Explicit effective-date and version selection                   |
| basis_apportionment.rs | Uses Money::allocate for exact allocation                  | Preserve conservation of cost                                   |
| basis_apportionment.rs | Allocation precision fixed at six places                   | Reconcile with authoritative monetary precision policy          |
| cost_calculations.rs   | Uses exact Money rather than f64                           | Preserve exact monetary arithmetic                              |
| cost_calculations.rs   | Product and process costing share one record model         | Introduce explicit cost-object identities and types             |
| cvp.rs                 | Impossible break-even values represented as null           | Introduce typed feasibility results                             |
| cvp.rs                 | Ratios represented using Money                             | Introduce dimensionally correct ratios                          |
| job_costing.rs         | Reuses calculation-crate settlement                        | Preserve single mathematical implementation                     |
| job_costing.rs         | Fixed 500-job retrieval                                    | Complete scoped pagination                                      |
| overhead_absorption.rs | Zero absorption base represented as zero rate              | Distinguish undefined rates from genuine zero rates             |
| price_reduction.rs     | Non-positive contribution produces rejection               | Support contextual decision criteria and explicit infeasibility |
| statement.rs           | Repeated expense additions append duplicate sections       | Idempotent statement generation                                 |
| statement.rs           | Missing amounts can default to zero                        | Distinguish missing evidence from genuine zero amounts          |
| statement.rs           | Closing stock can exceed available stock without rejection | Reconcile with authoritative inventory evidence                 |

These findings come from the inspected source portions and their documented behaviours.

### 1.5 Additional findings from the calculation crate

Inspection of the existing calculation modules revealed further architectural issues that must be addressed jointly with Costing.

| Source                | Finding                                                                           |
| --------------------- | --------------------------------------------------------------------------------- |
| activity_based.rs     | Monetary amounts and rates use f64                                                |
| activity_based.rs     | Zero driver volume produces a zero rate                                           |
| activity_based.rs     | The documented unit_costs output sums raw driver volumes rather than priced costs |
| target_cost.rs        | Uses Money but still accepts potentially lossy floating-point inputs              |
| target_costing.rs     | Contains another target-costing implementation using f64                          |
| target_costing.rs     | Hardcodes 30% as the maximum feasible cost reduction                              |
| job_costing.rs        | Settlement uses exact Money but converts margin to f64                            |
| job_costing.rs        | Zero contract value produces a zero margin instead of an undefined margin         |
| Domain job_costing.rs | Calculates an unweighted average of job margins                                   |

These findings establish that production readiness requires reconciliation between the existing Costing domain and Cost Accounting calculation crate.

The domain shall not compensate for defective mathematical implementations by introducing competing calculations.

### 2\. Institutional purpose

Vimbai Costing shall become universal infrastructure for identifying, accumulating, attributing, allocating, analysing, forecasting, controlling and managing the economic cost of resources, activities, products, services, projects, contracts and organisational operations.

It shall support:

* Personal and household cost management.

* Agricultural costing.

* Manufacturing costing.

* Commercial and retail costing.

* Service costing.

* Construction and infrastructure costing.

* Healthcare costing.

* Education costing.

* Mining and extractive costing.

* Energy and utility costing.

* Government programme costing.

* Environmental and sustainability costing.

* Financial institution costing.

* Insurance administration costing.

* Software and computing resource costing.

* International and multinational operations.

Costing shall operate continuously rather than being restricted to monthly or annual accounting periods.

A user shall be able to determine the cost of an activity, product, service or operation at any supported historical or current point in time.

### 3\. Fundamental domain boundaries

| Component                    | Authoritative responsibility                                |
| ---------------------------- | ----------------------------------------------------------- |
| Costing                      | Cost attribution, accumulation, allocation and management   |
| Cost Accounting calculations | Pure costing mathematics                                    |
| Accounting                   | Financial recognition, measurement and financial statements |
| Ledger Core                  | Double-entry, integrity and reversal validation             |
| Inventory                    | Physical stock movements and balances                       |
| Assets                       | Asset administration                                        |
| Payroll                      | Employee compensation and entitlements                      |
| Budgeting                    | Financial plans and expenditure authorisation               |
| Procurement                  | Purchasing operations                                       |
| Treasury                     | Funding and liquidity                                       |
| Valuation                    | Measurement methodologies                                   |
| Financial Math               | General financial mathematics                               |
| Statistics                   | Statistical methods                                         |
| Actuarial                    | Actuarial calculations                                      |
| Environmental                | Environmental measurements                                  |
| Risk                         | Risk assessment                                             |
| Compliance                   | Applicable obligations                                      |
| Audit                        | Independent examination                                     |
| Intelligence                 | Cross-domain recommendations                                |

Costing shall answer:

> What resources were consumed, what did they cost, why were those costs incurred, and which activities or economic objects should bear them?

It shall not maintain a competing general ledger.

### 4\. Comprehensive expanded directory structure

### 4.1 Crate root

```text
rust/crates/domains/costing/
├── Cargo.toml
├── README.md
├── COSTING-DESIGN.md
├── CHANGELOG.md
├── SECURITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── CONFORMANCE.md
├── src/
├── contracts/
├── schemas/
├── data/
├── docs/
├── examples/
├── tests/
└── benches/
```

### 4.2 Main source architecture

```text
src/
├── lib.rs
├── error.rs
├── foundation/
├── context/
├── configuration/
├── cost_objects/
├── cost_elements/
├── cost_classification/
├── cost_centres/
├── responsibility_centres/
├── cost_pools/
├── cost_drivers/
├── cost_behaviour/
├── cost_sources/
├── cost_capture/
├── cost_accumulation/
├── cost_attribution/
├── allocation/
├── basis_apportionment/
├── overhead_absorption/
├── absorption/
├── marginal/
├── activity_based/
├── time_driven_abc/
├── job_costing/
├── process_costing/
├── product_costing/
├── service_costing/
├── batch_costing/
├── contract_costing/
├── project_costing/
├── operation_costing/
├── unit_costing/
├── standard_costing/
├── actual_costing/
├── normal_costing/
├── budgeted_costing/
├── estimated_costing/
├── target_costing/
├── lifecycle_costing/
├── throughput_costing/
├── lean_costing/
├── joint_costing/
├── hybrid_costing/
├── resource_consumption/
├── capacity_costing/
├── material_costing/
├── labour_costing/
├── equipment_costing/
├── energy_costing/
├── logistics_costing/
├── inventory_costing/
├── production_costing/
├── work_in_progress/
├── equivalent_units/
├── quality_costing/
├── waste_costing/
├── environmental_costing/
├── social_costing/
├── opportunity_costing/
├── relevant_costing/
├── incremental_costing/
├── differential_costing/
├── transfer_costing/
├── intercompany_costing/
├── cost_of_capital/
├── cost_calculations/
├── variance/
├── cvp/
├── price_reduction/
├── pricing_analysis/
├── profitability/
├── decision_support/
├── optimisation/
├── forecasting/
├── scenarios/
├── cost_control/
├── cost_reduction/
├── cost_benchmarking/
├── cost_planning/
├── cost_reconciliation/
├── statement/
├── reporting/
├── monitoring/
├── industry/
├── public_sector/
├── household/
├── international/
├── integration/
├── economic_events/
├── evidence/
├── history/
├── provenance/
├── validation/
├── persistence/
├── concurrency/
├── idempotency/
├── recovery/
├── resources/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── interoperability/
├── imports/
├── exports/
├── migration/
├── compatibility/
└── diagnostics/
```

The expanded directories are proposed architecture, not claims about files already existing in the repository.

### 5\. Foundation

```text
src/foundation/
├── mod.rs
├── cost_id.rs
├── cost_object_id.rs
├── cost_element_id.rs
├── cost_centre_id.rs
├── cost_pool_id.rs
├── cost_driver_id.rs
├── allocation_id.rs
├── cost_run_id.rs
├── cost_model_id.rs
├── cost_snapshot_id.rs
├── cost_policy_id.rs
├── cost_scope.rs
├── cost_revision.rs
├── cost_status.rs
├── cost_basis.rs
├── effective_time.rs
├── invariants.rs
└── extensions.rs
```

Shared identity generation, Money, Currency, Units and Calendar primitives shall be reused.

No independent monetary arithmetic implementation shall be introduced.

### 6\. Context and configuration

```text
src/context/
├── mod.rs
├── costing_context.rs
├── book_context.rs
├── organisation_context.rs
├── operational_context.rs
├── production_context.rs
├── currency_context.rs
├── measurement_context.rs
├── reporting_context.rs
├── methodology_context.rs
└── execution_context.rs

src/configuration/
├── mod.rs
├── costing_configuration.rs
├── methodology_configuration.rs
├── allocation_configuration.rs
├── precision_configuration.rs
├── capacity_configuration.rs
├── variance_configuration.rs
├── materiality_configuration.rs
├── reporting_configuration.rs
├── resource_configuration.rs
├── configuration_validation.rs
└── configuration_revision.rs
```

No universal cost threshold, allocation percentage, production capacity, overhead rate, reporting period or feasibility limit shall be hardcoded.

Configuration shall be versioned, authorised and historically reproducible.

### 7\. Universal cost objects

A cost object represents anything for which a cost needs to be determined.

```text
src/cost_objects/
├── mod.rs
├── cost_object.rs
├── cost_object_definition.rs
├── cost_object_registry.rs
├── cost_object_relationship.rs
├── cost_object_hierarchy.rs
├── cost_object_scope.rs
├── cost_object_lifecycle.rs
│
├── categories/
│   ├── mod.rs
│   ├── product_reference.rs
│   ├── service_reference.rs
│   ├── job_reference.rs
│   ├── project_reference.rs
│   ├── contract_reference.rs
│   ├── process_reference.rs
│   ├── activity_reference.rs
│   ├── customer_reference.rs
│   ├── supplier_reference.rs
│   ├── department_reference.rs
│   ├── facility_reference.rs
│   ├── programme_reference.rs
│   ├── resource_reference.rs
│   └── custom_cost_object.rs
│
└── queries/
    ├── mod.rs
    ├── cost_object_query.rs
    ├── cost_object_search.rs
    └── cost_object_history.rs
```

Cost objects shall reference authoritative operational identities rather than creating duplicate products, customers, assets or contracts.

### 8\. Cost elements

```text
src/cost_elements/
├── mod.rs
├── cost_element.rs
├── cost_element_definition.rs
├── cost_element_registry.rs
├── cost_element_relationship.rs
├── cost_element_mapping.rs
│
├── categories/
│   ├── mod.rs
│   ├── material_element.rs
│   ├── labour_element.rs
│   ├── expense_element.rs
│   ├── overhead_element.rs
│   ├── energy_element.rs
│   ├── depreciation_element.rs
│   ├── financing_element.rs
│   ├── environmental_element.rs
│   ├── subcontracting_element.rs
│   └── custom_element.rs
│
└── validation/
    ├── mod.rs
    ├── element_validation.rs
    └── element_mapping_validation.rs
```

The classification system shall support unlimited registered cost elements within available resources.

### 9\. Cost classification

```text
src/cost_classification/
├── mod.rs
├── cost_classification.rs
├── classification_profile.rs
├── classification_mapping.rs
│
├── traceability/
│   ├── mod.rs
│   ├── direct_cost.rs
│   └── indirect_cost.rs
│
├── behaviour/
│   ├── mod.rs
│   ├── fixed_cost.rs
│   ├── variable_cost.rs
│   ├── mixed_cost.rs
│   └── step_cost.rs
│
├── function/
│   ├── mod.rs
│   ├── production_cost.rs
│   ├── administration_cost.rs
│   ├── distribution_cost.rs
│   ├── selling_cost.rs
│   └── research_cost.rs
│
├── decision/
│   ├── mod.rs
│   ├── relevant_cost.rs
│   ├── sunk_cost.rs
│   ├── opportunity_cost.rs
│   ├── avoidable_cost.rs
│   ├── unavoidable_cost.rs
│   └── differential_cost.rs
│
└── responsibility/
    ├── mod.rs
    ├── controllable_cost.rs
    └── uncontrollable_cost.rs
```

A cost may possess multiple classifications simultaneously.

For example, electricity can be indirect, variable, production-related and controllable within a particular decision horizon.

Common Classification shall own shared classification infrastructure.

### 10\. Cost centres and responsibility centres

```text
src/cost_centres/
├── mod.rs
├── cost_centre.rs
├── cost_centre_registry.rs
├── cost_centre_hierarchy.rs
├── cost_centre_relationship.rs
├── production_centre.rs
├── service_centre.rs
├── support_centre.rs
├── administrative_centre.rs
├── virtual_cost_centre.rs
├── cost_centre_assignment.rs
├── cost_centre_transfer.rs
└── cost_centre_history.rs

src/responsibility_centres/
├── mod.rs
├── responsibility_centre.rs
├── responsibility_assignment.rs
├── cost_responsibility.rs
├── revenue_centre_reference.rs
├── profit_centre_reference.rs
├── investment_centre_reference.rs
├── controllability_profile.rs
└── responsibility_history.rs
```

Organisational hierarchy and personnel authority shall remain with their authoritative domains.

Costing shall maintain costing-specific assignments and relationships.

### 11\. Cost pools

```text
src/cost_pools/
├── mod.rs
├── cost_pool.rs
├── cost_pool_definition.rs
├── cost_pool_registry.rs
├── cost_pool_membership.rs
├── cost_pool_accumulation.rs
├── cost_pool_balance.rs
├── cost_pool_driver_assignment.rs
├── cost_pool_allocation.rs
├── cost_pool_reconciliation.rs
├── unallocated_cost_pool.rs
└── cost_pool_history.rs
```

Every cost pool shall preserve the relationship between its originating costs and resulting allocations.

A cost shall not be allocated twice unintentionally.

### 12\. Cost drivers

```text
src/cost_drivers/
├── mod.rs
├── cost_driver.rs
├── cost_driver_definition.rs
├── cost_driver_registry.rs
├── cost_driver_measurement.rs
├── cost_driver_rate.rs
├── cost_driver_relationship.rs
├── cost_driver_evidence.rs
│
├── categories/
│   ├── mod.rs
│   ├── labour_hours.rs
│   ├── machine_hours.rs
│   ├── production_quantity.rs
│   ├── floor_area.rs
│   ├── energy_consumption.rs
│   ├── transaction_count.rs
│   ├── material_consumption.rs
│   ├── transport_distance.rs
│   ├── storage_volume.rs
│   ├── computing_consumption.rs
│   └── custom_driver.rs
│
└── validation/
    ├── mod.rs
    ├── driver_dimension_validation.rs
    ├── driver_completeness.rs
    └── driver_reconciliation.rs
```

Common Units shall provide dimensional consistency.

For example:

* USD per machine-hour.

* ZWG per kilogram.

* EUR per kilometre.

* GBP per gigabyte-month.

A monetary amount, physical quantity and dimensionless ratio shall not be treated as interchangeable values.

### 13\. Cost behaviour

```text
src/cost_behaviour/
├── mod.rs
├── cost_behaviour_model.rs
├── relevant_range.rs
├── fixed_cost_profile.rs
├── variable_cost_profile.rs
├── mixed_cost_profile.rs
├── step_cost_profile.rs
├── nonlinear_cost_profile.rs
├── capacity_dependent_cost.rs
├── seasonal_cost_profile.rs
├── cost_behaviour_estimation.rs
├── model_assumptions.rs
└── model_validation.rs
```

Statistical estimation shall reuse Common Statistics.

The high-low method, regression and other mathematical methods shall not be independently reimplemented in this domain.

### 14\. Cost sources and capture

```text
src/cost_sources/
├── mod.rs
├── cost_source.rs
├── ledger_source_reference.rs
├── inventory_source_reference.rs
├── procurement_source_reference.rs
├── payroll_source_reference.rs
├── asset_source_reference.rs
├── utility_source_reference.rs
├── contract_source_reference.rs
├── manual_source_reference.rs
└── estimated_source_reference.rs

src/cost_capture/
├── mod.rs
├── cost_capture_request.rs
├── cost_capture_result.rs
├── direct_cost_capture.rs
├── indirect_cost_capture.rs
├── resource_consumption_capture.rs
├── estimated_cost_capture.rs
├── accrued_cost_reference.rs
├── source_event_capture.rs
├── duplicate_cost_detection.rs
├── cost_capture_validation.rs
└── cost_capture_receipt.rs
```

A cost source shall distinguish actual recorded expenditure, resource consumption, estimated expenditure and non-financial economic costs.

The same invoice or payroll event shall not generate duplicate costs through multiple integrations.

### 15\. Cost accumulation and attribution

```text
src/cost_accumulation/
├── mod.rs
├── cost_accumulation.rs
├── accumulation_scope.rs
├── accumulation_period.rs
├── accumulation_rule.rs
├── incremental_accumulation.rs
├── cumulative_cost.rs
├── cost_rollup.rs
├── accumulation_snapshot.rs
└── accumulation_reconciliation.rs

src/cost_attribution/
├── mod.rs
├── cost_attribution.rs
├── direct_attribution.rs
├── causal_attribution.rs
├── resource_attribution.rs
├── activity_attribution.rs
├── shared_cost_attribution.rs
├── attribution_rule.rs
├── attribution_evidence.rs
└── attribution_validation.rs
```

Directly attributable costs shall not be unnecessarily allocated through arbitrary overhead methods.

### 16\. Universal allocation infrastructure

```text
src/allocation/
├── mod.rs
├── allocation_request.rs
├── allocation_result.rs
├── allocation_policy.rs
├── allocation_basis.rs
├── allocation_scope.rs
├── allocation_run.rs
├── allocation_line.rs
├── allocation_trace.rs
│
├── methods/
│   ├── mod.rs
│   ├── proportional_allocation.rs
│   ├── weighted_allocation.rs
│   ├── direct_allocation.rs
│   ├── step_down_allocation.rs
│   ├── reciprocal_allocation.rs
│   ├── activity_allocation.rs
│   ├── multi_stage_allocation.rs
│   └── custom_allocation_reference.rs
│
├── graph/
│   ├── mod.rs
│   ├── allocation_node.rs
│   ├── allocation_edge.rs
│   ├── allocation_dependency.rs
│   ├── allocation_cycle_detection.rs
│   ├── allocation_order.rs
│   └── reciprocal_solution_reference.rs
│
└── reconciliation/
    ├── mod.rs
    ├── allocation_conservation.rs
    ├── allocation_residual.rs
    ├── unallocated_cost.rs
    ├── rounding_residual.rs
    └── allocation_reconciliation.rs
```

The calculation crate shall execute allocation mathematics using authoritative Money primitives.

### 16.1 Conservation of cost

For an allocation of total cost :

C=\\sum_{i=1}^{n}A_i+U

Where:

* is an allocated amount.

* is the explicitly unallocated amount.

If all costs can be validly allocated, .

No monetary value shall disappear because of rounding.

### Illustrative allocation

Total shared overhead

### $12,000

Production

50%

$6,000

Packaging

30%

$3,600

Distribution

20%

$2,400

Total allocated$12,000

Unallocated$0

### 17\. Basis apportionment

Expand the existing `basis_apportionment.rs`.

```text
src/basis_apportionment/
├── mod.rs
├── apportionment_rule.rs
├── apportionment_basis.rs
├── apportionment_request.rs
├── apportionment_result.rs
├── apportionment_registry.rs
├── apportionment_execution.rs
├── apportionment_revision.rs
├── apportionment_evidence.rs
│
├── bases/
│   ├── mod.rs
│   ├── floor_area_basis.rs
│   ├── volume_basis.rs
│   ├── asset_value_basis.rs
│   ├── replacement_value_basis.rs
│   ├── headcount_basis.rs
│   ├── requisition_basis.rs
│   ├── consumption_basis.rs
│   └── custom_basis.rs
│
└── validation/
    ├── mod.rs
    ├── basis_validation.rs
    ├── zero_basis_resolution.rs
    └── apportionment_reconciliation.rs
```

The existing exact allocation behaviour shall be preserved.

A zero total allocation basis shall produce an explicit unresolved allocation rather than inventing a distribution.

### 18\. Overhead absorption

Expand the existing `overhead_absorption.rs`.

```text
src/overhead_absorption/
├── mod.rs
├── overhead_pool.rs
├── absorption_rate.rs
├── absorption_base.rs
├── absorption_policy.rs
├── absorption_rate_registry.rs
├── absorption_rate_revision.rs
├── absorbed_overhead.rs
├── unabsorbed_overhead.rs
│
├── rates/
│   ├── mod.rs
│   ├── labour_hours_rate.rs
│   ├── machine_hours_rate.rs
│   ├── labour_cost_rate.rs
│   ├── material_cost_rate.rs
│   ├── production_unit_rate.rs
│   └── custom_rate.rs
│
└── reconciliation/
    ├── mod.rs
    ├── over_absorption.rs
    ├── under_absorption.rs
    ├── idle_capacity_cost.rs
    ├── absorption_variance.rs
    └── overhead_reconciliation.rs
```

The existing calculation crate already provides overhead absorption mathematics.

Costing shall manage rates, policies, effective dates, execution records and reconciliation.

### 19\. Absorption costing

Expand the existing `absorption.rs`.

```text
src/absorption/
├── mod.rs
├── absorption_costing_policy.rs
├── absorption_costing_request.rs
├── absorption_costing_result.rs
├── product_cost_record.rs
├── product_cost_registry.rs
├── fixed_production_overhead.rs
├── variable_production_overhead.rs
├── normal_capacity_reference.rs
├── absorption_cost_snapshot.rs
├── inventory_cost_candidate.rs
├── absorption_reconciliation.rs
└── historical_product_cost.rs
```

Accounting shall determine which costs qualify for inventory recognition.

Costing shall calculate and provide the relevant cost evidence.

Abnormal waste, inappropriate overheads and idle capacity shall not automatically be capitalised.

### 20\. Marginal costing

```text
src/marginal/
├── mod.rs
├── marginal_costing_policy.rs
├── marginal_costing_request.rs
├── marginal_costing_result.rs
├── variable_cost_profile.rs
├── contribution_record.rs
├── contribution_analysis.rs
├── marginal_income_dataset.rs
├── marginal_cost_snapshot.rs
└── absorption_marginal_reconciliation.rs
```

Marginal costing shall support internal decisions without automatically changing external financial reporting policies.

### 21\. Activity-based costing

```text
src/activity_based/
├── mod.rs
├── abc_model.rs
├── activity_registry.rs
├── activity_cost_pool.rs
├── activity_driver_assignment.rs
├── resource_activity_assignment.rs
├── activity_cost_object_assignment.rs
├── activity_rate_record.rs
├── abc_execution.rs
├── abc_result.rs
│
├── hierarchy/
│   ├── mod.rs
│   ├── unit_level_activity.rs
│   ├── batch_level_activity.rs
│   ├── product_level_activity.rs
│   ├── customer_level_activity.rs
│   ├── facility_level_activity.rs
│   └── custom_activity_level.rs
│
└── reconciliation/
    ├── mod.rs
    ├── resource_cost_reconciliation.rs
    ├── activity_cost_reconciliation.rs
    └── abc_allocation_reconciliation.rs
```

The existing `calculations/cost_accounting/src/activity_based.rs` shall be strengthened rather than duplicated.

Its raw-driver-volume `unit_costs` behaviour shall be corrected through a versioned compatibility migration.

### 22\. Time-driven activity-based costing

```text
src/time_driven_abc/
├── mod.rs
├── tdabc_model.rs
├── resource_group.rs
├── practical_capacity_reference.rs
├── capacity_cost_rate.rs
├── time_equation.rs
├── time_equation_version.rs
├── activity_duration.rs
├── unused_capacity_cost.rs
├── tdabc_execution.rs
├── tdabc_result.rs
└── tdabc_reconciliation.rs
```

Time equations shall support activities with varying complexity rather than requiring one fixed duration for every transaction.

### 23\. Job costing

Expand the existing `job_costing.rs`.

```text
src/job_costing/
├── mod.rs
├── job_cost_object.rs
├── job_cost_register.rs
├── job_cost_sheet.rs
├── job_cost_entry.rs
├── job_cost_assignment.rs
├── job_cost_accumulation.rs
├── job_cost_estimate.rs
├── job_cost_revision.rs
├── job_cost_snapshot.rs
│
├── components/
│   ├── mod.rs
│   ├── job_material_cost.rs
│   ├── job_labour_cost.rs
│   ├── job_overhead_cost.rs
│   ├── job_subcontracting_cost.rs
│   └── job_other_cost.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── job_cost_opening.rs
│   ├── job_cost_execution.rs
│   ├── job_cost_completion.rs
│   ├── job_cost_settlement.rs
│   ├── job_cost_reopening.rs
│   └── job_cost_closure.rs
│
└── analysis/
    ├── mod.rs
    ├── job_profitability.rs
    ├── job_cost_variance.rs
    ├── job_completion_forecast.rs
    └── job_cost_reconciliation.rs
```

Contract value minus accumulated cost is not necessarily recognised accounting profit.

Vimbai shall distinguish expected contract margin, earned revenue, recognised profit and forecast completion margin.

### 24\. Process costing

```text
src/process_costing/
├── mod.rs
├── process_cost_object.rs
├── process_cost_model.rs
├── process_cost_sheet.rs
├── process_stage.rs
├── process_stage_relationship.rs
├── process_cost_accumulation.rs
├── transferred_in_cost.rs
├── transferred_out_cost.rs
│
├── methods/
│   ├── mod.rs
│   ├── weighted_average_policy.rs
│   ├── fifo_policy.rs
│   ├── standard_process_policy.rs
│   └── custom_process_policy.rs
│
├── losses/
│   ├── mod.rs
│   ├── normal_process_loss.rs
│   ├── abnormal_process_loss.rs
│   ├── abnormal_process_gain.rs
│   ├── scrap_recovery_reference.rs
│   └── process_loss_reconciliation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── physical_flow_reconciliation.rs
    ├── equivalent_units_reference.rs
    ├── process_cost_reconciliation.rs
    └── interprocess_reconciliation.rs
```

Process costing shall support continuous and multi-stage production.

### 25\. Product costing

```text
src/product_costing/
├── mod.rs
├── product_cost_object.rs
├── product_cost_model.rs
├── product_cost_sheet.rs
├── bill_of_materials_reference.rs
├── production_routing_reference.rs
├── product_material_cost.rs
├── product_conversion_cost.rs
├── product_overhead_cost.rs
├── product_unit_cost.rs
├── product_cost_revision.rs
├── product_cost_comparison.rs
├── product_cost_snapshot.rs
└── product_cost_reconciliation.rs
```

Manufacturing and Inventory shall own bills of materials, production orders and physical stock records.

Costing shall consume those authoritative records.

### 26\. Service costing

```text
src/service_costing/
├── mod.rs
├── service_cost_object.rs
├── service_cost_model.rs
├── service_cost_sheet.rs
├── service_resource_usage.rs
├── service_delivery_cost.rs
├── service_capacity_cost.rs
├── service_unit_cost.rs
├── customer_service_cost.rs
├── service_contract_cost.rs
├── service_profitability.rs
└── service_cost_reconciliation.rs
```

Services shall support composite cost units, including passenger-kilometres, patient-days, tonne-kilometres and computing-resource consumption.

### 27\. Batch, contract and project costing

```text
src/batch_costing/
├── mod.rs
├── batch_cost_object.rs
├── batch_cost_sheet.rs
├── batch_setup_cost.rs
├── batch_production_cost.rs
├── batch_unit_cost.rs
├── batch_size_analysis.rs
└── batch_cost_reconciliation.rs

src/contract_costing/
├── mod.rs
├── contract_cost_object.rs
├── contract_cost_sheet.rs
├── contract_cost_accumulation.rs
├── contract_variation_reference.rs
├── contract_completion_estimate.rs
├── cost_to_complete.rs
├── expected_contract_margin.rs
├── contract_loss_signal.rs
└── contract_cost_reconciliation.rs

src/project_costing/
├── mod.rs
├── project_cost_object.rs
├── project_cost_structure.rs
├── work_package_cost.rs
├── milestone_cost.rs
├── project_actual_cost.rs
├── project_estimated_cost.rs
├── project_completion_cost.rs
├── earned_value_reference.rs
└── project_cost_reconciliation.rs
```

Project management and Contracts shall retain ownership of project schedules and contractual terms.

### 28\. Operation and unit costing

```text
src/operation_costing/
├── mod.rs
├── operation_cost_object.rs
├── operation_cost_model.rs
├── operation_resource_usage.rs
├── operation_conversion_cost.rs
├── operation_unit_cost.rs
└── operation_cost_reconciliation.rs

src/unit_costing/
├── mod.rs
├── cost_unit.rs
├── cost_unit_definition.rs
├── composite_cost_unit.rs
├── unit_cost_request.rs
├── unit_cost_result.rs
├── unit_cost_comparison.rs
├── unit_cost_snapshot.rs
└── unit_cost_validation.rs
```

A unit cost shall always preserve its denominator, measurement unit, currency, effective date and costing methodology.

### 29\. Standard costing

```text
src/standard_costing/
├── mod.rs
├── cost_standard.rs
├── standard_cost_registry.rs
├── standard_cost_sheet.rs
├── standard_cost_version.rs
├── standard_cost_effective_period.rs
│
├── components/
│   ├── mod.rs
│   ├── standard_material_quantity.rs
│   ├── standard_material_price.rs
│   ├── standard_labour_hours.rs
│   ├── standard_labour_rate.rs
│   ├── standard_overhead_rate.rs
│   └── standard_yield.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── standard_proposal.rs
│   ├── standard_review.rs
│   ├── standard_approval.rs
│   ├── standard_activation.rs
│   └── standard_supersession.rs
│
└── analysis/
    ├── mod.rs
    ├── standard_actual_comparison.rs
    ├── standard_cost_variance_reference.rs
    └── standard_cost_reconciliation.rs
```

Revising a cost standard shall not silently rewrite historical variances.

### 30\. Actual, normal, budgeted and estimated costing

```text
src/actual_costing/
├── mod.rs
├── actual_cost_record.rs
├── actual_resource_consumption.rs
├── actual_cost_accumulation.rs
├── actual_cost_snapshot.rs
└── actual_cost_reconciliation.rs

src/normal_costing/
├── mod.rs
├── normal_costing_policy.rs
├── actual_direct_cost.rs
├── predetermined_overhead_reference.rs
├── normal_cost_record.rs
└── normal_cost_reconciliation.rs

src/budgeted_costing/
├── mod.rs
├── budget_reference.rs
├── budgeted_cost_profile.rs
├── budgeted_cost_assignment.rs
├── flexible_budget_reference.rs
├── budgeted_actual_comparison.rs
└── budgeted_cost_reconciliation.rs

src/estimated_costing/
├── mod.rs
├── cost_estimate.rs
├── estimate_methodology.rs
├── estimate_assumption.rs
├── estimate_uncertainty.rs
├── estimate_revision.rs
├── estimate_approval.rs
└── estimate_actual_comparison.rs
```

Budgeting shall remain authoritative for approved budgets.

Costing shall not create a competing budget system.

### 31\. Target costing

```text
src/target_costing/
├── mod.rs
├── target_cost_model.rs
├── target_selling_price_reference.rs
├── desired_margin.rs
├── allowable_cost.rs
├── current_cost_reference.rs
├── cost_gap.rs
├── component_cost_target.rs
├── cost_reduction_requirement.rs
├── feasibility_assessment.rs
├── target_cost_revision.rs
└── target_cost_evidence.rs
```

Target cost:

C_t=P(1-m)

Where is the target selling price and is the desired profit margin expressed as a fraction.

The existing duplicate `target_cost.rs` and `target_costing.rs` calculation implementations shall be reconciled into one authoritative calculation path.

The existing 30% feasibility assumption shall not become a universal business rule.

### 32\. Lifecycle costing

```text
src/lifecycle_costing/
├── mod.rs
├── lifecycle_cost_model.rs
├── lifecycle_stage.rs
├── lifecycle_cost_profile.rs
│
├── stages/
│   ├── mod.rs
│   ├── research_cost.rs
│   ├── design_cost.rs
│   ├── acquisition_cost.rs
│   ├── implementation_cost.rs
│   ├── operating_cost.rs
│   ├── maintenance_cost.rs
│   ├── replacement_cost.rs
│   ├── decommissioning_cost.rs
│   └── disposal_cost.rs
│
└── analysis/
    ├── mod.rs
    ├── total_cost_of_ownership.rs
    ├── lifecycle_cash_flow_reference.rs
    ├── discounted_cost_reference.rs
    ├── lifecycle_sensitivity.rs
    └── lifecycle_cost_comparison.rs
```

Financial Math shall own discounting mathematics.

Valuation shall own applicable present-value measurement methodologies.

Costing shall assemble lifecycle cost evidence and scenarios.

### 33\. Throughput and lean costing

```text
src/throughput_costing/
├── mod.rs
├── throughput_model.rs
├── throughput_cost_profile.rs
├── throughput_contribution.rs
├── bottleneck_reference.rs
├── constrained_resource_cost.rs
├── throughput_ratio_reference.rs
├── operating_expense_reference.rs
└── throughput_decision.rs

src/lean_costing/
├── mod.rs
├── lean_cost_model.rs
├── value_stream_reference.rs
├── value_stream_cost.rs
├── value_added_cost.rs
├── non_value_added_cost.rs
├── waste_cost_reference.rs
├── continuous_improvement_cost.rs
└── lean_cost_comparison.rs
```

Production scheduling and operational optimisation shall remain with the appropriate operational components.

### 34\. Joint products and by-products

```text
src/joint_costing/
├── mod.rs
├── joint_process.rs
├── joint_cost_pool.rs
├── joint_product_reference.rs
├── by_product_reference.rs
├── split_off_point.rs
├── separable_cost.rs
│
├── methods/
│   ├── mod.rs
│   ├── physical_quantity_method.rs
│   ├── sales_value_method.rs
│   ├── net_realisable_value_method.rs
│   ├── constant_margin_method.rs
│   └── custom_joint_cost_method.rs
│
└── reconciliation/
    ├── mod.rs
    ├── joint_cost_allocation.rs
    ├── by_product_recovery.rs
    └── joint_cost_reconciliation.rs
```

Accounting shall determine the permissible financial reporting treatment of joint products and by-products.

### 35\. Hybrid costing

```text
src/hybrid_costing/
├── mod.rs
├── hybrid_cost_model.rs
├── methodology_combination.rs
├── methodology_stage.rs
├── methodology_dependency.rs
├── cost_object_method_assignment.rs
├── hybrid_cost_execution.rs
├── duplicate_attribution_detection.rs
└── hybrid_cost_reconciliation.rs
```

An organisation shall be able to combine job costing, process costing, activity-based costing and other methods within a single controlled costing model.

### 36\. Resource consumption and capacity

```text
src/resource_consumption/
├── mod.rs
├── resource_reference.rs
├── resource_consumption.rs
├── resource_quantity.rs
├── resource_consumption_event.rs
├── resource_cost_assignment.rs
├── resource_efficiency.rs
└── consumption_reconciliation.rs

src/capacity_costing/
├── mod.rs
├── capacity_profile.rs
├── theoretical_capacity.rs
├── practical_capacity.rs
├── normal_capacity.rs
├── budgeted_capacity.rs
├── actual_capacity_usage.rs
├── unused_capacity.rs
├── idle_capacity_cost.rs
├── capacity_cost_rate.rs
└── capacity_cost_reconciliation.rs
```

Costing shall distinguish the cost of resources used from the cost of unused capacity.

### 37\. Material costing

```text
src/material_costing/
├── mod.rs
├── material_reference.rs
├── material_consumption_reference.rs
├── direct_material_cost.rs
├── indirect_material_cost.rs
├── material_purchase_cost_reference.rs
├── material_handling_cost.rs
├── material_transport_cost.rs
├── material_loss_cost.rs
├── material_yield_cost.rs
├── material_recovery_cost.rs
└── material_cost_reconciliation.rs
```

Inventory shall own physical material balances.

Procurement shall own purchase records.

Costing shall determine attribution and consumption cost.

### 38\. Labour costing

```text
src/labour_costing/
├── mod.rs
├── labour_resource_reference.rs
├── labour_time_reference.rs
├── labour_cost_rate.rs
├── direct_labour_cost.rs
├── indirect_labour_cost.rs
├── overtime_cost_reference.rs
├── employee_benefit_cost_reference.rs
├── idle_time_cost.rs
├── labour_efficiency_cost.rs
├── labour_cost_assignment.rs
└── labour_cost_reconciliation.rs
```

Payroll shall calculate salaries, wages, statutory deductions and employee benefits.

Costing shall allocate applicable labour costs to economic activities.

### 39\. Equipment and energy costing

```text
src/equipment_costing/
├── mod.rs
├── equipment_reference.rs
├── equipment_usage_reference.rs
├── equipment_hourly_cost.rs
├── depreciation_cost_reference.rs
├── maintenance_cost_reference.rs
├── equipment_operating_cost.rs
├── equipment_idle_cost.rs
└── equipment_cost_reconciliation.rs

src/energy_costing/
├── mod.rs
├── energy_source_reference.rs
├── energy_consumption_reference.rs
├── energy_tariff_reference.rs
├── energy_cost_assignment.rs
├── electricity_cost.rs
├── fuel_cost.rs
├── renewable_energy_cost.rs
├── energy_storage_cost.rs
├── energy_loss_cost.rs
└── energy_cost_reconciliation.rs
```

Assets shall own equipment records.

Environmental and Units shall own relevant physical measurements and conversions.

### 40\. Logistics and inventory costing

```text
src/logistics_costing/
├── mod.rs
├── logistics_cost_object.rs
├── transport_cost.rs
├── freight_cost.rs
├── handling_cost.rs
├── warehousing_cost.rs
├── distribution_cost.rs
├── last_mile_cost.rs
├── landed_cost_candidate.rs
└── logistics_cost_reconciliation.rs

src/inventory_costing/
├── mod.rs
├── inventory_cost_reference.rs
├── inventory_cost_assignment.rs
├── inventory_acquisition_cost.rs
├── inventory_conversion_cost.rs
├── inventory_holding_cost.rs
├── inventory_shortage_cost.rs
├── inventory_obsolescence_reference.rs
├── inventory_loss_cost.rs
├── inventory_cost_snapshot.rs
└── inventory_cost_reconciliation.rs
```

Inventory valuation methods and financial recognition shall be reconciled with Inventory and Accounting ownership.

Costing shall not create a second physical inventory register.

### 41\. Production costing

```text
src/production_costing/
├── mod.rs
├── production_cost_object.rs
├── production_order_reference.rs
├── production_cost_sheet.rs
├── prime_cost_record.rs
├── conversion_cost_record.rs
├── manufacturing_overhead_record.rs
├── total_production_cost.rs
├── production_unit_cost.rs
├── production_cost_snapshot.rs
└── production_cost_reconciliation.rs
```

Pure prime-cost and total-production-cost mathematics already exist in the calculation crate.

The Costing domain shall reuse them.

### 42\. Work in progress

```text
src/work_in_progress/
├── mod.rs
├── wip_cost_object.rs
├── wip_cost_snapshot.rs
├── opening_wip_cost.rs
├── current_wip_cost.rs
├── closing_wip_cost.rs
├── completion_percentage_reference.rs
├── transferred_cost.rs
├── wip_adjustment_reference.rs
├── wip_cost_reconciliation.rs
└── historical_wip_cost.rs
```

Costing shall support partially completed goods, services, construction projects and production stages.

A costing WIP estimate shall not automatically become an authoritative accounting asset.

### 43\. Equivalent units

```text
src/equivalent_units/
├── mod.rs
├── equivalent_units_request.rs
├── equivalent_units_result.rs
├── completion_profile.rs
├── material_completion.rs
├── conversion_completion.rs
├── transferred_in_completion.rs
├── weighted_average_reference.rs
├── fifo_reference.rs
├── equivalent_units_snapshot.rs
└── equivalent_units_reconciliation.rs
```

The existing calculation module `equivalent_units.rs` shall remain authoritative for pure equivalent-unit calculations.

### 44\. Quality and waste costing

```text
src/quality_costing/
├── mod.rs
├── quality_cost_model.rs
├── prevention_cost.rs
├── appraisal_cost.rs
├── internal_failure_cost.rs
├── external_failure_cost.rs
├── warranty_cost_reference.rs
├── rework_cost.rs
├── quality_cost_comparison.rs
└── quality_cost_reconciliation.rs

src/waste_costing/
├── mod.rs
├── waste_reference.rs
├── normal_waste_cost.rs
├── abnormal_waste_cost.rs
├── scrap_cost.rs
├── spoilage_cost.rs
├── disposal_cost.rs
├── recycling_cost.rs
├── recovery_value_reference.rs
└── waste_cost_reconciliation.rs
```

Insurance and Actuarial shall supply applicable warranty and uncertain-loss estimates.

Costing shall not implement independent actuarial models.

### 45\. Environmental and social costing

```text
src/environmental_costing/
├── mod.rs
├── environmental_cost_model.rs
├── environmental_resource_cost.rs
├── emissions_cost_reference.rs
├── carbon_cost_reference.rs
├── water_consumption_cost.rs
├── pollution_control_cost.rs
├── restoration_cost_reference.rs
├── environmental_compliance_cost.rs
├── waste_treatment_cost.rs
├── environmental_externality_reference.rs
└── environmental_cost_reconciliation.rs

src/social_costing/
├── mod.rs
├── social_cost_model.rs
├── social_resource_cost.rs
├── public_service_cost.rs
├── community_programme_cost.rs
├── social_externality_reference.rs
├── social_cost_estimate.rs
└── social_cost_evidence.rs
```

Vimbai shall distinguish:

| Cost category         | Meaning                                                        |
| --------------------- | -------------------------------------------------------------- |
| Financial cost        | Recognised or incurred monetary cost                           |
| Economic cost         | Value of resources consumed or alternatives forgone            |
| Environmental cost    | Cost associated with environmental activities or impacts       |
| Social cost           | Cost borne by society or communities                           |
| Estimated externality | Modelled impact that may not constitute a financial obligation |

These categories shall not be indiscriminately added together or posted to the ledger.

### 46\. Relevant and decision-specific costs

```text
src/opportunity_costing/
├── mod.rs
├── opportunity_cost_model.rs
├── alternative_reference.rs
├── forgone_benefit_reference.rs
└── opportunity_cost_evidence.rs

src/relevant_costing/
├── mod.rs
├── decision_context.rs
├── relevant_cost_profile.rs
├── avoidable_cost.rs
├── committed_cost.rs
├── sunk_cost_exclusion.rs
└── relevant_cost_evidence.rs

src/incremental_costing/
├── mod.rs
├── incremental_cost_model.rs
├── incremental_resource_cost.rs
├── incremental_capacity_cost.rs
└── incremental_cost_result.rs

src/differential_costing/
├── mod.rs
├── differential_cost_model.rs
├── alternative_cost_profile.rs
├── differential_cost_result.rs
└── alternative_cost_comparison.rs
```

Decision-specific costs shall remain separate from recognised historical financial costs.

### 47\. Transfer and intercompany costing

```text
src/transfer_costing/
├── mod.rs
├── internal_transfer_reference.rs
├── transfer_cost_policy.rs
├── cost_based_transfer.rs
├── marginal_cost_transfer.rs
├── market_based_transfer_reference.rs
├── negotiated_transfer_reference.rs
├── transfer_cost_result.rs
└── transfer_cost_reconciliation.rs

src/intercompany_costing/
├── mod.rs
├── intercompany_cost_reference.rs
├── shared_service_cost.rs
├── group_cost_allocation.rs
├── intercompany_cost_assignment.rs
├── cross_entity_cost_reconciliation.rs
├── elimination_candidate_reference.rs
└── intercompany_cost_evidence.rs
```

Accounting shall own consolidation and elimination entries.

Taxation shall own applicable transfer-pricing tax treatment.

Compliance shall monitor relevant obligations.

### 48\. Cost of capital integration

```text
src/cost_of_capital/
├── mod.rs
├── capital_cost_reference.rs
├── financing_cost_reference.rs
├── cost_of_equity_reference.rs
├── cost_of_debt_reference.rs
├── weighted_average_capital_cost_reference.rs
├── capital_charge_assignment.rs
└── capital_cost_evidence.rs
```

The existing calculation crate contains `cost_of_capital.rs`.

Its mathematical responsibilities shall be reconciled with Financial Math and Valuation.

The Costing domain shall consume applicable capital-cost measurements without creating another WACC engine.

### 49\. Cost calculations orchestration

Expand the existing `cost_calculations.rs`.

```text
src/cost_calculations/
├── mod.rs
├── cost_calculation_request.rs
├── cost_calculation_result.rs
├── calculation_method_reference.rs
├── calculation_registry.rs
├── calculation_input.rs
├── calculation_output.rs
├── calculation_context.rs
├── calculation_execution.rs
├── calculation_version.rs
├── calculation_trace.rs
├── calculation_snapshot.rs
├── calculation_validation.rs
└── calculation_reconciliation.rs
```

The domain shall orchestrate calculations and retain their business context.

Pure calculations shall not access databases, authentication systems, networks or mutable domain state.

### 50\. Comprehensive variance management

```text
src/variance/
├── mod.rs
├── cost_variance.rs
├── variance_definition.rs
├── variance_profile.rs
├── variance_methodology.rs
├── variance_classification.rs
├── variance_explanation.rs
│
├── materials/
│   ├── mod.rs
│   ├── material_price_variance.rs
│   ├── material_usage_variance.rs
│   ├── material_mix_variance.rs
│   └── material_yield_variance.rs
│
├── labour/
│   ├── mod.rs
│   ├── labour_rate_variance.rs
│   ├── labour_efficiency_variance.rs
│   ├── labour_idle_time_variance.rs
│   ├── labour_mix_variance.rs
│   └── labour_yield_variance.rs
│
├── overhead/
│   ├── mod.rs
│   ├── variable_overhead_expenditure.rs
│   ├── variable_overhead_efficiency.rs
│   ├── fixed_overhead_expenditure.rs
│   ├── fixed_overhead_volume.rs
│   ├── fixed_overhead_capacity.rs
│   └── fixed_overhead_efficiency.rs
│
├── sales/
│   ├── mod.rs
│   ├── sales_price_variance.rs
│   ├── sales_volume_variance.rs
│   ├── sales_mix_variance.rs
│   └── sales_quantity_variance.rs
│
├── planning/
│   ├── mod.rs
│   ├── planning_variance.rs
│   ├── operational_variance.rs
│   ├── exchange_rate_variance.rs
│   └── inflation_variance.rs
│
└── management/
    ├── mod.rs
    ├── variance_investigation.rs
    ├── variance_owner.rs
    ├── variance_materiality.rs
    ├── corrective_action_reference.rs
    └── variance_reconciliation.rs
```

The existing material, labour and overhead variance calculation modules shall remain authoritative for mathematics.

Costing shall manage variance records, causes, responsibilities and corrective actions.

### 51\. Cost-volume-profit analysis

Expand the existing `cvp.rs`.

```text
src/cvp/
├── mod.rs
├── cvp_model.rs
├── cvp_request.rs
├── cvp_result.rs
├── cvp_assumptions.rs
├── contribution_profile.rs
├── fixed_cost_reference.rs
├── variable_cost_reference.rs
│
├── analysis/
│   ├── mod.rs
│   ├── break_even_quantity.rs
│   ├── break_even_revenue.rs
│   ├── contribution_margin.rs
│   ├── contribution_margin_ratio.rs
│   ├── margin_of_safety.rs
│   ├── target_profit_volume.rs
│   ├── operating_leverage.rs
│   └── feasibility_result.rs
│
├── multi_product/
│   ├── mod.rs
│   ├── sales_mix.rs
│   ├── weighted_contribution.rs
│   ├── composite_break_even.rs
│   └── sales_mix_sensitivity.rs
│
└── scenarios/
    ├── mod.rs
    ├── price_change_scenario.rs
    ├── variable_cost_scenario.rs
    ├── fixed_cost_scenario.rs
    ├── volume_scenario.rs
    └── combined_scenario.rs
```

### 51.1 Mathematical model

Contribution per unit:

c=p-v

Operating profit:

\\pi=q(p-v)-F

Break-even quantity, where contribution is positive:

q_{BE}=\\frac{F}{p-v}

Target-profit quantity:

q_T=\\frac{F+\\pi_T}{p-v}

The model shall explicitly represent impossible, undefined, constrained and insufficient-information results.

### Interactive CVP demonstration

Selling price per unit$50

Variable cost per unit$30

Fixed costs$10,000

Sales volume800 units

Contribution per unit

### $20

Break-even units

### 500

Total revenue

### $40,000

Operating profit

### $6,000

● Revenue● Total cost

Illustrative linear model. \*Non-positive contribution does not support a conventional positive-volume break-even calculation. Actual decisions require capacity, demand and other constraints.

### 52\. Selling price reduction

Expand the existing `price_reduction.rs`.

```text
src/price_reduction/
├── mod.rs
├── price_reduction_model.rs
├── current_price_reference.rs
├── proposed_price.rs
├── current_volume_reference.rs
├── expected_volume.rs
├── contribution_comparison.rs
├── required_volume_increase.rs
├── profit_preservation_analysis.rs
├── capacity_constraint_reference.rs
├── demand_assumption.rs
├── feasibility_assessment.rs
├── price_reduction_recommendation.rs
└── price_reduction_evidence.rs
```

A price reduction shall be evaluated against contribution, demand, capacity, contractual restrictions and relevant incremental costs.

It shall not automatically modify a product's selling price.

### 53\. Pricing analysis

```text
src/pricing_analysis/
├── mod.rs
├── pricing_analysis_request.rs
├── pricing_analysis_result.rs
├── cost_plus_pricing.rs
├── marginal_cost_pricing.rs
├── target_margin_pricing.rs
├── markup_analysis.rs
├── minimum_price_analysis.rs
├── full_cost_recovery.rs
├── price_sensitivity_reference.rs
├── pricing_constraint.rs
└── pricing_recommendation.rs
```

The Sales or Commerce domain shall own authoritative selling prices.

Costing shall provide decision-support recommendations.

### 54\. Profitability

```text
src/profitability/
├── mod.rs
├── profitability_model.rs
├── profitability_request.rs
├── profitability_result.rs
│
├── dimensions/
│   ├── mod.rs
│   ├── product_profitability.rs
│   ├── service_profitability.rs
│   ├── customer_profitability.rs
│   ├── contract_profitability.rs
│   ├── project_profitability.rs
│   ├── channel_profitability.rs
│   ├── location_profitability.rs
│   └── segment_profitability.rs
│
└── analysis/
    ├── mod.rs
    ├── contribution_analysis.rs
    ├── gross_margin_reference.rs
    ├── weighted_margin.rs
    ├── profitability_bridge.rs
    └── profitability_reconciliation.rs
```

A portfolio-wide profit margin shall generally be calculated using aggregate profit divided by aggregate relevant revenue, not merely an unweighted average of individual margins.

Both metrics may be provided when clearly identified.

### 55\. Management decision support

```text
src/decision_support/
├── mod.rs
├── costing_decision.rs
├── decision_context.rs
├── decision_alternative.rs
├── decision_constraint.rs
├── decision_assumption.rs
│
├── alternatives/
│   ├── mod.rs
│   ├── make_or_buy.rs
│   ├── special_order_acceptance.rs
│   ├── product_discontinuation.rs
│   ├── shutdown_or_continue.rs
│   ├── further_processing.rs
│   ├── outsourcing_analysis.rs
│   ├── insourcing_analysis.rs
│   ├── replacement_analysis.rs
│   └── constrained_product_mix.rs
│
└── evaluation/
    ├── mod.rs
    ├── alternative_comparison.rs
    ├── financial_impact_reference.rs
    ├── nonfinancial_constraint.rs
    ├── decision_uncertainty.rs
    ├── decision_recommendation.rs
    └── decision_evidence.rs
```

The existing `make_or_buy.rs`, `order_acceptance.rs` and `limiting_factor.rs` calculation modules shall be reused and strengthened.

A recommendation shall not automatically execute an operational or financial decision.

### 56\. Optimisation

```text
src/optimisation/
├── mod.rs
├── cost_optimisation_problem.rs
├── objective_definition.rs
├── cost_constraint.rs
├── resource_constraint.rs
├── capacity_constraint.rs
├── quality_constraint.rs
├── regulatory_constraint_reference.rs
├── optimisation_solver_reference.rs
├── optimisation_result.rs
├── infeasibility_explanation.rs
└── optimisation_evidence.rs
```

Costing shall formulate costing-specific optimisation problems.

General mathematical solvers shall remain reusable infrastructure rather than being duplicated in the domain.

### 57\. Forecasting and scenarios

```text
src/forecasting/
├── mod.rs
├── cost_forecast.rs
├── forecast_profile.rs
├── forecast_assumption.rs
├── resource_price_forecast.rs
├── production_cost_forecast.rs
├── operating_cost_forecast.rs
├── completion_cost_forecast.rs
├── forecast_uncertainty.rs
├── forecast_revision.rs
└── forecast_actual_comparison.rs

src/scenarios/
├── mod.rs
├── cost_scenario.rs
├── baseline_scenario.rs
├── alternative_scenario.rs
├── inflation_scenario.rs
├── currency_scenario.rs
├── supply_disruption_scenario.rs
├── capacity_scenario.rs
├── demand_scenario.rs
├── sensitivity_request.rs
└── scenario_comparison.rs
```

Statistics, Market Data, Financial Math, Risk and Actuarial shall provide their respective mathematical inputs.

Forecasts shall never be confused with actual incurred costs.

### 58\. Cost control, reduction and benchmarking

```text
src/cost_control/
├── mod.rs
├── cost_control_profile.rs
├── cost_limit_reference.rs
├── cost_threshold.rs
├── cost_control_signal.rs
├── abnormal_cost_detection.rs
├── cost_overrun.rs
├── cost_investigation.rs
└── corrective_action_reference.rs

src/cost_reduction/
├── mod.rs
├── cost_reduction_programme.rs
├── reduction_opportunity.rs
├── reduction_baseline.rs
├── proposed_saving.rs
├── realised_saving.rs
├── implementation_cost.rs
├── savings_verification.rs
└── cost_reduction_evidence.rs

src/cost_benchmarking/
├── mod.rs
├── cost_benchmark.rs
├── internal_benchmark.rs
├── external_benchmark_reference.rs
├── benchmark_normalisation.rs
├── benchmark_comparability.rs
├── benchmark_variance.rs
└── benchmark_evidence.rs
```

A reduction in cost shall not automatically be represented as an improvement if it damages quality, safety, legal compliance or long-term economic performance.

### 59\. Cost planning

```text
src/cost_planning/
├── mod.rs
├── cost_plan.rs
├── planned_cost_object.rs
├── planned_resource_consumption.rs
├── planned_cost_rate.rs
├── planned_cost_assignment.rs
├── cost_plan_revision.rs
├── cost_plan_budget_reference.rs
└── cost_plan_actual_comparison.rs
```

Cost plans shall integrate with Budgeting without duplicating budget authorisation and expenditure control.

### 60\. Cost reconciliation

```text
src/cost_reconciliation/
├── mod.rs
├── cost_reconciliation.rs
├── reconciliation_scope.rs
├── source_cost_reconciliation.rs
├── ledger_cost_reconciliation.rs
├── inventory_cost_reconciliation.rs
├── payroll_cost_reconciliation.rs
├── asset_cost_reconciliation.rs
├── cost_pool_reconciliation.rs
├── allocation_reconciliation.rs
├── intercompany_reconciliation.rs
├── work_in_progress_reconciliation.rs
├── management_financial_cost_bridge.rs
├── reconciliation_difference.rs
├── unresolved_difference.rs
└── reconciliation_evidence.rs
```

Every financial cost attributed to an activity shall be traceable to authoritative financial or operational evidence.

Economic and opportunity costs shall be separately identified when they do not originate from financial records.

### 61\. Cost statements

Expand the existing `statement.rs`.

```text
src/statement/
├── mod.rs
├── cost_statement.rs
├── cost_statement_request.rs
├── cost_statement_snapshot.rs
├── cost_statement_line.rs
├── cost_statement_section.rs
│
├── management/
│   ├── mod.rs
│   ├── cost_sheet.rs
│   ├── production_cost_statement.rs
│   ├── job_cost_statement.rs
│   ├── process_cost_statement.rs
│   ├── contribution_statement.rs
│   ├── overhead_statement.rs
│   └── variance_statement.rs
│
├── accounting/
│   ├── mod.rs
│   ├── trading_account_dataset.rs
│   ├── inventory_cost_dataset.rs
│   ├── cost_of_sales_dataset.rs
│   └── financial_statement_reference.rs
│
└── lifecycle/
    ├── mod.rs
    ├── statement_generation.rs
    ├── statement_revision.rs
    ├── statement_validation.rs
    ├── statement_supersession.rs
    └── statement_reconciliation.rs
```

The existing trading-account functionality shall be reconciled with Accounting.

Costing shall provide supporting datasets and management statements rather than becoming another financial statement engine.

### 62\. Continuous reporting

```text
src/reporting/
├── mod.rs
├── costing_report_request.rs
├── costing_report_dataset.rs
├── cost_centre_report.rs
├── product_cost_report.rs
├── job_cost_report.rs
├── process_cost_report.rs
├── overhead_report.rs
├── allocation_report.rs
├── variance_report.rs
├── profitability_report.rs
├── lifecycle_cost_report.rs
├── historical_cost_report.rs
├── comparative_cost_report.rs
├── cost_reconciliation_report.rs
└── reporting_snapshot.rs
```

Users shall not need to wait for the end of a month to view:

| Report                     | Continuous availability target |
| -------------------------- | ------------------------------ |
| Product costs              | Yes                            |
| Job costs                  | Yes                            |
| Cost centre expenditure    | Yes                            |
| Resource consumption costs | Yes                            |
| Contribution analysis      | Yes                            |
| Production cost            | Yes                            |
| Work-in-progress estimates | Yes                            |
| Cost variances             | Yes                            |
| Profitability analysis     | Yes                            |
| Historical costing         | Yes                            |
| Cost forecasts             | Yes                            |

Reports shall disclose whether costs are actual, estimated, provisional, reconciled or finalised.

A provisional real-time cost shall not be misrepresented as a completed period-end allocation.

### 63\. Continuous cost monitoring

```text
src/monitoring/
├── mod.rs
├── costing_monitor.rs
├── monitoring_profile.rs
├── monitoring_scope.rs
├── monitoring_snapshot.rs
│
├── signals/
│   ├── mod.rs
│   ├── cost_overrun_signal.rs
│   ├── margin_deterioration_signal.rs
│   ├── material_waste_signal.rs
│   ├── idle_capacity_signal.rs
│   ├── abnormal_overhead_signal.rs
│   ├── unallocated_cost_signal.rs
│   ├── duplicate_cost_signal.rs
│   ├── stale_cost_rate_signal.rs
│   └── reconciliation_failure_signal.rs
│
└── execution/
    ├── mod.rs
    ├── event_triggered_monitoring.rs
    ├── incremental_monitoring.rs
    ├── scheduled_monitoring.rs
    └── monitoring_watermark.rs
```

Intelligence shall consume these signals to provide explainable recommendations.

### 64\. Universal industry costing

```text
src/industry/
├── mod.rs
├── industry_costing_profile.rs
│
├── manufacturing/
│   ├── mod.rs
│   ├── discrete_manufacturing.rs
│   ├── continuous_manufacturing.rs
│   ├── assembly_costing.rs
│   └── process_manufacturing.rs
│
├── agriculture/
│   ├── mod.rs
│   ├── crop_costing.rs
│   ├── livestock_costing.rs
│   ├── farm_operation_costing.rs
│   ├── seasonal_costing.rs
│   └── harvest_costing.rs
│
├── construction/
│   ├── mod.rs
│   ├── construction_project_costing.rs
│   ├── infrastructure_costing.rs
│   ├── work_package_costing.rs
│   └── subcontracting_costing.rs
│
├── healthcare/
│   ├── mod.rs
│   ├── patient_costing.rs
│   ├── procedure_costing.rs
│   ├── treatment_costing.rs
│   └── healthcare_facility_costing.rs
│
├── education/
│   ├── mod.rs
│   ├── student_costing.rs
│   ├── programme_costing.rs
│   └── institution_costing.rs
│
├── extractive/
│   ├── mod.rs
│   ├── mining_costing.rs
│   ├── extraction_costing.rs
│   ├── processing_costing.rs
│   └── rehabilitation_cost_reference.rs
│
├── technology/
│   ├── mod.rs
│   ├── software_development_cost.rs
│   ├── computing_resource_cost.rs
│   ├── cloud_resource_cost.rs
│   ├── storage_resource_cost.rs
│   ├── network_resource_cost.rs
│   └── software_service_cost.rs
│
├── financial_services/
│   ├── mod.rs
│   ├── banking_service_cost.rs
│   ├── insurance_administration_cost.rs
│   ├── investment_administration_cost.rs
│   └── transaction_processing_cost.rs
│
├── transport/
│   ├── mod.rs
│   ├── passenger_transport_cost.rs
│   ├── freight_transport_cost.rs
│   └── fleet_operation_cost.rs
│
├── utilities/
│   ├── mod.rs
│   ├── electricity_supply_cost.rs
│   ├── water_supply_cost.rs
│   └── utility_distribution_cost.rs
│
└── custom/
    ├── mod.rs
    ├── custom_industry_profile.rs
    └── industry_profile_validation.rs
```

These shall be initial costing profiles rather than a permanently closed list of industries.

New industries shall be supported through registered cost objects, drivers, methodologies and profiles.

### 65\. Public-sector costing

```text
src/public_sector/
├── mod.rs
├── public_sector_costing_profile.rs
├── public_programme_cost.rs
├── public_service_cost.rs
├── government_department_cost.rs
├── infrastructure_service_cost.rs
├── public_resource_consumption.rs
├── public_project_cost.rs
├── public_service_unit_cost.rs
├── cost_recovery_analysis.rs
├── public_sector_efficiency.rs
└── public_cost_reconciliation.rs
```

Government costing shall support service-delivery efficiency and public accountability, not only commercial profit maximisation.

### 66\. Personal and household costing

```text
src/household/
├── mod.rs
├── personal_costing_profile.rs
├── household_costing_profile.rs
├── household_activity_cost.rs
├── shared_household_cost.rs
├── transport_cost.rs
├── energy_cost.rs
├── household_asset_lifecycle_cost.rs
├── household_service_cost.rs
└── household_cost_comparison.rs
```

Examples include:

* Actual cost of cooking a meal.

* Cost of operating a household vehicle.

* Cost of using solar power compared with alternative energy sources.

* Total cost of owning a mobile phone or computer.

* Shared household expenses.

* Cost of maintaining a home.

Household costing shall remain distinct from household budgeting.

### 67\. International and multi-currency costing

```text
src/international/
├── mod.rs
├── international_costing_profile.rs
├── multi_currency_cost.rs
├── transaction_currency_reference.rs
├── functional_currency_reference.rs
├── reporting_currency_reference.rs
├── exchange_rate_reference.rs
├── exchange_rate_effect.rs
├── cross_border_cost_assignment.rs
├── international_cost_comparison.rs
├── inflation_adjustment_reference.rs
└── international_cost_reconciliation.rs
```

Currency, Market Data, Financial Math and Accounting shall retain their authoritative responsibilities.

Costs denominated in different currencies shall not be directly added without an explicit conversion basis.

### 68\. Cross-crate integration

Integration modules shall define Costing-specific ports, references, requests and evidence contracts.

They shall not introduce prohibited direct domain-to-domain dependencies.

```text
src/integration/
├── mod.rs
│
├── accounting/
│   ├── mod.rs
│   ├── cost_recognition_candidate.rs
│   ├── inventory_cost_candidate.rs
│   ├── cost_of_sales_candidate.rs
│   ├── expense_classification_reference.rs
│   └── accounting_cost_evidence.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_entry_reference.rs
│   ├── ledger_cost_source.rs
│   ├── ledger_snapshot_reference.rs
│   ├── ledger_correction_reference.rs
│   └── ledger_cost_reconciliation.rs
│
├── inventory/
│   ├── mod.rs
│   ├── inventory_item_reference.rs
│   ├── inventory_movement_reference.rs
│   ├── material_consumption_reference.rs
│   └── inventory_cost_evidence.rs
│
├── manufacturing/
│   ├── mod.rs
│   ├── production_order_reference.rs
│   ├── bill_of_materials_reference.rs
│   ├── production_routing_reference.rs
│   ├── production_output_reference.rs
│   └── production_cost_evidence.rs
│
├── procurement/
│   ├── mod.rs
│   ├── purchase_order_reference.rs
│   ├── supplier_invoice_reference.rs
│   ├── purchase_cost_reference.rs
│   └── procurement_cost_evidence.rs
│
├── payroll/
│   ├── mod.rs
│   ├── payroll_cost_reference.rs
│   ├── labour_time_reference.rs
│   ├── employee_benefit_reference.rs
│   └── payroll_cost_evidence.rs
│
├── assets/
│   ├── mod.rs
│   ├── asset_reference.rs
│   ├── depreciation_reference.rs
│   ├── maintenance_reference.rs
│   └── asset_cost_evidence.rs
│
├── liabilities/
│   ├── mod.rs
│   ├── liability_reference.rs
│   ├── accrued_cost_reference.rs
│   └── liability_cost_evidence.rs
│
├── budgeting/
│   ├── mod.rs
│   ├── budget_reference.rs
│   ├── budgeted_cost_reference.rs
│   ├── flexible_budget_reference.rs
│   └── budget_cost_evidence.rs
│
├── treasury/
│   ├── mod.rs
│   ├── financing_cost_reference.rs
│   ├── funding_cost_reference.rs
│   └── treasury_cost_evidence.rs
│
├── investment/
│   ├── mod.rs
│   ├── investment_cost_reference.rs
│   ├── investment_return_reference.rs
│   └── investment_cost_evidence.rs
│
├── insurance/
│   ├── mod.rs
│   ├── insurance_premium_reference.rs
│   ├── insurance_claim_reference.rs
│   └── insurance_cost_evidence.rs
│
├── pensions/
│   ├── mod.rs
│   ├── pension_cost_reference.rs
│   ├── employee_benefit_cost_reference.rs
│   └── pension_cost_evidence.rs
│
├── actuarial/
│   ├── mod.rs
│   ├── expected_loss_reference.rs
│   ├── actuarial_estimate_reference.rs
│   ├── actuarial_projection_reference.rs
│   ├── uncertainty_reference.rs
│   └── actuarial_cost_evidence.rs
│
├── environmental/
│   ├── mod.rs
│   ├── environmental_measurement_reference.rs
│   ├── emissions_reference.rs
│   ├── restoration_cost_reference.rs
│   └── environmental_cost_evidence.rs
│
├── taxation/
│   ├── mod.rs
│   ├── tax_cost_reference.rs
│   ├── recoverable_tax_reference.rs
│   └── taxation_cost_evidence.rs
│
├── risk/
│   ├── mod.rs
│   ├── cost_risk_signal.rs
│   ├── cost_uncertainty_reference.rs
│   └── risk_cost_evidence.rs
│
├── compliance/
│   ├── mod.rs
│   ├── costing_requirement_reference.rs
│   ├── compliance_cost_reference.rs
│   └── compliance_cost_evidence.rs
│
├── audit/
│   ├── mod.rs
│   ├── costing_evidence_reference.rs
│   ├── allocation_audit_reference.rs
│   └── costing_assurance_reference.rs
│
├── security/
│   ├── mod.rs
│   ├── costing_resource_descriptor.rs
│   ├── costing_authority_reference.rs
│   └── costing_access_evidence.rs
│
├── intelligence/
│   ├── mod.rs
│   ├── cost_signal.rs
│   ├── cost_anomaly.rs
│   ├── cost_reduction_opportunity.rs
│   └── recommendation_evidence.rs
│
├── automation/
│   ├── mod.rs
│   ├── costing_trigger_descriptor.rs
│   ├── costing_action_descriptor.rs
│   └── execution_receipt_reference.rs
│
├── multimodal/
│   ├── mod.rs
│   ├── cost_document_reference.rs
│   ├── extracted_cost_reference.rs
│   └── extraction_validation.rs
│
├── monetization/
│   ├── mod.rs
│   ├── costing_capability.rs
│   ├── book_costing_profile.rs
│   └── entitlement_reference.rs
│
└── analytics/
    ├── mod.rs
    ├── costing_dataset.rs
    ├── costing_metric_descriptor.rs
    └── analytical_evidence.rs
```

Final integration names and contracts shall be reconciled against the actual workspace components.

### 69\. Actuarial integration

Actuarial shall contribute applicable uncertainty-based estimates.

| Actuarial capability             | Costing application                    |
| -------------------------------- | -------------------------------------- |
| Mortality modelling              | Employee benefit cost estimates        |
| Pension projections              | Long-term labour cost planning         |
| Claims modelling                 | Expected warranty and insurance costs  |
| Frequency and severity modelling | Expected operational loss costs        |
| Longevity modelling              | Long-term benefit administration costs |
| Stochastic projections           | Uncertain lifecycle costs              |
| Sensitivity analysis             | Cost uncertainty evaluation            |

An expected loss is not necessarily an incurred cost or recognised accounting liability.

Accounting shall determine financial recognition.

Risk shall evaluate exposure.

Costing shall use the estimates within appropriately identified cost models.

### 70\. Continuous end-to-end transaction processing

### Costing information flow

Authoritative economic event

Purchase, payroll, production, asset usage or another activity

Application orchestration

Validate scope, identity, permissions and source evidence

Cost capture

Identify cost elements and affected cost objects

Cost calculation

Execute authoritative calculation-crate mathematics

Cost attribution and allocation

Apply versioned policies and reconcile amounts

Accounting integration

Submit relevant recognition and measurement evidence

Ledger infrastructure

Record authorised financial entries where required

Continuous costing reports

Update cost projections, variances and profitability

Costing shall process eligible events incrementally.

It shall not recalculate the entire organisation whenever one transaction changes.

Cross-domain operations shall use application orchestration, transactional boundaries and durable recovery mechanisms appropriate to the deployment.

### 71\. Monetary precision and dimensional correctness

Vimbai shall preserve the authoritative monetary precision policy.

| Value                 | Required representation                 |
| --------------------- | --------------------------------------- |
| Financial amount      | Authoritative Money representation      |
| Currency              | Canonical Currency identity             |
| Physical quantity     | Exact or appropriately bounded quantity |
| Percentage            | Dimensionless ratio                     |
| Cost rate             | Money per measurement unit              |
| Time                  | Authoritative Calendar representation   |
| Allocation weight     | Exact ratio where representable         |
| Statistical estimate  | Explicit approximation and uncertainty  |
| Financial wire amount | Authoritative wire precision policy     |

The six-decimal financial wire boundary shall not become a universal six-decimal limitation on physical quantities, cost rates, allocation weights or intermediate calculations.

Rounding shall occur at declared boundaries.

Allocation residuals shall remain traceable.

### 72\. Cost model versioning

Every costing result shall identify:

* Cost object and organisational scope.

* Costing methodology and version.

* Source financial and operational evidence.

* Cost classification profile.

* Allocation policy.

* Cost drivers and measurements.

* Currency and conversion evidence.

* Effective time.

* Calculation time.

* Precision policy.

* Assumptions and uncertainties.

* Result revision.

Historical results shall remain reproducible after costing policies change.

### 73\. Economic events

```text
src/economic_events/
├── mod.rs
├── cost_captured.rs
├── cost_attributed.rs
├── cost_allocated.rs
├── cost_adjusted.rs
├── cost_reversed.rs
├── cost_rate_registered.rs
├── cost_standard_activated.rs
├── cost_variance_identified.rs
├── job_cost_completed.rs
├── process_cost_transferred.rs
├── cost_snapshot_generated.rs
├── cost_reconciliation_completed.rs
├── cost_forecast_revised.rs
├── event_correlation.rs
└── event_provenance.rs
```

These events shall reuse shared economic-event contracts.

Not every costing event shall generate a financial journal entry.

### 74\. Evidence, history and provenance

```text
src/evidence/
├── mod.rs
├── costing_evidence.rs
├── cost_source_evidence.rs
├── consumption_evidence.rs
├── allocation_evidence.rs
├── rate_evidence.rs
├── variance_evidence.rs
├── estimate_evidence.rs
├── reconciliation_evidence.rs
└── evidence_manifest.rs

src/history/
├── mod.rs
├── cost_history.rs
├── cost_object_history.rs
├── cost_rate_history.rs
├── allocation_history.rs
├── methodology_history.rs
├── variance_history.rs
├── effective_time_query.rs
├── recorded_time_query.rs
└── historical_reconstruction.rs

src/provenance/
├── mod.rs
├── source_provenance.rs
├── methodology_provenance.rs
├── allocation_provenance.rs
├── calculation_provenance.rs
├── assumption_provenance.rs
├── result_provenance.rs
└── provenance_manifest.rs
```

Historical costing shall support both the information known at the original time and subsequently corrected information.

### 75\. Validation

```text
src/validation/
├── mod.rs
├── cost_object_validation.rs
├── cost_element_validation.rs
├── cost_source_validation.rs
├── currency_validation.rs
├── quantity_validation.rs
├── cost_driver_validation.rs
├── rate_validation.rs
├── allocation_validation.rs
├── capacity_validation.rs
├── methodology_validation.rs
├── variance_validation.rs
├── cost_snapshot_validation.rs
├── scope_validation.rs
├── reconciliation_validation.rs
└── validation_report.rs
```

Validation shall detect missing evidence, incompatible units, duplicate costs, invalid allocation weights, unresolved currencies and impossible cost models.

Negative costs shall be permitted only where their economic meaning is established, such as returns, rebates, recoveries or corrections.

### 76\. Persistence

```text
src/persistence/
├── mod.rs
├── cost_object_repository.rs
├── cost_element_repository.rs
├── cost_centre_repository.rs
├── cost_pool_repository.rs
├── cost_driver_repository.rs
├── cost_rate_repository.rs
├── cost_record_repository.rs
├── allocation_repository.rs
├── cost_model_repository.rs
├── cost_snapshot_repository.rs
├── variance_repository.rs
├── evidence_repository.rs
├── query_contract.rs
├── pagination.rs
├── streaming_query.rs
├── atomic_operation_contract.rs
└── persistence_error.rs
```

The existing `vimbai_store` dependency shall remain the storage boundary.

Costing shall not implement another database engine.

Fixed 500-record queries shall be replaced by complete, scoped, snapshot-consistent pagination and streaming.

### 77\. Concurrency

```text
src/concurrency/
├── mod.rs
├── expected_revision.rs
├── cost_record_revision.rs
├── cost_pool_revision.rs
├── cost_rate_revision.rs
├── concurrent_cost_capture.rs
├── concurrent_job_cost_update.rs
├── concurrent_allocation.rs
├── concurrent_standard_update.rs
├── atomic_cost_accumulation.rs
├── snapshot_consistency.rs
└── concurrency_conflict.rs
```

Concurrent cost entries shall not lose previously recorded amounts.

Concurrent allocation runs shall not unintentionally allocate the same source cost twice.

A calculation shall use a consistent snapshot of its source costs, rates and policies.

### 78\. Idempotency and recovery

```text
src/idempotency/
├── mod.rs
├── cost_operation_identity.rs
├── source_event_identity.rs
├── allocation_operation_identity.rs
├── cost_run_identity.rs
├── statement_operation_identity.rs
├── duplicate_operation.rs
├── conflicting_payload.rs
└── operation_receipt.rs

src/recovery/
├── mod.rs
├── interrupted_cost_capture.rs
├── interrupted_allocation.rs
├── interrupted_cost_run.rs
├── interrupted_job_update.rs
├── incomplete_reconciliation.rs
├── cost_snapshot_recovery.rs
├── recovery_checkpoint.rs
└── recovery_evidence.rs
```

Retries shall not duplicate cost entries, allocations or generated statement sections.

A failed cost calculation shall remain recoverable without corrupting the authoritative ledger.

### 79\. Offline-first costing

```text
src/offline/
├── mod.rs
├── offline_costing_context.rs
├── local_cost_model.rs
├── local_cost_rate_snapshot.rs
├── local_cost_capture.rs
├── local_cost_calculation.rs
├── local_allocation.rs
├── local_cost_reporting.rs
├── pending_source_verification.rs
├── stale_rate_detection.rs
├── queued_integration_event.rs
└── offline_recovery.rs
```

| Capability                        | Offline support target          |
| --------------------------------- | ------------------------------- |
| Cost capture                      | Yes                             |
| Cost calculation                  | Yes                             |
| Job costing                       | Yes                             |
| Product costing                   | Yes                             |
| Local allocation                  | Yes                             |
| Variance analysis                 | Yes                             |
| Historical reports                | Yes                             |
| CVP analysis                      | Yes                             |
| Cost forecasting                  | Yes, with available assumptions |
| Latest external prices            | Requires updated data           |
| Cross-organisation reconciliation | Provisional until synchronised  |

Offline calculations shall disclose stale exchange rates, missing remote costs and incomplete external evidence.

### 80\. Synchronisation and federation

```text
src/synchronisation/
├── mod.rs
├── costing_sync_contract.rs
├── cost_record_change.rs
├── cost_model_change.rs
├── cost_rate_change.rs
├── allocation_change.rs
├── cost_snapshot_change.rs
├── concurrent_revision_conflict.rs
├── duplicate_source_conflict.rs
└── synchronisation_evidence.rs

src/distributed/
├── mod.rs
├── organisation_partition.rs
├── cost_object_partition.rs
├── cost_centre_partition.rs
├── allocation_execution_partition.rs
├── distributed_cost_accumulation.rs
├── partition_reconciliation.rs
└── partition_recovery.rs

src/federation/
├── mod.rs
├── federated_costing_context.rs
├── participating_organisation.rs
├── shared_cost_model_reference.rs
├── cross_organisation_cost_reference.rs
├── federated_cost_snapshot.rs
├── selective_cost_disclosure.rs
└── federation_reconciliation.rs
```

General replication, synchronisation and distributed consensus shall remain outside Costing.

Organisations shall retain sovereignty over their costing records.

Failure in one organisation shall not bring down the entire Vimbai system.

### 81\. Dynamic resource management

```text
src/resources/
├── mod.rs
├── costing_resource_profile.rs
├── calculation_execution_budget.rs
├── allocation_execution_budget.rs
├── optimisation_execution_budget.rs
├── memory_budget.rs
├── computation_budget.rs
├── storage_budget.rs
├── streaming_policy.rs
├── batch_policy.rs
├── execution_checkpoint.rs
├── execution_cancellation.rs
├── backpressure.rs
└── resource_exhaustion.rs
```

There shall be no arbitrary architectural maximum for cost centres, products, jobs, allocation stages, cost elements, organisations or historical records.

Execution shall remain bounded by available hardware, configured resource budgets and security policies.

### 82\. Intelligence without mandatory AI

Vimbai Costing shall support deterministic intelligence capable of identifying:

* Products being sold below relevant cost.

* Unexpected increases in production cost.

* Excessive material waste.

* Unprofitable contracts.

* Deteriorating contribution margins.

* Unused production capacity.

* Inconsistent cost allocations.

* Duplicate cost entries.

* Outdated standard costs.

* Excessive overhead expenditure.

* Unexplained cost variances.

* Opportunities for cost reduction.

* Potential make-or-buy savings.

* Unreconciled inventory and production costs.

Intelligence shall receive structured costing signals and evidence.

AI may enhance recommendations but shall not be required for fundamental costing correctness.

### 83\. Multimodal and OCR+ integration

Vimbai shall support migration and cost capture from physical and digital documents, including:

* Supplier invoices.

* Material requisitions.

* Job cost sheets.

* Production reports.

* Payroll records.

* Timesheets.

* Equipment usage records.

* Utility bills.

* Construction certificates.

* Historical costing spreadsheets.

Extracted information shall be validated against authoritative records before becoming accepted cost evidence.

OCR extraction shall not independently create financial journal entries.

### 84\. Universal Book support

| Book                       | Applicable costing capabilities                 |
| -------------------------- | ----------------------------------------------- |
| Personal                   | Personal resource and ownership costs           |
| Household                  | Shared expenses and household activity costs    |
| Community                  | Community programme and shared-resource costing |
| Sole trader                | Product, service and job costing                |
| Company                    | Comprehensive management costing                |
| Financial institution      | Service and operational costing                 |
| Government                 | Public programme and service costing            |
| International organisation | Multinational and programme costing             |

Adding a new Book shall require an appropriate costing capability profile rather than rewriting the Costing domain.

Monetization shall own subscription entitlements.

### 85\. Standards and frameworks

The architecture shall accommodate applicable requirements and methodologies associated with:

| Standard or framework            | Costing relevance                                 |
| -------------------------------- | ------------------------------------------------- |
| IAS 2                            | Inventory cost and conversion cost                |
| IAS 16                           | Asset-related cost evidence                       |
| IAS 23                           | Borrowing cost references                         |
| IAS 38                           | Research and development cost evidence            |
| IAS 41                           | Agricultural cost evidence                        |
| IFRS 15                          | Contract cost evidence                            |
| IFRS 16                          | Lease-related cost evidence                       |
| IFRS 17                          | Applicable insurance expense attribution evidence |
| IPSAS                            | Public-sector cost and resource accounting        |
| National GAAP                    | Jurisdiction-specific financial treatment         |
| AAOIFI                           | Applicable Islamic financial accounting           |
| ISO 15686-5                      | Lifecycle costing                                 |
| ISO 14051                        | Material flow cost accounting                     |
| ISO 14052                        | Supply-chain material flow cost accounting        |
| Management accounting frameworks | Internal costing methodologies                    |

Common Standards shall own authoritative standard editions.

Accounting shall own financial reporting interpretations and recognition policies.

Compliance shall own applicable compliance obligations.

### 86\. Interoperability, imports and exports

```text
src/interoperability/
├── mod.rs
├── costing_interchange_profile.rs
├── cost_element_mapping.rs
├── cost_centre_mapping.rs
├── cost_object_mapping.rs
├── methodology_mapping.rs
├── cost_data_interchange.rs
└── interoperability_validation.rs

src/imports/
├── mod.rs
├── costing_import_request.rs
├── historical_cost_import.rs
├── cost_centre_import.rs
├── cost_rate_import.rs
├── job_cost_import.rs
├── production_cost_import.rs
├── spreadsheet_cost_import.rs
├── import_mapping.rs
├── import_validation.rs
└── import_receipt.rs

src/exports/
├── mod.rs
├── costing_export_request.rs
├── cost_register_export.rs
├── cost_sheet_export.rs
├── allocation_export.rs
├── variance_export.rs
├── historical_cost_export.rs
├── costing_evidence_export.rs
├── export_manifest.rs
└── export_validation.rs
```

Migration shall preserve historical costing methodologies and distinguish legacy figures from recalculated results.

### 87\. Existing implementation migration

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_absorption_migration.rs
├── legacy_apportionment_migration.rs
├── legacy_cost_calculation_migration.rs
├── legacy_cvp_migration.rs
├── legacy_job_costing_migration.rs
├── legacy_overhead_migration.rs
├── legacy_price_reduction_migration.rs
├── legacy_statement_migration.rs
├── duplicate_cost_detection.rs
├── ambiguous_cost_object_detection.rs
├── historical_precision_preservation.rs
├── calculation_reconciliation.rs
├── migration_validation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs

src/compatibility/
├── mod.rs
├── legacy_absorption_api.rs
├── legacy_apportionment_api.rs
├── legacy_cost_calculation_api.rs
├── legacy_cvp_api.rs
├── legacy_job_costing_api.rs
├── legacy_overhead_api.rs
├── legacy_price_reduction_api.rs
├── legacy_statement_api.rs
├── legacy_record_mapping.rs
├── schema_compatibility.rs
└── deprecation.rs
```

| Existing file          | Expanded destination                               |
| ---------------------- | -------------------------------------------------- |
| absorption.rs          | Absorption and product costing                     |
| basis_apportionment.rs | Allocation and apportionment                       |
| cost_calculations.rs   | Cost calculation orchestration                     |
| cvp.rs                 | Comprehensive CVP analysis                         |
| job_costing.rs         | Job cost lifecycle                                 |
| overhead_absorption.rs | Overhead rates and reconciliation                  |
| price_reduction.rs     | Price reduction and pricing analysis               |
| statement.rs           | Management cost statements and Accounting datasets |
| lib.rs                 | Stable public crate facade                         |

### 88\. Calculation-crate reconciliation

The following existing calculation files shall be reconciled with the expanded Costing domain.

| Existing calculation module | Target mathematical responsibility           |
| --------------------------- | -------------------------------------------- |
| absorption.rs               | Absorption costing mathematics               |
| activity_based.rs           | ABC allocation mathematics                   |
| actual_cost.rs              | Actual cost aggregation                      |
| budgeted_cost.rs            | Budgeted cost calculations                   |
| cost_accounting_core.rs     | Shared costing mathematical primitives       |
| cost_centre.rs              | Cost centre calculations                     |
| cost_of_capital.rs          | Reconcile with Financial Math and Valuation  |
| equivalent_units.rs         | Equivalent production units                  |
| job_costing.rs              | Job cost rollups and settlement              |
| labour_variance.rs          | Labour variance mathematics                  |
| lifecycle.rs                | Lifecycle cost mathematics                   |
| limiting_factor.rs          | Constrained contribution calculations        |
| make_or_buy.rs              | Alternative cost comparisons                 |
| margin_safety.rs            | Margin-of-safety calculations                |
| marginal.rs                 | Marginal costing mathematics                 |
| material_variance.rs        | Material variance mathematics                |
| order_acceptance.rs         | Special-order calculations                   |
| overhead.rs                 | Overhead rate mathematics                    |
| overhead_apportionment.rs   | Apportionment mathematics                    |
| overhead_variance.rs        | Overhead variance mathematics                |
| prime_cost.rs               | Prime cost mathematics                       |
| standard_cost.rs            | Standard cost mathematics                    |
| target_cost.rs              | Canonical target costing candidate           |
| target_costing.rs           | Reconcile duplicate implementation           |
| throughput.rs               | Throughput costing mathematics               |
| total_production_cost.rs    | Production cost mathematics                  |
| wire.rs                     | Reconcile calculation serialization boundary |

No competing pure costing mathematics shall be introduced in `domains/costing/`.

### 89\. Proposed Rust interfaces

These are illustrative target interfaces, not existing compiled implementations.

```rust
#![forbid(unsafe_code)]

pub trait CostCapture {
    fn capture_cost(
        &self,
        request: CostCaptureRequest,
        context: &CostingContext,
    ) -> Result<CostCaptureReceipt, CostingError>;
}

pub trait CostAllocation {
    fn allocate_cost(
        &self,
        request: AllocationRequest,
        context: &CostingContext,
    ) -> Result<AllocationResult, CostingError>;
}

pub trait CostCalculation {
    fn calculate_cost(
        &self,
        request: CostCalculationRequest,
        context: &CostingContext,
    ) -> Result<CostCalculationResult, CostingError>;
}

pub trait CostQuery {
    fn query_cost(
        &self,
        request: CostQueryRequest,
        context: &CostingContext,
    ) -> Result<CostSnapshot, CostingError>;
}

pub trait CostReconciliation {
    fn reconcile_costs(
        &self,
        request: CostReconciliationRequest,
        context: &CostingContext,
    ) -> Result<CostReconciliationResult, CostingError>;
}
```

Final interfaces shall be reconciled against existing application orchestration and storage contracts.

### 90\. Error architecture

```text
CostingError
├── InvalidCostObject
├── InvalidCostElement
├── InvalidCostSource
├── InvalidCostCentre
├── InvalidCostPool
├── InvalidCostDriver
├── InvalidCostRate
├── InvalidQuantity
├── IncompatibleMeasurementUnit
├── CurrencyMismatch
├── MissingExchangeRate
├── UndefinedCostRate
├── MissingCostEvidence
├── DuplicateCostSource
├── DuplicateAllocation
├── InvalidAllocationBasis
├── AllocationCycle
├── UnresolvedAllocation
├── AllocationConservationFailure
├── InvalidCostMethodology
├── UnsupportedCostMethodology
├── InvalidCostStandard
├── InvalidCapacity
├── InvalidCompletionPercentage
├── InvalidCostEstimate
├── InvalidVariance
├── InvalidCostTransition
├── InfeasibleCostModel
├── IncompleteCostSnapshot
├── ReconciliationFailure
├── AccessDenied
├── ConcurrentModification
├── ConflictingOperation
├── ResourceExhausted
├── SynchronisationConflict
├── RecoveryRequired
├── PersistenceFailure
└── UnsupportedVersion
```

An infeasible business decision shall generally be represented as a legitimate typed analysis result rather than a technical execution failure.

### 91\. Fundamental costing guarantees

| Guarantee               | Mandatory requirement                                |
| ----------------------- | ---------------------------------------------------- |
| Atomicity               | Cost operations complete consistently                |
| Consistency             | Costing invariants remain valid                      |
| Isolation               | Books and organisations remain isolated              |
| Durability              | Accepted cost records survive failures               |
| Conservation            | Allocations preserve total cost                      |
| Determinism             | Equivalent inputs produce equivalent results         |
| Idempotency             | Retries do not duplicate costs                       |
| Traceability            | Every cost retains its source evidence               |
| Recoverability          | Interrupted operations can be reconciled             |
| Precision               | Monetary values avoid lossy arithmetic               |
| Dimensional correctness | Quantities, rates and currencies remain compatible   |
| Historical integrity    | Previous results remain reconstructable              |
| Completeness            | No silent truncation                                 |
| Explainability          | Allocations and variances remain understandable      |
| Sovereignty             | Independent self-hosting is supported                |
| Extensibility           | New methods do not require architectural replacement |
| Uncertainty integrity   | Estimates are distinguishable from actual costs      |

### 92\. Reference data

```text
data/
├── costing-methodologies/
├── cost-element-profiles/
├── cost-centre-templates/
├── cost-driver-profiles/
├── allocation-profiles/
├── capacity-profiles/
├── variance-profiles/
├── industry-profiles/
│   ├── manufacturing/
│   ├── agriculture/
│   ├── construction/
│   ├── healthcare/
│   ├── education/
│   ├── transport/
│   ├── technology/
│   ├── financial-services/
│   └── public-sector/
├── book-profiles/
├── reference-calculations/
├── synthetic-cost-models/
├── standards-references/
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

Reference cost rates shall not be represented as universal current market prices.

Synthetic examples shall be clearly identified.

### 93\. Machine-readable contracts

```text
contracts/
├── crate-contract.toml
├── dependencies.toml
├── invariants.toml
├── cost-object-contract.toml
├── cost-element-contract.toml
├── cost-source-contract.toml
├── cost-capture-contract.toml
├── cost-driver-contract.toml
├── cost-pool-contract.toml
├── allocation-contract.toml
├── cost-calculation-contract.toml
├── precision-contract.toml
├── job-costing-contract.toml
├── process-costing-contract.toml
├── product-costing-contract.toml
├── variance-contract.toml
├── cost-snapshot-contract.toml
├── reconciliation-contract.toml
├── accounting-integration.toml
├── ledger-integration.toml
├── calculation-crate-integration.toml
├── inventory-integration.toml
├── actuarial-integration.toml
├── security-integration.toml
├── concurrency-contract.toml
├── idempotency-contract.toml
├── recovery-contract.toml
├── offline-contract.toml
└── compatibility.toml
```

Final machine-readable formats shall follow the authoritative repository conventions.

### 94\. Schemas

```text
schemas/
├── cost-object.schema.json
├── cost-element.schema.json
├── cost-centre.schema.json
├── cost-pool.schema.json
├── cost-driver.schema.json
├── cost-record.schema.json
├── cost-rate.schema.json
├── cost-model.schema.json
├── cost-standard.schema.json
├── allocation-request.schema.json
├── allocation-result.schema.json
├── job-cost-sheet.schema.json
├── process-cost-sheet.schema.json
├── product-cost-sheet.schema.json
├── variance.schema.json
├── cvp-result.schema.json
├── cost-forecast.schema.json
├── cost-snapshot.schema.json
├── cost-statement.schema.json
├── reconciliation-result.schema.json
└── export-manifest.schema.json
```

Schemas shall reference shared monetary, currency, identity, unit and temporal definitions.

### 95\. Proposed user interface

The graphical interface shall remain outside the Rust domain crate.

### Costing centre

Illustrative Company Book

Total operating cost

### $128,450

Contribution margin

### 38.4%

Unfavourable variance

### $3,250

Unused capacity cost

### $4,100

### Cost composition

Materials

48%

Labour

27%

Overheads

18%

Other costs

7%

Cost objects

Cost centres

Product costing

Job costing

Process costing

Overhead allocation

Variance analysis

Break-even analysis

Cost reduction opportunities

Cost reconciliation

Synthetic interface demonstration, not actual Vimbai financial data.

Personal and Household Books shall expose only relevant costing capabilities.

Institutional Books shall expose more sophisticated costing functions according to their activities.

### 96\. Overall architecture

### Vimbai Costing architecture

All applicable Vimbai Books

Application orchestration

Costing domain

Cost objects

Cost elements

Cost centres

Cost pools

Cost drivers

Cost accumulation

Allocation

Costing methodologies

Variance management

Profitability

Decision support

Cost reconciliation

Cost Accounting calculation crate

Authoritative pure costing mathematics

Money

Currency

Units

Calendar

Statistics

Financial Math

Valuation

Market Data

Classification

Connected through application orchestration

Accounting

Ledger Core

Inventory

Payroll

Budgeting

Assets

Treasury

Environmental

Actuarial

Risk

Compliance

Audit

This represents intended responsibility and information flow, not a verified final Cargo dependency graph.

### 97\. Comprehensive testing architecture

```text
tests/
├── cost_objects/
│   ├── cost_object_registration.rs
│   ├── cost_object_hierarchy.rs
│   └── custom_cost_object.rs
│
├── cost_capture/
│   ├── direct_cost_capture.rs
│   ├── indirect_cost_capture.rs
│   ├── duplicate_source_detection.rs
│   └── missing_source_evidence.rs
│
├── allocation/
│   ├── exact_cost_conservation.rs
│   ├── proportional_allocation.rs
│   ├── step_down_allocation.rs
│   ├── reciprocal_allocation.rs
│   ├── zero_basis.rs
│   ├── allocation_cycles.rs
│   └── rounding_residual.rs
│
├── methodologies/
│   ├── absorption_costing.rs
│   ├── marginal_costing.rs
│   ├── activity_based_costing.rs
│   ├── time_driven_abc.rs
│   ├── job_costing.rs
│   ├── process_costing.rs
│   ├── standard_costing.rs
│   ├── target_costing.rs
│   ├── lifecycle_costing.rs
│   ├── joint_costing.rs
│   └── hybrid_costing.rs
│
├── variance/
│   ├── material_variance.rs
│   ├── labour_variance.rs
│   ├── overhead_variance.rs
│   ├── sales_variance.rs
│   └── variance_reconciliation.rs
│
├── cvp/
│   ├── break_even.rs
│   ├── target_profit.rs
│   ├── zero_contribution.rs
│   ├── negative_contribution.rs
│   ├── multi_product_cvp.rs
│   └── capacity_constrained_cvp.rs
│
├── precision/
│   ├── arbitrary_precision_cost.rs
│   ├── fractional_quantities.rs
│   ├── rate_precision.rs
│   ├── currency_isolation.rs
│   └── dimensional_correctness.rs
│
├── concurrency/
│   ├── concurrent_job_cost_updates.rs
│   ├── concurrent_cost_capture.rs
│   ├── concurrent_allocations.rs
│   └── snapshot_consistency.rs
│
├── security/
│   ├── cross_book_isolation.rs
│   ├── cross_organisation_isolation.rs
│   ├── unauthorised_cost_adjustment.rs
│   └── confidential_cost_evidence.rs
│
├── offline/
│   ├── offline_cost_capture.rs
│   ├── offline_cost_calculation.rs
│   ├── stale_rate_detection.rs
│   └── synchronisation_conflict.rs
│
├── recovery/
│   ├── interrupted_allocation.rs
│   ├── interrupted_job_update.rs
│   ├── duplicate_retry.rs
│   └── incomplete_reconciliation.rs
│
├── integration/
│   ├── calculation_crate_contract.rs
│   ├── accounting_contract.rs
│   ├── ledger_contract.rs
│   ├── inventory_contract.rs
│   ├── payroll_contract.rs
│   ├── budgeting_contract.rs
│   ├── assets_contract.rs
│   ├── actuarial_contract.rs
│   └── environmental_contract.rs
│
├── migration/
│   ├── legacy_absorption.rs
│   ├── legacy_apportionment.rs
│   ├── legacy_cost_calculations.rs
│   ├── legacy_cvp.rs
│   ├── legacy_job_costing.rs
│   ├── legacy_overhead.rs
│   ├── legacy_price_reduction.rs
│   └── legacy_statements.rs
│
├── property/
│   ├── cost_conservation.rs
│   ├── deterministic_calculation.rs
│   ├── idempotent_cost_capture.rs
│   ├── complete_paginated_queries.rs
│   └── historical_reproducibility.rs
│
└── fixtures/
    ├── personal/
    ├── household/
    ├── manufacturing/
    ├── agriculture/
    ├── construction/
    ├── healthcare/
    ├── government/
    └── legacy_records/
```

Cross-domain end-to-end tests shall execute at the appropriate application or workspace layer.

### 98\. Performance benchmarks

```text
benches/
├── cost_capture.rs
├── cost_accumulation.rs
├── cost_object_query.rs
├── cost_centre_rollup.rs
├── large_scale_allocation.rs
├── reciprocal_allocation.rs
├── activity_based_costing.rs
├── incremental_job_costing.rs
├── continuous_process_costing.rs
├── variance_analysis.rs
├── profitability_analysis.rs
├── historical_cost_reconstruction.rs
├── concurrent_cost_capture.rs
├── multi_currency_costing.rs
├── federated_costing_query.rs
└── resource_constrained_costing.rs
```

Benchmarks shall cover representative mobile, desktop, server and distributed environments.

Performance claims shall require actual measurements.

### 99\. Documentation architecture

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── COST-OBJECTS.md
├── COST-ELEMENTS.md
├── COST-CLASSIFICATION.md
├── COST-CENTRES.md
├── COST-POOLS.md
├── COST-DRIVERS.md
├── COST-BEHAVIOUR.md
├── COST-CAPTURE.md
├── COST-ACCUMULATION.md
├── COST-ALLOCATION.md
├── COST-CONSERVATION.md
├── BASIS-APPORTIONMENT.md
├── OVERHEAD-ABSORPTION.md
├── ABSORPTION-COSTING.md
├── MARGINAL-COSTING.md
├── ACTIVITY-BASED-COSTING.md
├── TIME-DRIVEN-ABC.md
├── JOB-COSTING.md
├── PROCESS-COSTING.md
├── PRODUCT-COSTING.md
├── SERVICE-COSTING.md
├── CONTRACT-COSTING.md
├── PROJECT-COSTING.md
├── STANDARD-COSTING.md
├── TARGET-COSTING.md
├── LIFECYCLE-COSTING.md
├── THROUGHPUT-COSTING.md
├── JOINT-COSTING.md
├── HYBRID-COSTING.md
├── CAPACITY-COSTING.md
├── MATERIAL-COSTING.md
├── LABOUR-COSTING.md
├── INVENTORY-COSTING.md
├── WORK-IN-PROGRESS.md
├── EQUIVALENT-UNITS.md
├── ENVIRONMENTAL-COSTING.md
├── SOCIAL-COSTING.md
├── VARIANCE-ANALYSIS.md
├── CVP-ANALYSIS.md
├── PRICING-ANALYSIS.md
├── PROFITABILITY.md
├── DECISION-SUPPORT.md
├── COST-OPTIMISATION.md
├── COST-FORECASTING.md
├── COST-CONTROL.md
├── COST-RECONCILIATION.md
├── CONTINUOUS-REPORTING.md
├── INDUSTRY-PROFILES.md
├── PUBLIC-SECTOR-COSTING.md
├── MULTI-CURRENCY-COSTING.md
├── PRECISION-POLICY.md
├── CALCULATION-CRATE-INTEGRATION.md
├── ACCOUNTING-INTEGRATION.md
├── LEDGER-INTEGRATION.md
├── INVENTORY-INTEGRATION.md
├── ACTUARIAL-INTEGRATION.md
├── SECURITY-MODEL.md
├── CONCURRENCY-MODEL.md
├── IDEMPOTENCY.md
├── RECOVERY-MODEL.md
├── OFFLINE-MODEL.md
├── DISTRIBUTED-MODEL.md
├── FEDERATION.md
├── INTEROPERABILITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

Every individual implementation file shall receive a corresponding design contract defining its purpose, responsibilities, dependencies, algorithms, invariants, errors, security, resource requirements, concurrency, recovery, tests and freeze criteria.

### 100\. Implementation sequence

| Phase | Implementation                                    |
| ----- | ------------------------------------------------- |
| 1     | Complete source and consumer inspection           |
| 2     | Reconcile Costing and Cost Accounting ownership   |
| 3     | Establish canonical costing identities            |
| 4     | Correct fixed-limit retrieval                     |
| 5     | Reconcile monetary and quantity precision         |
| 6     | Correct duplicate target-costing implementations  |
| 7     | Correct ABC calculation defects                   |
| 8     | Implement cost objects                            |
| 9     | Implement cost elements and classifications       |
| 10    | Implement cost centres                            |
| 11    | Implement cost pools                              |
| 12    | Implement cost drivers                            |
| 13    | Implement authoritative cost capture              |
| 14    | Implement cost accumulation                       |
| 15    | Implement exact allocation                        |
| 16    | Expand basis apportionment                        |
| 17    | Expand overhead absorption                        |
| 18    | Expand absorption costing                         |
| 19    | Integrate marginal costing                        |
| 20    | Implement ABC lifecycle                           |
| 21    | Implement time-driven ABC                         |
| 22    | Strengthen job costing                            |
| 23    | Implement process costing                         |
| 24    | Expand product costing                            |
| 25    | Implement service costing                         |
| 26    | Implement batch and contract costing              |
| 27    | Implement project costing                         |
| 28    | Implement standard costing                        |
| 29    | Implement actual and normal costing               |
| 30    | Integrate budgeted costing                        |
| 31    | Implement target costing lifecycle                |
| 32    | Implement lifecycle costing                       |
| 33    | Implement throughput and lean costing             |
| 34    | Implement joint and hybrid costing                |
| 35    | Implement resource and capacity costing           |
| 36    | Integrate materials and labour                    |
| 37    | Integrate equipment and energy                    |
| 38    | Integrate inventory and production                |
| 39    | Implement work-in-progress costing                |
| 40    | Implement comprehensive variance management       |
| 41    | Strengthen CVP analysis                           |
| 42    | Expand price reduction analysis                   |
| 43    | Implement profitability analysis                  |
| 44    | Implement management decision support             |
| 45    | Integrate optimisation and forecasting            |
| 46    | Implement cost control                            |
| 47    | Implement environmental and social costing        |
| 48    | Implement industry profiles                       |
| 49    | Implement public-sector costing                   |
| 50    | Implement multi-currency costing                  |
| 51    | Integrate Accounting and Ledger infrastructure    |
| 52    | Implement continuous cost reconciliation          |
| 53    | Implement evidence and historical reconstruction  |
| 54    | Implement concurrency and idempotency             |
| 55    | Implement recovery                                |
| 56    | Implement offline-first operation                 |
| 57    | Implement synchronisation and federation          |
| 58    | Migrate existing records                          |
| 59    | Verify compatibility                              |
| 60    | Execute end-to-end correctness and security tests |
| 61    | Verify production performance                     |

Every implementation phase shall deliver working, tested functionality rather than placeholders.

### 101\. Production acceptance requirements

### Production acceptance checklist

0/37

Safe Rust enforcement

Exact monetary arithmetic

Dimensionally correct quantities and rates

Complete cost source traceability

No duplicate cost capture

Exact allocation conservation

Explicit unallocated costs

No arbitrary fixed retrieval limits

Versioned costing methodologies

Versioned cost standards

Correct overhead absorption

Correct activity-based costing

Correct job costing

Correct process costing

Correct equivalent-unit calculations

Correct variance reconciliation

Typed CVP feasibility results

Multi-currency costing

Historical reproducibility

Continuous cost reporting

Provisional and final cost separation

Accounting integration

Ledger reconciliation

Inventory reconciliation

Payroll integration

Budgeting integration

Actuarial integration

Cross-Book isolation

Concurrent update protection

Idempotent operations

Recoverable interrupted allocations

Offline-first calculations

Dynamic resource management

Independent audit evidence

No duplicate calculation engine

No duplication of Ledger Core

Passing end-to-end tests

Proposed acceptance criteria. None are marked as verified by this design exercise.

### 102\. D4 readiness assessment

| Requirement                                       | Status                           |
| ------------------------------------------------- | -------------------------------- |
| Actual repository accessed                        | Completed                        |
| Current commit pinned                             | Completed                        |
| Complete Costing directory inventory              | Completed                        |
| Cargo manifest inspected                          | Completed                        |
| Public module interface inspected                 | Completed                        |
| All eight functional modules sampled              | Completed                        |
| Cost Accounting calculation directory inventoried | Completed                        |
| Relevant calculation modules sampled              | Completed                        |
| Ledger Core public interface inspected            | Completed                        |
| Existing architectural weaknesses identified      | Completed for inspected portions |
| Comprehensive architecture                        | Drafted                          |
| Expanded nested directory structure               | Drafted                          |
| Domain boundaries                                 | Drafted                          |
| Migration strategy                                | Drafted                          |
| Complete line-by-line source inspection           | Outstanding                      |
| Complete consumer inspection                      | Outstanding                      |
| Complete dependency reconciliation                | Outstanding                      |
| Complete AGENTS.md reconciliation                 | Outstanding                      |
| Individual file implementation contracts          | Outstanding                      |
| Formal threat modelling                           | Outstanding                      |
| Mathematical conformance verification             | Outstanding                      |
| D4 freeze approval                                | Outstanding                      |

### 103\. Repository verification limitations

This design is grounded in the actual repository at commit:

```text
4274bbe551c44df525cd612f89503071c75b678f
```

I inspected:

* The complete Costing directory inventory.

* The complete Cargo manifest and `lib.rs`.

* The opening 2,200 characters of all eight functional Costing modules.

* An additional portion of Job Costing.

* The complete Cost Accounting calculation directory inventory.

* Selected portions of its ABC, target costing and job costing implementations.

* The complete Ledger Core public interface.

The remaining source bodies, every consumer, full workspace dependency graph and complete repository governance requirements have not been inspected in this turn.

The proposed directory names, interfaces, migration phases and architectural boundaries are design decisions requiring reconciliation before freezing.

No repository files have been modified, no tests have been executed, and D4 readiness has not yet been established.

### 104\. Final architectural decision

Retain both existing crates:

```text
rust/crates/domains/costing/
```

```text
rust/crates/calculations/cost_accounting/
```

Retain their existing package identities:

```text
vimbai_service_costing
vimbai_cost_accounting
```

Strengthen their separation.

| Component                    | Fundamental question                                       |
| ---------------------------- | ---------------------------------------------------------- |
| Cost Accounting calculations | How is the cost mathematically calculated?                 |
| Costing                      | What incurred the cost, and where should it be attributed? |
| Budgeting                    | What resources are planned and authorised?                 |
| Accounting                   | How should the cost be financially recognised?             |
| Ledger Core                  | Is the financial record valid and intact?                  |
| Risk                         | What uncertainty affects the cost?                         |
| Compliance                   | What requirements govern the costing treatment?            |
| Audit                        | Does independent evidence support the result?              |
| Intelligence                 | How can costs and resource efficiency be improved?         |

Vimbai Costing shall become universal, continuous, exact, historically reproducible and independently verifiable cost management infrastructure, capable of costing anything that consumes economic resources, from an individual household activity to the operations of an entire sovereign government, without duplicating Accounting, Ledger Core, Cost Accounting calculations or any other authoritative Vimbai crate.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 098 reconciliation.** Keep independent cost evidence and verified accounting effects separate from float estimates, costing recommendations and calculation compatibility defaults. See [xtask companion coverage](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

**Batch 090 implementation handoff reconciliation.** Use verified original allocation for eligible recovery; do not assume all returned units are saleable. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Qualify USD5.75 from independent source layer evidence; pricing alone cannot establish cost. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 083 implementation handoff reconciliation.** Qualify parts and labor independently; the maintenance order does not become another costing job. See [operation contracts](../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Delegate exact numerical treatment under explicit synthetic allocation policy; keep immutable inputs, direct and overhead components, and independent approval stages. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Reuse exact component and apportionment contracts without making Costing authoritative for physical movements or financial posting. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Confirm original stock issue layer provenance and exact eligible costs separately from selling price, invoice and recognized COGS. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Same-Book relocation preserves original source cost layer and native currency when proven. Lost evidence does not justify new valuation or use of average or latest replacement price. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Qualify distinct original cost evidence before using exact USD5 in the fixture. Stock adjustment amount is not derived from latest selling price or inferred from quantity. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Split valuation by independently qualified receipt lots, exact basis, versioned freight and discounts. Unknown components never default to zero. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Qualified cost recovery references exact original issue layer; missing original cost stays incomplete. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Daily margin uses separately approved compatible sales and cost source coverage; gross and separately adjusted measures cannot be conflated. Missing layer cost, incomplete shipment and unknown exchange rate do not become zero. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** Preserve cost-layer source, exact accepted quantities, effective basis and partial coverage. A sale price, supplier proposal or physical quantity alone is not a qualified cost or Ledger posting. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Require exact source layer, amounts, currencies and residual assignment before cost migration. Quantity parity without historical cost receipt or qualified policy is only quantity evidence. Changed costing method cannot rewrite old posted results. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 113 reconciliation.** Qualify COGS and stock valuation by exact admitted owner cut and original layer evidence, not prices or takings alone. See [depth review](../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md).


## Implementation upgrade

Canonical expansion must preserve basis_apportionment legacy outputs and six-place stored amount compatibility, while exposing the qualified allocation evidence separately. Do not promote an unqualified missing basis to an observed zero row or retire the flat owner before every proposed child and receipt path passes exact parity.

## Proposed acceptance (NotRun)

Replay an owner-scoped USD100.000001 pool under the old and proposed interfaces; compare exact legacy wire values and stable destination IDs plus separately typed new coverage metadata. Give a qualified all-zero basis and require the full unassigned balance; remove one basis observation and demand incomplete evidence without a synthetic allocation or effect.
