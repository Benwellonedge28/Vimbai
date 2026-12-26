**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI — Universal Departmental Management and Responsibility Accounting Infrastructure

### DEPARTMENTAL-DESIGN.md

| Specification                   | Definition                                                                                |
| ------------------------------- | ----------------------------------------------------------------------------------------- |
| Repository                      | Benwellonedge28/Vimbai                                                                    |
| Proposed target directory       | rust/crates/domains/departmental/                                                         |
| Proposed package                | vimbai_service_departmental                                                               |
| Architectural layer             | Business domain                                                                           |
| Implementation language         | Safe Rust                                                                                 |
| Target readiness                | D4                                                                                        |
| Architecture                    | Modular, deterministic, concurrent, resilient and extensible                              |
| Deployment                      | Offline-first, local, self-hosted, distributed and federated                              |
| Operational authority           | Departmental administration, responsibility structures and interdepartmental coordination |
| Financial recognition authority | Accounting                                                                                |
| Financial posting authority     | Ledger Core                                                                               |
| Scalability                     | Small organisations to multinational institutions and governments                         |
| Document status                 | Proposed architecture                                                                     |

I am using `departmental/` as the proposed canonical directory name because your request mentions both `departmental/` and `department/`. There should not be two separate crates for these responsibilities.

### Part I — Repository inspection

### 1\. Repository baseline

I accessed the actual Vimbai repository through the Mukandara Repository Manager.

The inspected commit is:

```text
f5d30741f63b4b406821ef330a00e52f0ae90d27
```

[View the pinned repository](https://github.com/Benwellonedge28/Vimbai/tree/f5d30741f63b4b406821ef330a00e52f0ae90d27/rust/crates/domains)

The business domain inventory contains 341 entries.

An important existing component has already been identified:

```text
rust/crates/domains/accounting/src/departments.rs
```

This file contains 48,192 bytes of existing Rust source.

Consequently, the Departmental design must expand and reconcile existing departmental functionality rather than introduce an independent, competing departmental accounting system.

The separation between departmental operational administration and departmental financial accounting is fundamental to this design.

### 2\. Verified existing departmental implementation

All four pages of the business domain inventory have been inspected.

Neither `domains/departmental/` nor `domains/department/` currently exists at the pinned commit.

However, departmental functionality already exists within Accounting.

### 2.1 Existing source responsibilities

The existing `accounting/src/departments.rs` implements or documents:

* Department creation, retrieval, listing and updating.

* Department hierarchies.

* Departmental cost and revenue centre references.

* Manager assignments.

* Allocation rules and cost pools.

* Departmental cost allocation.

* Interdepartmental billing and approval.

* Departmental financial summaries.

* Departmental performance reports.

* Department comparisons and cost distribution reports.

The implementation already uses `vimbai_common::Money`, `BookScope`, `Graph` and `Records`.

[Inspect the existing departmental source](https://github.com/Benwellonedge28/Vimbai/blob/f5d30741f63b4b406821ef330a00e52f0ae90d27/rust/crates/domains/accounting/src/departments.rs).

### 2.2 Existing persistent record types

The inspected source references the following existing record kinds:

```text
DEPARTMENT
DEPARTMENT_ALLOCATION
DEPARTMENT_ALLOCATION_RULE
DEPARTMENT_COST_POOL
DEPARTMENT_FINANCIALS
INTER_DEPARTMENT_BILL
```

These records must be migrated or reconciled with their appropriate authoritative owners. They must not simply be recreated under different names.

### 2.3 Existing weaknesses requiring correction

The existing source explicitly documents several legacy behaviours that must not be carried into the expanded architecture.

| Existing behaviour                                    | Required correction                                                      |
| ----------------------------------------------------- | ------------------------------------------------------------------------ |
| Fixed 1,000-record retrieval limit                    | Complete cursor-based retrieval and scoped filtering                     |
| Department update deletes and recreates the record    | Stable identity and atomic revision-based updates                        |
| Hierarchy traversal bounded by retrieved record count | Explicit cycle detection and complete hierarchy validation               |
| Cost pool inclusion list ignored                      | Enforce authorised inclusion and exclusion criteria                      |
| Headcount allocation distributes equally              | Use authoritative headcount or FTE evidence                              |
| Expense allocation can distribute equally             | Use actual eligible expense evidence                                     |
| Missing revenue treated as zero                       | Distinguish missing evidence from confirmed zero                         |
| Repeated allocation replaces previous results         | Versioned allocation runs and controlled corrections                     |
| Cost pool closes even when nothing is allocated       | Explicit completion and reconciliation requirements                      |
| Budget variance calculated against revenue            | Compare like-for-like budget and actual measures                         |
| Missing budget variance defaults to zero              | Represent unavailable or incomplete variance                             |
| Hardcoded performance thresholds                      | Configurable, effective-dated performance policies                       |
| Bill approval returns a journal proposal              | Preserve separation between approval and ledger commitment               |
| Generated DEPT- expense account proposal              | Separate department identity from chart-of-accounts structure            |
| Monetary ratios converted to floating point           | Prevent lossy ratios from determining authoritative monetary allocations |

The existing implementation is valuable, but these documented behaviours demonstrate why simply moving `departments.rs` into a new crate would be insufficient.

### 2.4 Existing department fields

The current department creation operation includes:

```text
department_code
department_name
department_type
parent_department_id
manager_id
manager_name
cost_center_code
revenue_center_code
status
budget_id
account_code
created_at
updated_at
```

These fields form the migration baseline.

The expanded design shall preserve existing department identities and historical references while introducing typed relationships, effective-dated assignments, validated responsibility structures and explicit authority boundaries.

### 3\. Existing neighbouring authorities

I also inspected the opening source sections of the following files:

| Existing source                    | Relevant responsibility                                |
| ---------------------------------- | ------------------------------------------------------ |
| accounting/src/lib.rs              | Publishes the existing departmental accounting service |
| costing/src/basis_apportionment.rs | Exact cost apportionment using Money::allocate         |
| budgeting/src/budget_register.rs   | Book-scoped budgets and variance calculations          |
| AGENTS.md                          | Repository-wide engineering constitution               |

### 3.1 Costing integration

The existing Costing implementation already supports apportionment based on:

* Floor area.

* Volume.

* Asset cost.

* Net book value.

* Replacement value.

* Number of personnel.

* Number of requisitions.

It uses largest-remainder allocation to preserve the original monetary total.

Departmental must supply validated departmental allocation drivers and responsibility relationships. Costing must remain responsible for the reusable allocation arithmetic.

The existing Costing implementation also has a fixed seven-basis catalogue and a 500-record retrieval limit in its rule listing. These limitations should be addressed within Costing rather than bypassed by creating another allocation engine.

[Existing apportionment implementation](https://github.com/Benwellonedge28/Vimbai/blob/f5d30741f63b4b406821ef330a00e52f0ae90d27/rust/crates/domains/costing/src/basis_apportionment.rs).

### 3.2 Budgeting integration

The existing Budgeting implementation explicitly establishes that a budget belongs to a Book and that Accounting determines authoritative actual expenditure.

Departmental shall provide departmental responsibility dimensions, budget requirements and managerial assignments.

Budgeting shall continue to own budget definitions, approved budget amounts, forecasts and variance calculations.

### 3.3 Proposed responsibility extraction

| Existing departmental functionality     | Proposed authoritative owner |
| --------------------------------------- | ---------------------------- |
| Department registration                 | Departmental                 |
| Department identity and lifecycle       | Departmental                 |
| Department hierarchy                    | Departmental                 |
| Manager assignments                     | Departmental                 |
| Responsibility centre relationships     | Departmental                 |
| Departmental allocation driver evidence | Departmental                 |
| Cost allocation rules and calculations  | Costing                      |
| Cost pool monetary administration       | Costing                      |
| Departmental budget definitions         | Budgeting                    |
| Internal service delivery               | Departmental                 |
| Internal charge recognition             | Accounting                   |
| Departmental financial statements       | Accounting                   |
| Financial report presentation           | Reporting                    |
| Comparative statistical analysis        | Analytics                    |
| Financial posting                       | Ledger Core                  |

The existing `accounting/src/departments.rs` shall be progressively decomposed through an approved migration.

Its financial responsibilities must not be indiscriminately transferred into Departmental.

### Part II — Universal Departmental architecture

### 4\. Architectural purpose

Vimbai Departmental shall provide universal organisational subdivision, responsibility management, internal service coordination and departmental operational administration.

It shall support organisations operating through functional departments, divisions, branches, directorates, faculties, business units, service centres, operational teams and other authorised organisational subdivisions.

Its capabilities shall include:

* Departmental administration and lifecycle management.

* Hierarchical and matrix organisational structures.

* Responsibility accounting dimensions.

* Cost, revenue, profit and investment centre relationships.

* Departmental management and accountability.

* Internal service management.

* Interdepartmental requests and resource coordination.

* Shared-service administration.

* Departmental performance and operational targets.

* Departmental budgeting coordination.

* Departmental expenditure accountability.

* Organisational restructuring.

* Departmental historical reporting.

* Distributed and federated departmental operations.

* Continuous departmental financial visibility.

* Deterministic departmental intelligence.

A department must not automatically become a separate legal entity, financial Book, ledger or security tenant.

### 5\. Universal applicability

| Organisation                | Departmental applications                             |
| --------------------------- | ----------------------------------------------------- |
| Sole trader                 | Sales, operations and administration                  |
| Small business              | Purchasing, sales, finance and customer service       |
| Manufacturing               | Production, engineering, maintenance and quality      |
| Transport                   | Fleet operations, dispatch and maintenance            |
| Agriculture                 | Crops, livestock, irrigation and distribution         |
| Mining                      | Extraction, processing, engineering and safety        |
| Retail                      | Stores, purchasing, merchandising and distribution    |
| Banking                     | Treasury, operations, lending and compliance          |
| Insurance                   | Underwriting, claims and actuarial services           |
| Healthcare                  | Clinical departments, laboratories and administration |
| Education                   | Faculties, schools, libraries and administration      |
| Government                  | Ministries, directorates and public service units     |
| Non-profit                  | Programmes, fundraising and administration            |
| Community                   | Committees, services and community projects           |
| International organisations | Regional offices and functional departments           |
| Technology                  | Engineering, infrastructure, research and support     |
| Hospitality                 | Accommodation, food services and housekeeping         |

Departmental structures shall be optional for Books that do not require them.

A small sole trader must not be forced to configure an enterprise organisational hierarchy before recording a transaction.

### 6\. Organisational architecture

Organisation

Legal and institutional authority

Operations division

Production

Maintenance

Logistics

Corporate division

Finance

Human resources

Procurement

Shared responsibility dimensions

Cost centres · Profit centres · Projects · Locations · Programmes

This hierarchy is illustrative. Vimbai shall support arbitrary practical nesting, multiple roots where authorised, matrix relationships and independently versioned reporting structures.

### 7\. Authority boundaries

| Responsibility                          | Authoritative owner                       |
| --------------------------------------- | ----------------------------------------- |
| Legal organisation identity             | Existing organisation authority           |
| Book identity and ownership             | Existing Book authority                   |
| Department identity                     | Departmental                              |
| Department hierarchy                    | Departmental                              |
| Department mandates                     | Departmental                              |
| Department management assignments       | Departmental                              |
| Departmental operational responsibility | Departmental                              |
| Employee identity                       | Authoritative personnel/identity services |
| Employee remuneration                   | Payroll                                   |
| Access decisions                        | Identity, RBAC, ABAC and Security         |
| Departmental service requirements       | Departmental                              |
| General-purpose task execution          | Workflow and Automation                   |
| Departmental cost allocation            | Costing                                   |
| Budget calculation and control          | Budgeting                                 |
| Financial recognition                   | Accounting                                |
| Financial posting integrity             | Ledger Core                               |
| Ledger reconciliation                   | Ledger Services                           |
| Asset ownership and financial lifecycle | Assets                                    |
| Stock quantities and movements          | Inventory                                 |
| Project execution                       | Projects                                  |
| Equipment maintenance                   | Maintenance                               |
| Procurement execution                   | Procurement                               |
| Executed acquisitions                   | Purchases                                 |
| Financial report distribution           | Reporting                                 |
| General analytical models               | Analytics                                 |
| Enterprise risk                         | Risk                                      |
| Regulatory compliance                   | Compliance                                |
| Independent audit                       | Audit                                     |

Application shall coordinate cross-domain operations through approved contracts.

Departmental must not become an unrestricted orchestration layer that bypasses the responsibilities of neighbouring domains.

### Part III — Complete proposed directory architecture

### 8\. Master directory structure

```text
rust/crates/domains/departmental/
├── Cargo.toml
├── README.md
├── DEPARTMENTAL-DESIGN.md
├── DEPARTMENTAL-CONTRACT.md
├── DEPARTMENTAL-INVARIANTS.md
├── DEPARTMENTAL-INTEGRATION.md
├── DEPARTMENTAL-SECURITY.md
├── DEPARTMENTAL-MIGRATION.md
├── DEPARTMENTAL-VERIFICATION.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── policies/
│   ├── profiles/
│   ├── classifications/
│   ├── departments/
│   ├── registry/
│   ├── hierarchy/
│   ├── organisational_structures/
│   ├── relationships/
│   ├── mandates/
│   ├── governance/
│   ├── management/
│   ├── delegation/
│   ├── membership/
│   ├── workforce/
│   ├── responsibility_centres/
│   ├── responsibility_dimensions/
│   ├── cost_centres/
│   ├── revenue_centres/
│   ├── profit_centres/
│   ├── investment_centres/
│   ├── service_centres/
│   ├── branches/
│   ├── divisions/
│   ├── business_units/
│   ├── operational_units/
│   ├── functional_units/
│   ├── regional_units/
│   ├── committees/
│   ├── departmental_planning/
│   ├── objectives/
│   ├── targets/
│   ├── capacity/
│   ├── resource_coordination/
│   ├── resource_assignments/
│   ├── asset_assignments/
│   ├── inventory_assignments/
│   ├── facilities/
│   ├── internal_services/
│   ├── service_catalogue/
│   ├── service_requests/
│   ├── service_delivery/
│   ├── service_agreements/
│   ├── shared_services/
│   ├── interdepartmental/
│   ├── internal_charging/
│   ├── transfer_pricing/
│   ├── allocation_drivers/
│   ├── cost_pool_coordination/
│   ├── budget_coordination/
│   ├── expenditure_controls/
│   ├── revenue_attribution/
│   ├── financial_dimensions/
│   ├── financial_references/
│   ├── accountability/
│   ├── performance/
│   ├── benchmarking/
│   ├── scorecards/
│   ├── departmental_economics/
│   ├── actuarial_integration/
│   ├── sustainability/
│   ├── restructuring/
│   ├── succession/
│   ├── lifecycle/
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
│   ├── compatibility/
│   ├── migration/
│   ├── performance_engineering/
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

This is the proposed mature architecture, not the current repository structure.

Directories shall be introduced when their substantive implementations are required. Empty modules, placeholder functions and duplicated infrastructure shall not be introduced merely to reproduce the directory tree.

### Part IV — Domain foundations

### 9\. Foundation

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── revisions.rs
├── errors.rs
├── results.rs
├── invariants.rs
├── effective_dates.rs
├── validity_intervals.rs
├── provenance.rs
├── authority_receipts.rs
└── validation.rs
```

Common shall remain authoritative for shared identifiers, monetary representations, currencies, measurement units, dates and reusable mathematical types.

Departmental-specific types shall enforce organisational and departmental invariants.

Department codes, names and reporting positions must remain distinct from immutable department identities.

### 10\. Operational context

```text
src/context/
├── mod.rs
├── book.rs
├── organisation.rs
├── department.rs
├── legal_entity_reference.rs
├── operating_entity_reference.rs
├── jurisdiction.rs
├── actor.rs
├── authority_evidence.rs
├── reporting_context.rs
├── effective_context.rs
├── departmental_context.rs
└── validation.rs
```

Every departmental operation shall occur within an authorised Book and applicable organisation context.

An organisation operating several Books may associate departments with those Books through approved relationships. Such relationships must not weaken Book isolation.

### 11\. Departmental policies

```text
src/policies/
├── mod.rs
├── policy_definition.rs
├── policy_registry.rs
├── policy_revision.rs
├── policy_resolution.rs
├── effective_policy.rs
├── department_creation_policy.rs
├── hierarchy_policy.rs
├── management_policy.rs
├── delegation_policy.rs
├── membership_policy.rs
├── resource_assignment_policy.rs
├── internal_service_policy.rs
├── allocation_driver_policy.rs
├── performance_policy.rs
├── restructuring_policy.rs
├── closure_policy.rs
├── offline_policy.rs
└── validation.rs
```

Departmental policies shall be versioned, effective-dated, traceable and configurable.

A policy revision must not silently change the historical interpretation of an authorised departmental operation.

### 12\. Organisational profiles

```text
src/profiles/
├── mod.rs
├── definition.rs
├── registry.rs
├── applicability.rs
├── resolution.rs
├── small_organisation/
│   ├── mod.rs
│   └── requirements.rs
├── enterprise/
│   ├── mod.rs
│   └── requirements.rs
├── multinational/
│   ├── mod.rs
│   └── requirements.rs
├── public_sector/
│   ├── mod.rs
│   └── requirements.rs
├── nonprofit/
│   ├── mod.rs
│   └── requirements.rs
├── community/
│   ├── mod.rs
│   └── requirements.rs
└── validation.rs
```

Profiles shall determine applicable departmental capabilities without introducing independent departmental engines.

### 13\. Classifications

```text
src/classifications/
├── mod.rs
├── department_classification.rs
├── organisational_unit_classification.rs
├── responsibility_classification.rs
├── functional_classification.rs
├── service_classification.rs
├── management_classification.rs
├── operational_classification.rs
├── relationship_classification.rs
└── validation.rs
```

Classification definitions shall reuse Common Classification infrastructure.

No fixed enumeration shall limit the types of departments an organisation may establish.

### Part V — Department identity and registration

### 14\. Department aggregate

```text
src/departments/
├── mod.rs
├── department.rs
├── department_identity.rs
├── department_code.rs
├── department_name.rs
├── department_description.rs
├── department_revision.rs
├── department_type.rs
├── department_status.rs
├── department_scope.rs
├── department_creation.rs
├── department_activation.rs
├── department_update.rs
├── department_suspension.rs
├── department_reactivation.rs
├── department_closure.rs
├── department_archival.rs
└── verification.rs
```

The department aggregate shall establish the authoritative operational identity of a department.

Department creation must not automatically create a financial account, budget, employee record or separate ledger.

Those operations require their respective authoritative services.

### 15\. Department registry

```text
src/registry/
├── mod.rs
├── department_registry.rs
├── registration.rs
├── registration_validation.rs
├── identity_resolution.rs
├── code_uniqueness.rs
├── code_namespace.rs
├── historical_alias.rs
├── external_identifier.rs
├── duplicate_detection.rs
├── registry_history.rs
├── registry_search.rs
└── verification.rs
```

Department codes shall be unique within an explicitly defined namespace.

A department may change its code or name without losing its identity.

Historical aliases shall remain resolvable for audit, migration and reporting purposes.

### Part VI — Organisational structures

### 16\. Department hierarchy

```text
src/hierarchy/
├── mod.rs
├── hierarchy.rs
├── hierarchy_identity.rs
├── hierarchy_revision.rs
├── hierarchy_node.rs
├── hierarchy_edge.rs
├── parent_assignment.rs
├── child_assignment.rs
├── ancestor_resolution.rs
├── descendant_resolution.rs
├── root_resolution.rs
├── subtree.rs
├── subtree_transfer.rs
├── cycle_detection.rs
├── orphan_detection.rs
├── hierarchy_snapshot.rs
├── hierarchy_history.rs
└── verification.rs
```

The hierarchy shall support arbitrary practical nesting without hardcoded business-depth limits.

Cycle detection must be explicit. A hierarchy containing a circular relationship shall be rejected rather than silently truncated.

### 17\. Organisational structure models

```text
src/organisational_structures/
├── mod.rs
├── structure.rs
├── structure_revision.rs
├── structure_registry.rs
├── functional/
│   ├── mod.rs
│   ├── functional_structure.rs
│   └── functional_assignment.rs
├── divisional/
│   ├── mod.rs
│   ├── divisional_structure.rs
│   └── divisional_assignment.rs
├── geographic/
│   ├── mod.rs
│   ├── geographic_structure.rs
│   └── regional_assignment.rs
├── matrix/
│   ├── mod.rs
│   ├── matrix_structure.rs
│   ├── functional_reporting.rs
│   ├── operational_reporting.rs
│   └── conflicting_authority.rs
├── project_oriented/
│   ├── mod.rs
│   ├── project_reference.rs
│   └── temporary_assignment.rs
├── networked/
│   ├── mod.rs
│   ├── network_relationship.rs
│   └── coordination_reference.rs
├── hybrid/
│   ├── mod.rs
│   └── structure_composition.rs
└── verification.rs
```

Different organisational structures may coexist.

For example, a multinational organisation may have a geographic hierarchy for operational management, a functional hierarchy for professional supervision and a financial responsibility hierarchy for management reporting.

These structures must not be collapsed into a single ambiguous `parent_department_id`.

### 18\. Departmental relationships

```text
src/relationships/
├── mod.rs
├── relationship.rs
├── relationship_type.rs
├── relationship_revision.rs
├── administrative_relationship.rs
├── functional_relationship.rs
├── operational_relationship.rs
├── financial_responsibility_relationship.rs
├── service_provider_relationship.rs
├── supervisory_relationship.rs
├── collaborative_relationship.rs
├── dependency_relationship.rs
├── relationship_validity.rs
└── verification.rs
```

Relationships shall preserve their meaning, scope and effective dates.

A functional reporting relationship must not automatically grant financial approval authority.

### 19\. Matrix management

Illustrative matrix structure with independent functional, operational and project responsibilities.

Conflicting managerial instructions shall be resolved through applicable authority policies and approved escalation procedures.

### Part VII — Departmental governance and management

### 20\. Department mandates

```text
src/mandates/
├── mod.rs
├── department_mandate.rs
├── mandate_revision.rs
├── institutional_purpose.rs
├── functional_scope.rs
├── operational_scope.rs
├── responsibility_definition.rs
├── service_obligation.rs
├── prohibited_activity.rs
├── mandate_approval.rs
├── mandate_activation.rs
└── verification.rs
```

A mandate defines why a department exists, its responsibilities, authorised scope and expected services.

Mandates shall remain effective-dated and independently traceable.

### 21\. Departmental governance

```text
src/governance/
├── mod.rs
├── governance_profile.rs
├── governance_requirement.rs
├── management_structure.rs
├── oversight_reference.rs
├── reserved_authority.rs
├── decision_requirement.rs
├── decision_record.rs
├── escalation_requirement.rs
├── accountability_requirement.rs
├── governance_review.rs
└── verification.rs
```

Departmental governance shall remain subordinate to the organisation's governing authority.

It must not create an alternative organisation constitution.

### 22\. Department management

```text
src/management/
├── mod.rs
├── management_position.rs
├── manager_reference.rs
├── manager_assignment.rs
├── deputy_assignment.rs
├── acting_assignment.rs
├── temporary_assignment.rs
├── management_scope.rs
├── appointment_evidence.rs
├── assignment_validity.rs
├── assignment_termination.rs
├── management_history.rs
└── verification.rs
```

The existing `manager_id` and `manager_name` fields shall be reconciled into authoritative manager references and effective-dated assignments.

Manager names may be presented through projections but must not become a second personnel identity registry.

### 23\. Delegation

```text
src/delegation/
├── mod.rs
├── delegation_requirement.rs
├── delegated_responsibility.rs
├── delegation_scope.rs
├── delegation_reference.rs
├── delegation_validity.rs
├── financial_authority_reference.rs
├── operational_authority_reference.rs
├── delegation_expiry.rs
├── delegation_revocation.rs
├── delegation_history.rs
└── verification.rs
```

Departmental defines the business scope of delegated responsibility.

Identity, RBAC, ABAC and Security shall establish whether the actor possesses the applicable authority.

### 24\. Membership

```text
src/membership/
├── mod.rs
├── member_reference.rs
├── membership.rs
├── membership_revision.rs
├── primary_membership.rs
├── secondary_membership.rs
├── temporary_membership.rs
├── fractional_assignment.rs
├── membership_transfer.rs
├── membership_termination.rs
├── membership_history.rs
└── verification.rs
```

An individual may participate in several departments.

Membership must not automatically imply access to every departmental financial record.

### Part VIII — Workforce and responsibility management

### 25\. Departmental workforce

```text
src/workforce/
├── mod.rs
├── personnel_reference.rs
├── position_reference.rs
├── workforce_assignment.rs
├── staffing_requirement.rs
├── staffing_capacity.rs
├── vacancy_reference.rs
├── headcount_evidence.rs
├── full_time_equivalent_evidence.rs
├── working_time_reference.rs
├── competence_reference.rs
├── workforce_distribution.rs
├── workforce_transfer.rs
├── workforce_cost_reference.rs
└── reconciliation.rs
```

Departmental shall manage departmental assignments and staffing requirements.

It must not implement another employee master, recruitment engine, attendance system or payroll engine.

Headcount and full-time-equivalent evidence may support allocation and departmental capacity planning.

### Part IX — Responsibility accounting

### 26\. Responsibility centres

```text
src/responsibility_centres/
├── mod.rs
├── responsibility_centre.rs
├── centre_identity.rs
├── centre_revision.rs
├── centre_classification.rs
├── centre_assignment.rs
├── responsibility_scope.rs
├── accountable_manager.rs
├── controllability_policy.rs
├── financial_dimension_reference.rs
├── centre_activation.rs
├── centre_retirement.rs
└── verification.rs
```

A responsibility centre represents an organisational unit whose management is accountable for defined operational or financial outcomes.

| Centre type                     | Primary responsibility                     |
| ------------------------------- | ------------------------------------------ |
| Cost centre                     | Controllable expenditure                   |
| Revenue centre                  | Revenue generation                         |
| Profit centre                   | Revenue and attributable costs             |
| Investment centre               | Financial performance and capital employed |
| Service centre                  | Internal service delivery                  |
| Discretionary expense centre    | Approved expenditure and service outcomes  |
| Programme responsibility centre | Programme delivery and assigned resources  |

One department may have several responsibility centre assignments. Several departments may also contribute to a common responsibility centre.

### 27\. Responsibility dimensions

```text
src/responsibility_dimensions/
├── mod.rs
├── dimension_definition.rs
├── dimension_identity.rs
├── dimension_revision.rs
├── dimension_value.rs
├── dimension_assignment.rs
├── dimension_hierarchy.rs
├── dimension_combination.rs
├── dimension_applicability.rs
├── dimension_validity.rs
├── dimension_mapping.rs
├── historical_dimension.rs
└── verification.rs
```

Responsibility dimensions shall support departmental analysis alongside other authorised dimensions, including:

* Projects.

* Locations.

* Programmes.

* Products and services.

* Funds.

* Business units.

* Cost objects.

* Operating segments.

Departmental shall own its responsibility dimension semantics, not an independent universal multidimensional database.

### 28\. Cost centres

```text
src/cost_centres/
├── mod.rs
├── cost_centre.rs
├── cost_centre_identity.rs
├── department_assignment.rs
├── cost_responsibility_scope.rs
├── controllable_cost_reference.rs
├── uncontrollable_cost_reference.rs
├── direct_cost_reference.rs
├── indirect_cost_reference.rs
├── allocation_driver_reference.rs
├── costing_reference.rs
├── cost_centre_history.rs
└── reconciliation.rs
```

Departmental shall define cost responsibility.

Costing shall calculate authoritative cost allocations.

A cost centre must not be confused with an expense account. An expense account describes the financial nature of expenditure, while a cost centre identifies where responsibility for that expenditure belongs.

### 29\. Revenue centres

```text
src/revenue_centres/
├── mod.rs
├── revenue_centre.rs
├── revenue_centre_identity.rs
├── department_assignment.rs
├── revenue_responsibility_scope.rs
├── sales_reference.rs
├── revenue_attribution_policy.rs
├── recognised_revenue_reference.rs
├── revenue_target_reference.rs
├── revenue_centre_history.rs
└── reconciliation.rs
```

Revenue centres shall consume recognised revenue evidence from Accounting.

Sales shall retain authority over commercial sales operations.

### 30\. Profit centres

```text
src/profit_centres/
├── mod.rs
├── profit_centre.rs
├── profit_centre_identity.rs
├── department_assignment.rs
├── revenue_responsibility.rs
├── cost_responsibility.rs
├── contribution_reference.rs
├── operating_profit_reference.rs
├── controllable_profit_reference.rs
├── allocated_overhead_reference.rs
├── profit_target_reference.rs
└── reconciliation.rs
```

Profit centres shall distinguish direct contribution, controllable profit and profit after applicable overhead allocation.

They must not calculate a competing authoritative income statement.

### 31\. Investment centres

```text
src/investment_centres/
├── mod.rs
├── investment_centre.rs
├── investment_centre_identity.rs
├── department_assignment.rs
├── capital_responsibility.rs
├── capital_employed_reference.rs
├── asset_assignment_reference.rs
├── investment_budget_reference.rs
├── return_on_investment_reference.rs
├── residual_income_reference.rs
├── economic_value_reference.rs
└── reconciliation.rs
```

Finance, Assets, Accounting and approved calculation components shall provide investment performance measurements.

Departmental shall establish which management unit is accountable for the investment.

### 32\. Service centres

```text
src/service_centres/
├── mod.rs
├── service_centre.rs
├── service_centre_identity.rs
├── department_assignment.rs
├── service_scope.rs
├── beneficiary_assignment.rs
├── service_capacity.rs
├── service_cost_reference.rs
├── service_quality_reference.rs
├── service_performance.rs
└── reconciliation.rs
```

Examples include information technology, maintenance, human resources, security, administration and shared finance services.

### Part X — Organisational subdivisions

### 33\. Branches

```text
src/branches/
├── mod.rs
├── branch_profile.rs
├── branch_reference.rs
├── branch_department_assignment.rs
├── branch_management_reference.rs
├── geographic_reference.rs
├── operating_scope.rs
├── branch_book_reference.rs
├── branch_responsibility.rs
└── verification.rs
```

A branch may be represented as an organisational subdivision or reference a separately administered legal establishment.

Departmental must not independently decide legal entity status or Book ownership.

### 34\. Divisions

```text
src/divisions/
├── mod.rs
├── division_profile.rs
├── division_reference.rs
├── division_department_assignment.rs
├── division_scope.rs
├── division_management.rs
├── division_responsibility.rs
├── division_hierarchy.rs
└── verification.rs
```

### 35\. Business units

```text
src/business_units/
├── mod.rs
├── business_unit_profile.rs
├── business_unit_reference.rs
├── business_unit_scope.rs
├── department_assignment.rs
├── product_reference.rs
├── service_reference.rs
├── market_reference.rs
├── responsibility_centre_reference.rs
├── operating_segment_reference.rs
└── verification.rs
```

An internal business unit must not automatically be classified as an IFRS 8 operating segment. Accounting shall determine applicable financial reporting classifications.

### 36\. Operational units

```text
src/operational_units/
├── mod.rs
├── operational_unit.rs
├── operational_scope.rs
├── operational_assignment.rs
├── operational_dependency.rs
├── capacity_reference.rs
├── operating_schedule_reference.rs
├── service_requirement.rs
└── verification.rs
```

### 37\. Functional units

```text
src/functional_units/
├── mod.rs
├── functional_unit.rs
├── functional_scope.rs
├── functional_assignment.rs
├── professional_responsibility.rs
├── functional_supervision.rs
├── cross_department_function.rs
└── verification.rs
```

### 38\. Regional units

```text
src/regional_units/
├── mod.rs
├── regional_unit.rs
├── region_reference.rs
├── jurisdiction_reference.rs
├── regional_scope.rs
├── regional_department_assignment.rs
├── regional_management.rs
├── regional_reporting.rs
└── verification.rs
```

### 39\. Committees

```text
src/committees/
├── mod.rs
├── committee_reference.rs
├── committee_mandate.rs
├── departmental_representation.rs
├── member_assignment.rs
├── responsibility_reference.rs
├── decision_reference.rs
├── temporary_committee.rs
└── verification.rs
```

These subdivision modules shall reuse the common organisational unit and relationship models. They must not each implement independent registration, identity, hierarchy and persistence engines.

### Part XI — Departmental planning

### 40\. Departmental plans

```text
src/departmental_planning/
├── mod.rs
├── departmental_plan.rs
├── plan_revision.rs
├── planning_context.rs
├── planning_horizon.rs
├── operational_plan.rs
├── strategic_plan_reference.rs
├── resource_plan_reference.rs
├── workforce_plan_reference.rs
├── budget_plan_reference.rs
├── service_plan.rs
├── dependency_plan.rs
├── plan_approval.rs
├── plan_activation.rs
├── plan_review.rs
└── verification.rs
```

Departmental plans shall coordinate the department's responsibilities without duplicating project plans, financial forecasts or workforce administration.

### 41\. Objectives

```text
src/objectives/
├── mod.rs
├── objective.rs
├── objective_identity.rs
├── objective_revision.rs
├── strategic_objective_reference.rs
├── operational_objective.rs
├── financial_objective_reference.rs
├── objective_assignment.rs
├── objective_dependency.rs
├── objective_progress.rs
├── objective_review.rs
└── verification.rs
```

### 42\. Targets

```text
src/targets/
├── mod.rs
├── target_definition.rs
├── target_revision.rs
├── target_measure.rs
├── target_period.rs
├── target_baseline.rs
├── financial_target_reference.rs
├── operational_target.rs
├── service_target.rs
├── quality_target.rs
├── sustainability_target_reference.rs
├── target_tolerance.rs
├── target_achievement.rs
└── verification.rs
```

Targets shall preserve the measurement definition, applicable period, baseline, source and responsible department.

### 43\. Capacity management

```text
src/capacity/
├── mod.rs
├── capacity_definition.rs
├── capacity_measurement.rs
├── workforce_capacity_reference.rs
├── equipment_capacity_reference.rs
├── service_capacity.rs
├── available_capacity.rs
├── committed_capacity.rs
├── unused_capacity.rs
├── capacity_shortage.rs
├── capacity_conflict.rs
├── capacity_forecast_reference.rs
└── verification.rs
```

Capacity may be measured through labour hours, service requests, equipment hours, available space or other applicable units.

Manufacturing, Maintenance and other operational domains shall remain authoritative for their respective technical capacity measurements.

### Part XII — Departmental resource management

### 44\. Resource coordination

```text
src/resource_coordination/
├── mod.rs
├── resource_requirement.rs
├── resource_request.rs
├── resource_availability_reference.rs
├── resource_priority.rs
├── resource_conflict.rs
├── resource_sharing.rs
├── resource_transfer_request.rs
├── resource_release.rs
├── resource_receipt.rs
└── reconciliation.rs
```

### 45\. Resource assignments

```text
src/resource_assignments/
├── mod.rs
├── resource_assignment.rs
├── assignment_revision.rs
├── exclusive_assignment.rs
├── shared_assignment.rs
├── fractional_assignment.rs
├── temporary_assignment.rs
├── assignment_validity.rs
├── assignment_transfer.rs
├── assignment_history.rs
└── verification.rs
```

The same resource may serve multiple departments under explicitly authorised shared or fractional assignments.

Exclusive resource assignments must not overlap incompatibly.

### 46\. Asset assignments

```text
src/asset_assignments/
├── mod.rs
├── asset_reference.rs
├── asset_custodian_reference.rs
├── departmental_asset_assignment.rs
├── shared_asset_assignment.rs
├── asset_usage_evidence.rs
├── asset_transfer_request.rs
├── asset_transfer_confirmation.rs
├── maintenance_responsibility_reference.rs
├── depreciation_allocation_reference.rs
├── asset_assignment_history.rs
└── reconciliation.rs
```

Assets shall remain authoritative for the financial asset register.

Maintenance shall remain authoritative for technical equipment condition and maintenance execution.

### 47\. Inventory assignments

```text
src/inventory_assignments/
├── mod.rs
├── inventory_location_reference.rs
├── departmental_stock_responsibility.rs
├── stock_requirement.rs
├── stock_reservation_reference.rs
├── stock_issue_reference.rs
├── stock_transfer_reference.rs
├── stock_return_reference.rs
├── consumption_evidence.rs
└── reconciliation.rs
```

Departmental shall not maintain independent stock balances.

### 48\. Facilities

```text
src/facilities/
├── mod.rs
├── facility_reference.rs
├── departmental_space_assignment.rs
├── shared_space_assignment.rs
├── floor_area_evidence.rs
├── facility_usage_evidence.rs
├── utility_consumption_reference.rs
├── facility_service_requirement.rs
├── facility_maintenance_reference.rs
└── reconciliation.rs
```

Facilities evidence may support departmental cost allocation without creating another facilities or property register.

### Part XIII — Internal services

### 49\. Internal service management

```text
src/internal_services/
├── mod.rs
├── internal_service.rs
├── service_identity.rs
├── service_revision.rs
├── provider_department.rs
├── beneficiary_department.rs
├── service_scope.rs
├── service_eligibility.rs
├── service_requirement.rs
├── service_capacity.rs
├── service_availability.rs
├── service_activation.rs
├── service_retirement.rs
└── verification.rs
```

Internal services shall allow one department to provide services to another department without requiring an external commercial sale.

Examples include:

| Provider       | Beneficiary          | Internal service         |
| -------------- | -------------------- | ------------------------ |
| Maintenance    | Production           | Equipment servicing      |
| IT             | Finance              | Software support         |
| Logistics      | Sales                | Distribution             |
| Administration | All departments      | Administrative services  |
| Procurement    | Manufacturing        | Acquisition coordination |
| Laboratory     | Clinical departments | Testing                  |
| Engineering    | Projects             | Technical design         |

The operational execution of each service remains within the appropriate domain.

### 50\. Internal service catalogue

```text
src/service_catalogue/
├── mod.rs
├── catalogue_reference.rs
├── internal_service_definition.rs
├── service_classification.rs
├── service_unit.rs
├── service_scope.rs
├── provider_assignment.rs
├── beneficiary_eligibility.rs
├── service_level_reference.rs
├── charge_policy_reference.rs
├── service_revision.rs
└── validation.rs
```

The existing Catalogue design shall remain the authority for general product and service definitions.

Departmental shall define internal service availability, departmental providers and beneficiary relationships.

### 51\. Service requests

```text
src/service_requests/
├── mod.rs
├── service_request.rs
├── request_identity.rs
├── request_revision.rs
├── requesting_department.rs
├── provider_department.rs
├── service_reference.rs
├── requested_quantity.rs
├── requested_completion.rs
├── priority.rs
├── duplicate_request.rs
├── request_acceptance.rs
├── request_rejection.rs
├── request_cancellation.rs
└── verification.rs
```

### 52\. Service delivery

```text
src/service_delivery/
├── mod.rs
├── delivery_reference.rs
├── delivery_scope.rs
├── execution_reference.rs
├── delivered_quantity.rs
├── delivery_evidence.rs
├── partial_delivery.rs
├── service_acceptance.rs
├── service_rejection.rs
├── service_dispute.rs
├── corrective_requirement.rs
├── delivery_completion.rs
└── reconciliation.rs
```

A service request shall not become a duplicate maintenance work order, manufacturing order or project task.

### 53\. Service agreements

```text
src/service_agreements/
├── mod.rs
├── agreement_reference.rs
├── provider_reference.rs
├── beneficiary_reference.rs
├── service_level_requirement.rs
├── response_time_requirement.rs
├── completion_requirement.rs
├── quality_requirement.rs
├── service_level_evidence.rs
├── service_breach_reference.rs
└── reconciliation.rs
```

Contracts shall remain authoritative for contractual agreements where applicable.

Internal departmental service commitments may be represented through departmental policies without incorrectly treating every internal relationship as a legal contract.

### 54\. Shared services

```text
src/shared_services/
├── mod.rs
├── shared_service_definition.rs
├── provider_assignment.rs
├── beneficiary_registry.rs
├── shared_capacity.rs
├── service_consumption_evidence.rs
├── service_usage_driver.rs
├── service_cost_pool_reference.rs
├── allocation_requirement.rs
├── service_performance.rs
└── reconciliation.rs
```

Shared-service infrastructure shall support centralised services across several departments and authorised organisations.

Cross-organisation services require additional contractual, financial and security authority.

### Part XIV — Interdepartmental operations

### 55\. Interdepartmental coordination

```text
src/interdepartmental/
├── mod.rs
├── operation_identity.rs
├── operation_revision.rs
├── originating_department.rs
├── receiving_department.rs
├── operation_scope.rs
├── internal_request.rs
├── internal_service_reference.rs
├── resource_transfer_reference.rs
├── operation_acceptance.rs
├── operation_dispute.rs
├── operation_completion.rs
├── authority_receipts.rs
└── reconciliation.rs
```

### 55.1 Interdepartmental operation lifecycle

* Originating department creates a request.

* Receiving department validates scope and capacity.

* Applicable authority and budget requirements are checked.

* Responsible operational domain executes the work.

* Delivery or resource movement is confirmed.

* Costing determines applicable internal costs.

* Accounting determines any required financial effects.

* Authority receipts are reconciled.

* Departmental operation is closed.

### 56\. Internal charging

```text
src/internal_charging/
├── mod.rs
├── internal_charge_requirement.rs
├── internal_charge_identity.rs
├── internal_charge_revision.rs
├── provider_department.rs
├── beneficiary_department.rs
├── service_delivery_reference.rs
├── charge_basis_reference.rs
├── charge_calculation_reference.rs
├── charge_approval_requirement.rs
├── charge_dispute.rs
├── charge_adjustment_request.rs
├── accounting_receipt.rs
├── commitment_status.rs
└── reconciliation.rs
```

The existing `INTER_DEPARTMENT_BILL` records shall be reconciled with this architecture.

Internal charging must distinguish:

| Operation                   | Treatment                                                      |
| --------------------------- | -------------------------------------------------------------- |
| Internal cost allocation    | Reassign applicable cost responsibility                        |
| Internal service charge     | Recognise an approved management charge                        |
| Resource transfer           | Transfer resource custody or responsibility                    |
| Intercompany transaction    | Refer to the appropriate intercompany accounting pathway       |
| External commercial service | Refer to the relevant sales, invoicing and accounting pathways |

An internal service charge between departments of the same legal entity must not artificially inflate external revenue, expenses, assets or liabilities.

### 57\. Transfer pricing integration

```text
src/transfer_pricing/
├── mod.rs
├── transfer_context.rs
├── transfer_policy_reference.rs
├── internal_service_reference.rs
├── cost_based_reference.rs
├── market_based_reference.rs
├── negotiated_price_reference.rs
├── standard_cost_reference.rs
├── dual_pricing_reference.rs
├── comparable_transaction_reference.rs
├── jurisdiction_reference.rs
├── tax_assessment_reference.rs
├── approval_evidence.rs
└── reconciliation.rs
```

Departmental shall support managerial transfer-pricing requirements without duplicating Costing, Finance, Taxation or intercompany accounting.

Cross-border related-party transfer pricing requires the appropriate legal, tax and accounting assessment.

### Part XV — Departmental cost allocation

### 58\. Allocation drivers

```text
src/allocation_drivers/
├── mod.rs
├── driver_definition.rs
├── driver_identity.rs
├── driver_revision.rs
├── driver_registry.rs
├── driver_applicability.rs
├── driver_observation.rs
├── driver_measurement_period.rs
├── driver_source.rs
├── driver_quality.rs
├── headcount/
│   ├── mod.rs
│   ├── headcount_evidence.rs
│   └── fte_evidence.rs
├── labour/
│   ├── mod.rs
│   ├── labour_hours.rs
│   └── service_hours.rs
├── facilities/
│   ├── mod.rs
│   ├── floor_area.rs
│   └── occupancy.rs
├── equipment/
│   ├── mod.rs
│   ├── machine_hours.rs
│   └── equipment_usage.rs
├── consumption/
│   ├── mod.rs
│   ├── electricity_usage.rs
│   ├── water_usage.rs
│   └── material_usage.rs
├── transactions/
│   ├── mod.rs
│   ├── transaction_count.rs
│   └── service_request_count.rs
├── financial/
│   ├── mod.rs
│   ├── revenue_reference.rs
│   ├── expenditure_reference.rs
│   └── asset_value_reference.rs
├── custom/
│   ├── mod.rs
│   ├── custom_driver_definition.rs
│   └── validated_driver_evidence.rs
├── missing_driver_evidence.rs
└── verification.rs
```

Allocation drivers shall represent actual, validated evidence.

Headcount-based allocation must not become equal allocation merely because personnel evidence is unavailable.

An explicitly approved equal-allocation policy remains permissible.

### 59\. Cost pool coordination

```text
src/cost_pool_coordination/
├── mod.rs
├── cost_pool_reference.rs
├── cost_pool_scope.rs
├── source_department_reference.rs
├── beneficiary_department_reference.rs
├── inclusion_requirements.rs
├── exclusion_requirements.rs
├── allocation_driver_reference.rs
├── allocation_rule_reference.rs
├── allocation_run_request.rs
├── allocation_run_reference.rs
├── allocation_result_reference.rs
├── unallocated_cost_reference.rs
├── allocation_correction_request.rs
└── reconciliation.rs
```

Costing shall own the authoritative monetary pool, allocation rule calculation and allocation results.

Departmental shall provide eligible departmental populations, responsibility relationships and allocation driver evidence.

### 60\. Supported allocation methodologies

| Method                             | Application                                               |
| ---------------------------------- | --------------------------------------------------------- |
| Direct allocation                  | Allocate directly to beneficiary departments              |
| Step-down allocation               | Allocate service department costs in an approved sequence |
| Reciprocal allocation              | Account for mutual services between service departments   |
| Activity-based costing             | Allocate according to activities consumed                 |
| Time-driven activity-based costing | Allocate according to time and capacity requirements      |
| Standard cost allocation           | Allocate using approved standard rates                    |
| Actual cost allocation             | Allocate using recognised actual costs                    |
| Dual-rate allocation               | Distinguish fixed and variable cost responsibility        |
| Multiple-driver allocation         | Use several validated allocation drivers                  |
| Custom approved allocation         | Apply authorised and reproducible allocation definitions  |

These calculation methodologies belong within Costing and approved shared calculation components.

Departmental shall not implement duplicate algorithms.

### 61\. Illustrative departmental allocation

Assume an administration department incurs $12,000 in eligible shared expenditure.

The approved allocation driver is actual departmental headcount.

### Departmental cost allocation simulator

Shared cost pool (USD)

Production headcount

50

Sales headcount

30

Logistics headcount

20

Allocated expenditure

Production

$6,000.00

50.00% of eligible headcount

Sales

$3,600.00

30.00% of eligible headcount

Logistics

$2,400.00

20.00% of eligible headcount

Total allocated

### $12,000.00

Unallocated

### $0.00

Reset illustration

The illustration uses cents and simplified browser arithmetic. Production allocation must use the authoritative exact monetary implementation and applicable Vimbai precision policy.

The sum of allocated and unallocated amounts must equal the original eligible cost pool.

### Part XVI — Departmental budgeting and expenditure

### 62\. Budget coordination

```text
src/budget_coordination/
├── mod.rs
├── departmental_budget_requirement.rs
├── budget_reference.rs
├── budget_revision_reference.rs
├── budget_responsibility_assignment.rs
├── operating_budget_reference.rs
├── capital_budget_reference.rs
├── workforce_budget_reference.rs
├── procurement_budget_reference.rs
├── maintenance_budget_reference.rs
├── service_budget_reference.rs
├── budget_submission.rs
├── budget_approval_reference.rs
├── budget_transfer_request.rs
├── budget_revision_request.rs
├── forecast_reference.rs
├── variance_reference.rs
└── reconciliation.rs
```

Budgeting shall own approved budget amounts, revisions, forecasts and appropriation control.

Departmental shall establish responsibility for those budgets.

### 63\. Expenditure controls

```text
src/expenditure_controls/
├── mod.rs
├── expenditure_requirement.rs
├── expenditure_authority.rs
├── spending_limit_reference.rs
├── approval_threshold_reference.rs
├── available_budget_reference.rs
├── commitment_reference.rs
├── encumbrance_reference.rs
├── expenditure_exception.rs
├── emergency_expenditure_reference.rs
├── expenditure_approval_reference.rs
└── verification.rs
```

Expenditure controls shall consider authorised budget availability and applicable financial approval requirements.

A department's local projection of available budget must not independently authorise spending.

### 64\. Departmental budget variance

### Departmental expenditure illustration

Approved budget ($)

Actual expenditure ($)

Budget utilisation

87.50%

Expenditure variance

### $12,500.00

Favourable expenditure variance

An underspent budget is not automatically evidence of good departmental performance. The department may have failed to deliver required services.

Revenue variance and expenditure variance shall be evaluated separately under their applicable definitions.

### Part XVII — Financial responsibility integration

### 65\. Revenue attribution

```text
src/revenue_attribution/
├── mod.rs
├── attribution_requirement.rs
├── attribution_policy_reference.rs
├── originating_department.rs
├── contributing_department.rs
├── beneficiary_department.rs
├── recognised_revenue_reference.rs
├── shared_revenue_requirement.rs
├── attribution_result_reference.rs
├── attribution_correction_request.rs
└── reconciliation.rs
```

Departmental attribution must not independently create recognised revenue.

Where several departments contribute to a sale, the attribution policy shall prevent double-counting in organisation-wide totals.

### 66\. Financial dimensions

```text
src/financial_dimensions/
├── mod.rs
├── department_dimension.rs
├── responsibility_centre_dimension.rs
├── financial_dimension_assignment.rs
├── account_reference.rs
├── chart_mapping_reference.rs
├── transaction_dimension_requirement.rs
├── dimension_validity.rs
├── dimension_combination_validation.rs
├── historical_mapping.rs
└── verification.rs
```

The preferred architecture separates financial accounts from departmental dimensions.

Illustrative transaction:

| Attribute         | Value               |
| ----------------- | ------------------- |
| Financial account | Electricity expense |
| Department        | Production          |
| Cost centre       | Production Line A   |
| Facility          | Factory 1           |
| Project           | Not applicable      |
| Amount            | USD 1,500           |

One recognised expense may possess several analytical dimensions without becoming several separate expenses.

### 67\. Financial references

```text
src/financial_references/
├── mod.rs
├── accounting_fact_reference.rs
├── recognised_revenue_reference.rs
├── recognised_expense_reference.rs
├── asset_reference.rs
├── liability_reference.rs
├── commitment_reference.rs
├── journal_reference.rs
├── ledger_commitment_receipt.rs
├── financial_snapshot_reference.rs
├── currency_context.rs
├── valuation_reference.rs
└── verification.rs
```

Departmental shall retain references to authoritative financial facts.

It must not maintain another authoritative departmental general ledger.

### 68\. Continuous financial processing

Operational transaction

Department and responsibility dimensions identified

Application

Coordinates applicable domain authorities

Costing and Budgeting

Applicable costs and budget controls

Accounting

Financial recognition and measurement

Ledger Core

Authoritative financial commitment

Departmental projections

Reconciled responsibility and performance views

Reporting

Current departmental financial statements

Departmental financial information shall become available as soon as the relevant financial effects are committed and the applicable projections are updated.

Users shall not have to wait until the end of a month or financial year to see recognised departmental results.

Historical reports must distinguish:

* Transaction effective time.

* Ledger commitment time.

* Report generation time.

* Department structure revision.

* Accounting policy revision.

* Projection freshness.

Period closure shall remain an accounting control rather than a prerequisite for ordinary departmental reporting.

### Part XVIII — Accountability and performance

### 69\. Departmental accountability

```text
src/accountability/
├── mod.rs
├── accountability_assignment.rs
├── accountable_manager.rs
├── responsibility_scope.rs
├── controllable_measure.rs
├── uncontrollable_measure.rs
├── shared_responsibility.rs
├── responsibility_exception.rs
├── accountability_evidence.rs
├── accountability_review.rs
├── accountability_history.rs
└── verification.rs
```

Managers shall be evaluated against clearly defined responsibilities.

The system must distinguish costs a manager controls from costs allocated to the department but controlled elsewhere.

### 70\. Departmental performance

```text
src/performance/
├── mod.rs
├── performance_context.rs
├── performance_definition.rs
├── performance_measure.rs
├── performance_period.rs
├── financial_performance_reference.rs
├── operational_performance.rs
├── service_performance.rs
├── resource_performance.rs
├── quality_performance_reference.rs
├── productivity_reference.rs
├── efficiency_reference.rs
├── target_comparison.rs
├── performance_exception.rs
├── performance_review.rs
└── verification.rs
```

Performance classifications must be configurable.

The existing hardcoded classifications such as `Good` and `Needs Improvement` shall be replaced by authorised performance definitions with traceable thresholds.

### 71\. Benchmarking

```text
src/benchmarking/
├── mod.rs
├── benchmarking_context.rs
├── comparable_department.rs
├── comparison_population.rs
├── comparability_requirements.rs
├── normalisation_reference.rs
├── internal_benchmark_reference.rs
├── external_benchmark_reference.rs
├── historical_benchmark_reference.rs
├── benchmark_result_reference.rs
└── verification.rs
```

Analytics shall own reusable benchmarking calculations.

Departmental shall establish comparable populations and appropriate departmental interpretation.

A hospital emergency department must not be compared directly with an administrative department using an unexplained universal profitability score.

### 72\. Scorecards

```text
src/scorecards/
├── mod.rs
├── scorecard_definition.rs
├── scorecard_revision.rs
├── financial_perspective.rs
├── operational_perspective.rs
├── service_perspective.rs
├── workforce_perspective.rs
├── sustainability_perspective.rs
├── risk_perspective.rs
├── measure_assignment.rs
├── weighting_policy.rs
├── score_reference.rs
├── scorecard_review.rs
└── verification.rs
```

Scorecards shall support configurable measurement frameworks, including balanced scorecards.

A composite score must remain explainable through its individual measurements and weighting policy.

### 73\. Departmental performance illustration

Production department

Illustrative data

Recognised revenue attributed

### $250,000

Attributed expenditure

### $180,000

Management contribution

### $70,000

Contribution margin

### 28%

### Operational targets

Production target

96%

Service delivery

92%

Quality compliance

98%

Resource efficiency

87%

Synthetic management measurements, not existing Vimbai application data.

### Part XIX — Departmental economics and actuarial integration

### 74\. Departmental economics

```text
src/departmental_economics/
├── mod.rs
├── economic_context.rs
├── departmental_cost_structure.rs
├── fixed_cost_reference.rs
├── variable_cost_reference.rs
├── marginal_cost_reference.rs
├── contribution_reference.rs
├── break_even_reference.rs
├── operating_leverage_reference.rs
├── opportunity_cost_reference.rs
├── capacity_cost_reference.rs
├── service_economics/
│   ├── mod.rs
│   ├── unit_service_cost_reference.rs
│   ├── service_demand_reference.rs
│   └── service_capacity_reference.rs
├── outsourcing/
│   ├── mod.rs
│   ├── internal_service_scenario.rs
│   ├── external_service_scenario.rs
│   └── comparison_reference.rs
├── continuation/
│   ├── mod.rs
│   ├── continuation_scenario.rs
│   ├── closure_scenario.rs
│   └── decision_reference.rs
├── investment_return_reference.rs
├── scenario_reference.rs
└── verification.rs
```

Finance and Costing shall remain responsible for authoritative financial calculations.

Departmental shall supply organisational context, responsibility relationships and operational evidence.

### 75\. Actuarial integration

```text
src/actuarial_integration/
├── mod.rs
├── departmental_exposure.rs
├── workforce_population_reference.rs
├── service_demand_observations.rs
├── operational_loss_observations.rs
├── absence_frequency_reference.rs
├── workforce_turnover_reference.rs
├── service_failure_frequency_reference.rs
├── loss_severity_reference.rs
├── benefit_obligation_reference.rs
├── pension_exposure_reference.rs
├── insurance_exposure_reference.rs
├── stochastic_cost_reference.rs
├── scenario_distribution_reference.rs
├── uncertainty_reference.rs
├── model_applicability.rs
├── model_validation_reference.rs
└── verification.rs
```

Actuarial integration may support departmental workforce exposure, operational losses, insurance cost attribution, service demand uncertainty and long-term expenditure planning.

| Application                   | Departmental purpose                    |
| ----------------------------- | --------------------------------------- |
| Frequency-severity modelling  | Operational loss exposure               |
| Workforce survival models     | Workforce continuity planning           |
| Stochastic expenditure models | Future departmental cost uncertainty    |
| Pension exposure attribution  | Departmental responsibility analysis    |
| Insurance exposure modelling  | Applicable risk and cost allocation     |
| Scenario simulation           | Capacity and service demand uncertainty |

The proposed Common Actuarial and Statistics components shall own reusable models.

Pensions and Insurance shall retain their respective domain authorities.

Departmental shall not implement independent pension valuation, insurance pricing or actuarial reserving engines.

### Part XX — Environmental sustainability

### 76\. Departmental sustainability

```text
src/sustainability/
├── mod.rs
├── sustainability_responsibility.rs
├── environmental_target_reference.rs
├── energy_consumption_reference.rs
├── water_consumption_reference.rs
├── material_consumption_reference.rs
├── waste_generation_reference.rs
├── emission_attribution_reference.rs
├── sustainability_project_reference.rs
├── environmental_cost_reference.rs
├── sustainability_performance_reference.rs
└── reconciliation.rs
```

Environmental shall remain authoritative for environmental measurement and emissions accounting.

Departmental shall establish responsibility for applicable environmental targets and resource consumption.

### Part XXI — Organisational restructuring

### 77\. Restructuring infrastructure

```text
src/restructuring/
├── mod.rs
├── restructuring_request.rs
├── restructuring_identity.rs
├── restructuring_revision.rs
├── impact_assessment.rs
├── approval_requirement.rs
├── effective_date.rs
├── rename/
│   ├── mod.rs
│   ├── rename_request.rs
│   └── historical_alias.rs
├── reparent/
│   ├── mod.rs
│   ├── reparent_request.rs
│   └── hierarchy_validation.rs
├── merge/
│   ├── mod.rs
│   ├── merger_plan.rs
│   ├── predecessor_mapping.rs
│   └── successor_mapping.rs
├── split/
│   ├── mod.rs
│   ├── split_plan.rs
│   ├── responsibility_distribution.rs
│   └── successor_mapping.rs
├── transfer/
│   ├── mod.rs
│   ├── workforce_transfer_reference.rs
│   ├── resource_transfer_reference.rs
│   └── budget_transfer_reference.rs
├── closure/
│   ├── mod.rs
│   ├── closure_plan.rs
│   ├── outstanding_obligations.rs
│   └── closure_verification.rs
├── historical_reporting_mapping.rs
├── execution_receipts.rs
└── reconciliation.rs
```

Organisational restructuring shall not rewrite historical financial transactions.

### 78\. Department merger illustration

Historical transactions remain associated with their original department identities.

The reporting infrastructure shall support both:

* Historical reporting using the structure applicable at the original transaction date.

* Restated management reporting using an explicitly approved successor mapping.

Restated management reports must be clearly identified as such.

### 79\. Succession

```text
src/succession/
├── mod.rs
├── succession_plan.rs
├── management_position_reference.rs
├── successor_reference.rs
├── acting_manager_reference.rs
├── handover_requirement.rs
├── responsibility_handover.rs
├── outstanding_operation_reference.rs
├── authority_transition_reference.rs
├── handover_evidence.rs
└── verification.rs
```

Management succession shall not automatically transfer authentication credentials or historical personal permissions.

### 80\. Department lifecycle

```text
src/lifecycle/
├── mod.rs
├── department_lifecycle.rs
├── responsibility_centre_lifecycle.rs
├── management_assignment_lifecycle.rs
├── membership_lifecycle.rs
├── service_lifecycle.rs
├── internal_operation_lifecycle.rs
├── restructuring_lifecycle.rs
├── transition.rs
├── transition_guard.rs
└── verification.rs
```

Proposed

Under review

Approved

Active

Pending closure

Closed

Archived

Suspension, reactivation, rejection and cancellation are additional controlled transitions.

Closure shall require reconciliation of applicable outstanding operations, assignments and responsibilities.

Closed departments shall remain available for historical reporting.

### Part XXII — Industry-specific departmental profiles

### 81\. Sector profiles

```text
src/sector_profiles/
├── mod.rs
├── profile_registry.rs
├── profile_requirements.rs
├── applicability.rs
├── manufacturing/
│   ├── mod.rs
│   ├── production_departments.rs
│   ├── service_departments.rs
│   └── responsibility_requirements.rs
├── transport/
│   ├── mod.rs
│   ├── fleet_operations.rs
│   ├── dispatch_departments.rs
│   └── regional_operations.rs
├── retail/
│   ├── mod.rs
│   ├── store_departments.rs
│   └── merchandising_units.rs
├── healthcare/
│   ├── mod.rs
│   ├── clinical_departments.rs
│   ├── support_departments.rs
│   └── service_responsibility.rs
├── education/
│   ├── mod.rs
│   ├── faculties.rs
│   ├── academic_departments.rs
│   └── administrative_units.rs
├── government/
│   ├── mod.rs
│   ├── directorates.rs
│   ├── administrative_units.rs
│   ├── programme_responsibility.rs
│   └── appropriation_reference.rs
├── nonprofit/
│   ├── mod.rs
│   ├── programme_departments.rs
│   ├── fundraising_departments.rs
│   └── restricted_fund_reference.rs
├── banking/
│   ├── mod.rs
│   ├── business_departments.rs
│   └── control_functions.rs
├── insurance/
│   ├── mod.rs
│   ├── underwriting_departments.rs
│   ├── claims_departments.rs
│   └── actuarial_departments.rs
├── agriculture/
│   ├── mod.rs
│   ├── agricultural_units.rs
│   └── seasonal_operations.rs
├── mining/
│   ├── mod.rs
│   ├── extraction_departments.rs
│   └── processing_departments.rs
├── hospitality/
│   ├── mod.rs
│   ├── accommodation_departments.rs
│   └── service_departments.rs
├── technology/
│   ├── mod.rs
│   ├── engineering_departments.rs
│   ├── infrastructure_departments.rs
│   └── support_departments.rs
├── community/
│   ├── mod.rs
│   ├── committee_profiles.rs
│   └── community_services.rs
└── verification.rs
```

These profiles shall be extensible through authorised reference data.

Adding a new industry or department type must not require rewriting the Departmental crate.

### Part XXIII — Controls, approvals and evidence

### 82\. Departmental controls

```text
src/controls/
├── mod.rs
├── control_definition.rs
├── department_identity_control.rs
├── hierarchy_integrity_control.rs
├── membership_control.rs
├── management_authority_control.rs
├── delegation_control.rs
├── resource_assignment_control.rs
├── duplicate_operation_control.rs
├── allocation_eligibility_control.rs
├── expenditure_authority_control.rs
├── internal_charge_control.rs
├── restructuring_control.rs
├── segregation_of_duties.rs
└── verification.rs
```

### 83\. Approvals

```text
src/approvals/
├── mod.rs
├── approval_requirement.rs
├── department_creation_approval.rs
├── hierarchy_change_approval.rs
├── manager_assignment_approval.rs
├── delegation_approval.rs
├── resource_transfer_approval.rs
├── internal_service_approval.rs
├── internal_charge_approval.rs
├── allocation_requirement_approval.rs
├── budget_request_approval.rs
├── restructuring_approval.rs
├── closure_approval.rs
├── approval_evidence.rs
└── validation.rs
```

Workflow shall remain authoritative for general approval routing and execution.

Departmental shall establish business-specific approval prerequisites.

Approval evidence shall bind to the exact operation, scope and revision being approved.

### 84\. Evidence

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── registration_evidence.rs
├── management_assignment_evidence.rs
├── membership_evidence.rs
├── hierarchy_change_evidence.rs
├── resource_assignment_evidence.rs
├── service_delivery_evidence.rs
├── allocation_driver_evidence.rs
├── financial_reference_evidence.rs
├── restructuring_evidence.rs
├── approval_evidence.rs
├── provenance.rs
├── integrity_reference.rs
└── verification.rs
```

Platform Documents shall remain responsible for applicable document storage and integrity.

Departmental shall preserve the business meaning and provenance of evidence.

### Part XXIV — Cross-domain integration

### 85\. Integration directory

```text
src/integration/
├── mod.rs
├── organisations/
│   ├── mod.rs
│   ├── organisation_reference.rs
│   └── authority_evidence.rs
├── books/
│   ├── mod.rs
│   ├── book_reference.rs
│   └── scope_validation.rs
├── accounting/
│   ├── mod.rs
│   ├── department_dimension.rs
│   ├── recognised_financial_facts.rs
│   ├── internal_charge_requirement.rs
│   ├── commitment_receipt.rs
│   └── reconciliation.rs
├── costing/
│   ├── mod.rs
│   ├── cost_centre_reference.rs
│   ├── allocation_driver_evidence.rs
│   ├── cost_pool_reference.rs
│   ├── allocation_request.rs
│   ├── allocation_receipt.rs
│   └── reconciliation.rs
├── budgeting/
│   ├── mod.rs
│   ├── budget_requirement.rs
│   ├── budget_reference.rs
│   ├── budget_transfer_request.rs
│   ├── availability_evidence.rs
│   └── reconciliation.rs
├── payroll/
│   ├── mod.rs
│   ├── personnel_reference.rs
│   ├── workforce_assignment.rs
│   ├── labour_cost_reference.rs
│   └── reconciliation.rs
├── assets/
│   ├── mod.rs
│   ├── asset_reference.rs
│   ├── custody_assignment.rs
│   └── reconciliation.rs
├── inventory/
│   ├── mod.rs
│   ├── inventory_reference.rs
│   ├── resource_issue_receipt.rs
│   └── reconciliation.rs
├── procurement/
│   ├── mod.rs
│   ├── departmental_requirement.rs
│   └── procurement_reference.rs
├── purchases/
│   ├── mod.rs
│   ├── acquisition_reference.rs
│   └── expenditure_evidence.rs
├── sales/
│   ├── mod.rs
│   ├── sales_responsibility.rs
│   └── sales_reference.rs
├── projects/
│   ├── mod.rs
│   ├── project_assignment.rs
│   └── resource_requirement.rs
├── maintenance/
│   ├── mod.rs
│   ├── service_requirement.rs
│   ├── work_order_reference.rs
│   └── completion_evidence.rs
├── manufacturing/
│   ├── mod.rs
│   ├── production_department.rs
│   ├── capacity_reference.rs
│   └── performance_evidence.rs
├── transport/
│   ├── mod.rs
│   ├── operational_department.rs
│   └── service_reference.rs
├── logistics/
│   ├── mod.rs
│   ├── distribution_responsibility.rs
│   └── service_evidence.rs
├── catalogue/
│   ├── mod.rs
│   └── service_definition_reference.rs
├── contracts/
│   ├── mod.rs
│   └── service_agreement_reference.rs
├── reporting/
│   ├── mod.rs
│   ├── reporting_dimension.rs
│   └── departmental_snapshot.rs
├── analytics/
│   ├── mod.rs
│   ├── comparison_population.rs
│   └── analysis_reference.rs
├── risk/
│   ├── mod.rs
│   └── risk_responsibility.rs
├── insurance/
│   ├── mod.rs
│   └── exposure_reference.rs
├── pensions/
│   ├── mod.rs
│   └── obligation_reference.rs
├── environmental/
│   ├── mod.rs
│   └── resource_consumption_evidence.rs
├── audit/
│   ├── mod.rs
│   └── accountability_evidence.rs
├── workflow/
│   ├── mod.rs
│   └── approval_receipt.rs
├── automation/
│   ├── mod.rs
│   └── scheduled_requirement.rs
├── security/
│   ├── mod.rs
│   └── authority_receipt.rs
├── operation_identity.rs
├── authority_receipts.rs
├── failure_semantics.rs
└── compatibility.rs
```

These modules shall contain Departmental-facing contracts, references and validation requirements.

They shall not contain implementations belonging to neighbouring crates.

### 86\. Dependency architecture

```mermaid
flowchart TD
    UI[Applications and interfaces] --> APP[Application orchestration]
    APP --> DEP[Departmental]
    APP --> COST[Costing]
    APP --> BUD[Budgeting]
    APP --> ACC[Accounting]
    APP --> OPS[Operational domains]
    DEP --> COM[Common]
    DEP --> STORE[Approved storage surface]
    ACC --> LP[Approved ledger pathway]
    LP --> LC[Ledger Core]
```

The diagram represents proposed authority relationships rather than verified Cargo dependencies.

The final dependency configuration must be reconciled with the repository's current architectural rules.

### 87\. Proposed Cargo manifest

```toml
[package]
name = "vimbai_service_departmental"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }

# Common and storage dependencies shall be
# reconciled with the existing workspace.
```

The final manifest shall reuse the repository's actual Common and storage packages.

The crate root shall enforce:

```rust
#![forbid(unsafe_code)]
```

This proposed manifest has not been compiled.

### Part XXV — Reconciliation and persistence

### 88\. Departmental reconciliation

```text
src/reconciliation/
├── mod.rs
├── department_reconciliation.rs
├── hierarchy_reconciliation.rs
├── management_reconciliation.rs
├── membership_reconciliation.rs
├── resource_reconciliation.rs
├── asset_assignment_reconciliation.rs
├── internal_service_reconciliation.rs
├── internal_charge_reconciliation.rs
├── allocation_reconciliation.rs
├── budget_reconciliation.rs
├── financial_reference_reconciliation.rs
├── restructuring_reconciliation.rs
├── discrepancy.rs
├── discrepancy_resolution.rs
└── verification.rs
```

Departmental reconciliation shall establish agreement between departmental records and the relevant authoritative services.

It must not duplicate ledger reconciliation.

### 89\. Persistence

```text
src/persistence/
├── mod.rs
├── repositories/
│   ├── mod.rs
│   ├── departments.rs
│   ├── department_revisions.rs
│   ├── hierarchy_relationships.rs
│   ├── responsibility_centres.rs
│   ├── management_assignments.rs
│   ├── memberships.rs
│   ├── resource_assignments.rs
│   ├── internal_services.rs
│   ├── service_requests.rs
│   ├── internal_operations.rs
│   ├── allocation_driver_evidence.rs
│   ├── restructuring_operations.rs
│   └── reconciliation.rs
├── transaction_requirements.rs
├── revision_control.rs
├── operation_state.rs
├── idempotency_records.rs
├── historical_snapshot_reference.rs
├── pagination.rs
└── consistency.rs
```

The approved database adapters shall remain responsible for SQLite, PostgreSQL, isolation, durability, storage transactions and database recovery.

Departmental shall define its transactional and consistency requirements.

The existing delete-and-recreate update pattern must be retired for authoritative department identities.

### 90\. Queries

```text
src/queries/
├── mod.rs
├── department_lookup.rs
├── department_search.rs
├── department_hierarchy.rs
├── ancestor_query.rs
├── descendant_query.rs
├── responsibility_centre_query.rs
├── management_history.rs
├── membership_history.rs
├── resource_assignment_query.rs
├── internal_service_query.rs
├── outstanding_operations.rs
├── allocation_driver_query.rs
├── budget_reference_query.rs
├── departmental_financial_query.rs
├── historical_snapshot.rs
├── restructuring_history.rs
└── pagination.rs
```

Queries shall support complete, scoped and paginated retrieval.

Resource protection limits shall be configurable. They must not silently truncate authoritative results.

### 91\. Projections

```text
src/projections/
├── mod.rs
├── organisation_chart.rs
├── department_directory.rs
├── management_overview.rs
├── workforce_overview.rs
├── responsibility_centre_overview.rs
├── resource_overview.rs
├── internal_service_overview.rs
├── departmental_budget_overview.rs
├── departmental_financial_overview.rs
├── performance_overview.rs
├── restructuring_overview.rs
├── projection_watermark.rs
├── projection_freshness.rs
└── rebuild.rs
```

Projections must be reconstructable from authoritative records and approved financial facts.

A stale projection shall not be used as evidence that a financial operation has committed.

### Part XXVI — Departmental metrics and intelligence

### 92\. Metrics

```text
src/metrics/
├── mod.rs
├── metric_definition.rs
├── metric_context.rs
├── headcount_reference.rs
├── fte_reference.rs
├── labour_utilisation.rs
├── capacity_utilisation.rs
├── service_delivery_metrics.rs
├── service_quality_metrics.rs
├── internal_service_backlog.rs
├── budget_utilisation_reference.rs
├── expenditure_variance_reference.rs
├── contribution_margin_reference.rs
├── cost_efficiency_reference.rs
├── resource_efficiency.rs
├── responsibility_coverage.rs
└── verification.rs
```

| Metric                   | Purpose                                                         |
| ------------------------ | --------------------------------------------------------------- |
| Headcount                | Number of applicable personnel                                  |
| FTE                      | Equivalent workforce capacity                                   |
| Labour utilisation       | Actual labour usage relative to defined capacity                |
| Service completion rate  | Completed services relative to applicable requirements          |
| Budget utilisation       | Recognised expenditure relative to applicable budget            |
| Cost per service unit    | Attributable cost relative to service output                    |
| Contribution margin      | Applicable contribution relative to revenue                     |
| Resource utilisation     | Resource usage relative to available capacity                   |
| Internal service backlog | Outstanding departmental service requirements                   |
| Responsibility coverage  | Assigned responsibilities relative to required responsibilities |

All metrics shall preserve their definitions, scope, measurement period and provenance.

Undefined ratios must not silently become zero.

### 93\. Departmental intelligence

```text
src/intelligence/
├── mod.rs
├── intelligence_context.rs
├── excessive_expenditure_signals.rs
├── budget_variance_signals.rs
├── resource_shortage_signals.rs
├── unused_capacity_signals.rs
├── service_backlog_signals.rs
├── recurring_service_failure_signals.rs
├── allocation_anomaly_signals.rs
├── overlapping_responsibility_signals.rs
├── unassigned_responsibility_signals.rs
├── management_vacancy_signals.rs
├── hierarchy_anomaly_signals.rs
├── performance_deterioration_signals.rs
├── shared_service_opportunity.rs
├── restructuring_opportunity.rs
├── recommendation_context.rs
├── recommendation_explanation.rs
├── recommendation_validation.rs
└── feedback.rs
```

Departmental intelligence shall operate through deterministic rules, validated evidence and approved analytical models without mandatory AI.

It may identify:

* Departments repeatedly exceeding budgets.

* Departments consuming resources without delivering expected services.

* Unassigned organisational responsibilities.

* Conflicting managerial assignments.

* Excessive internal service backlogs.

* Abnormal allocation results.

* Unused operational capacity.

* Opportunities for shared services.

* Departments requiring management review.

Recommendations shall not automatically authorise restructuring, workforce reductions, expenditure or financial adjustments.

### Part XXVII — Domain events

### 94\. Departmental events

```text
src/events/
├── mod.rs
├── definitions.rs
├── envelope_reference.rs
├── department_events.rs
├── hierarchy_events.rs
├── management_events.rs
├── membership_events.rs
├── responsibility_centre_events.rs
├── resource_assignment_events.rs
├── internal_service_events.rs
├── internal_operation_events.rs
├── allocation_driver_events.rs
├── budget_coordination_events.rs
├── restructuring_events.rs
├── reconciliation_events.rs
├── event_version.rs
└── validation.rs
```

Proposed event names:

```text
departmental.department.created
departmental.department.activated
departmental.department.updated
departmental.department.suspended
departmental.department.closed

departmental.hierarchy.changed
departmental.manager.assigned
departmental.manager.released
departmental.membership.assigned
departmental.membership.transferred

departmental.responsibility.assigned
departmental.resource.assigned
departmental.resource.transferred

departmental.service.requested
departmental.service.accepted
departmental.service.delivered
departmental.service.disputed

departmental.internal_charge.requested
departmental.internal_charge.reconciled

departmental.allocation_driver.recorded
departmental.allocation.requested
departmental.allocation.reconciled

departmental.restructuring.approved
departmental.restructuring.completed
departmental.operation.reconciled
```

Platform Events shall own event transport and delivery infrastructure.

Repeated delivery must not duplicate department creation, resource transfers, allocations or financial commitments.

### Part XXVIII — Offline-first operation

### 95\. Offline infrastructure

```text
src/offline/
├── mod.rs
├── capabilities.rs
├── local_authority.rs
├── delegated_authority.rs
├── cached_department_registry.rs
├── cached_hierarchy.rs
├── cached_management_assignments.rs
├── cached_responsibility_dimensions.rs
├── offline_service_request.rs
├── offline_service_evidence.rs
├── offline_resource_assignment.rs
├── offline_driver_observation.rs
├── pending_operations.rs
├── authority_expiry.rs
├── offline_restrictions.rs
└── verification.rs
```

| Operation                               | Offline treatment                                      |
| --------------------------------------- | ------------------------------------------------------ |
| View cached department hierarchy        | Permitted under applicable access policy               |
| Record departmental observations        | Permitted                                              |
| Create internal service requests        | Permitted locally or pending confirmation              |
| Record service delivery evidence        | Permitted under applicable authority                   |
| Assign locally controlled resources     | Requires local authority                               |
| Transfer centrally controlled resources | Requires delegated or remote authority                 |
| Change departmental hierarchy           | Requires applicable authoritative revision control     |
| Approve internal charges                | Requires valid financial authority                     |
| Commit local financial effects          | Permitted through the authoritative local Book pathway |
| Confirm remote financial effects        | Requires authoritative remote receipts                 |

Offline-first shall not mean unrestricted offline authority.

### 96\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── department_revision_exchange.rs
├── hierarchy_revision_exchange.rs
├── management_assignment_exchange.rs
├── membership_exchange.rs
├── responsibility_dimension_exchange.rs
├── resource_assignment_exchange.rs
├── service_request_exchange.rs
├── service_delivery_exchange.rs
├── allocation_driver_exchange.rs
├── authority_receipt_exchange.rs
├── dependency_tracking.rs
├── conflict_classification.rs
├── conflict_resolution.rs
└── verification.rs
```

Last-write-wins must not silently resolve conflicting hierarchy changes, management assignments, exclusive resource assignments or financial responsibility mappings.

### Part XXIX — Concurrency and distributed operation

### 97\. Concurrency

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_control.rs
├── operation_preconditions.rs
├── department_identity_claim.rs
├── department_code_claim.rs
├── hierarchy_change_claim.rs
├── management_assignment_claim.rs
├── exclusive_resource_claim.rs
├── service_operation_claim.rs
├── restructuring_claim.rs
├── conflict_detection.rs
└── verification.rs
```

Concurrent operations shall be controlled at the appropriate aggregate or relationship scope.

A department update must not require locking every department within an organisation.

Hierarchy changes involving multiple nodes require sufficient transactional protection to prevent cycles arising from concurrent operations.

### 98\. Distributed departmental operation

```text
src/distributed/
├── mod.rs
├── organisation_partition.rs
├── department_partition.rs
├── regional_partition.rs
├── authority_assignment.rs
├── remote_department_reference.rs
├── cross_department_coordination.rs
├── distributed_resource_reference.rs
├── coordination_state.rs
├── partial_failure.rs
└── reconciliation.rs
```

Organisation coordination

Authoritative relationships and policies

Region A

Operational

Region B

Local authorised operation

Region C

Operational

Failure in one region shall not automatically disable unrelated authorised operations.

Runtime and approved platform infrastructure shall remain responsible for distributed execution, transport, scheduling and resource management.

### 99\. Federation

```text
src/federation/
├── mod.rs
├── participant_reference.rs
├── organisation_reference.rs
├── external_department_reference.rs
├── shared_service_agreement_reference.rs
├── shared_resource_reference.rs
├── external_service_request.rs
├── external_delivery_evidence.rs
├── external_authority.rs
├── trust_evidence.rs
├── selective_disclosure.rs
└── reconciliation.rs
```

Federated participants shall retain independent ownership of their Books, departments, records and financial effects.

A shared-service agreement shall not grant unrestricted access to another organisation's departmental records.

### Part XXX — Resilience and recovery

### 100\. Resilience

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── interrupted_operation.rs
├── connectivity_failure.rs
├── power_interruption.rs
├── storage_failure_reference.rs
├── unavailable_authority.rs
├── incomplete_financial_evidence.rs
├── degraded_operation.rs
├── retry_eligibility.rs
├── failure_isolation.rs
└── continuity.rs
```

### 101\. Recovery

```text
src/recovery/
├── mod.rs
├── interrupted_department_creation.rs
├── interrupted_hierarchy_change.rs
├── interrupted_management_assignment.rs
├── interrupted_resource_transfer.rs
├── interrupted_service_operation.rs
├── interrupted_internal_charge.rs
├── interrupted_allocation_request.rs
├── interrupted_restructuring.rs
├── missing_authority_receipt.rs
├── unknown_operation_outcome.rs
├── orphaned_operation.rs
├── compensation_request.rs
├── replay_validation.rs
├── projection_rebuild.rs
├── reconciliation_recovery.rs
└── recovery_verification.rs
```

### 101.1 Recovery scenario

Assume a department requests an internal allocation of $10,000.

Costing completes the allocation and Accounting commits its applicable financial effects. Before Departmental receives the confirmation, the device loses power.

On restart, Departmental shall:

* Recover the original operation identity.

* Identify the operation as having an unresolved outcome.

* Query the relevant authoritative services.

* Recover the original allocation and financial receipts.

* Reconcile the departmental operation.

* Update the applicable projections.

It must not create another $10,000 allocation simply because its local status remains pending.

Cross-authority operations shall use durable coordination state. Where a shared atomic transaction is unavailable, the system shall not claim distributed atomicity.

### Part XXXI — Security, privacy and compliance

### 102\. Departmental security

```text
src/security/
├── mod.rs
├── operation_permissions.rs
├── department_access.rs
├── hierarchy_access.rs
├── management_authority.rs
├── membership_authority.rs
├── financial_dimension_authority.rs
├── resource_assignment_authority.rs
├── internal_service_authority.rs
├── internal_charge_authority.rs
├── restructuring_authority.rs
├── segregation_of_duties.rs
├── external_evidence_validation.rs
├── replay_protection_requirements.rs
└── security_evidence.rs
```

Identity, RBAC, ABAC and Security shall provide authoritative access decisions.

Departmental shall define business-specific permission requirements.

A manager of one department shall not automatically receive access to every department within the same organisation.

### 103\. Privacy

```text
src/privacy/
├── mod.rs
├── departmental_information_classification.rs
├── workforce_information.rs
├── management_information.rs
├── confidential_budget_reference.rs
├── confidential_performance_reference.rs
├── sensitive_structure_information.rs
├── selective_disclosure.rs
├── redaction_requirements.rs
├── aggregation_privacy.rs
├── retention_reference.rs
└── export_validation.rs
```

Departmental information may reveal confidential expenditure, organisational restructuring, workforce distribution and institutional strategies.

Access and reporting must preserve applicable privacy and confidentiality requirements.

### 104\. Compliance

```text
src/compliance/
├── mod.rs
├── jurisdiction_reference.rs
├── governance_requirement_reference.rs
├── accounting_requirement_reference.rs
├── segment_reporting_reference.rs
├── appropriation_requirement_reference.rs
├── restricted_fund_reference.rs
├── labour_requirement_reference.rs
├── tax_requirement_reference.rs
├── internal_control_requirement.rs
├── documentation_requirements.rs
├── retention_requirements.rs
└── compliance_evidence.rs
```

Potential alignment targets include:

| Framework                      | Relevant subject                           |
| ------------------------------ | ------------------------------------------ |
| IFRS 8                         | Operating segment reporting                |
| IAS 1 / IFRS 18, as applicable | Financial statement presentation           |
| IAS 24                         | Applicable related-party disclosures       |
| IPSAS 18                       | Public-sector segment reporting            |
| IPSAS 24                       | Applicable budget information presentation |
| COSO                           | Internal control                           |
| ISO 9001                       | Quality management                         |
| ISO 31000                      | Risk management                            |
| ISO 37301                      | Compliance management                      |
| ISO 27001                      | Information security management            |

These are potential alignment targets, not established certifications.

The applicable edition, jurisdiction, entity type and effective date must be determined by the relevant Standards, Accounting and Compliance authorities.

### Part XXXII — Interoperability and migration

### 105\. Interoperability

```text
src/interoperability/
├── mod.rs
├── organisation_unit_mapping.rs
├── department_mapping.rs
├── hierarchy_mapping.rs
├── management_mapping.rs
├── responsibility_centre_mapping.rs
├── cost_centre_mapping.rs
├── financial_dimension_mapping.rs
├── membership_mapping.rs
├── service_mapping.rs
├── resource_assignment_mapping.rs
├── compatibility.rs
└── validation.rs
```

Departmental shall support migration and integration with existing ERP, accounting, human resources and organisational administration systems.

Platform Integrations shall own external connectors and transport protocols.

### 106\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_department_contract.rs
├── legacy_department_fields.rs
├── legacy_hierarchy_mapping.rs
├── legacy_allocation_reference.rs
├── legacy_internal_bill_reference.rs
├── legacy_financial_summary_reference.rs
├── contract_version.rs
├── compatibility_validation.rs
└── deprecation.rs
```

Existing departmental API consumers shall be identified before any compatibility surface is retired.

Compatibility routing must not introduce prohibited sibling-domain dependencies.

### 107\. Migration from existing Accounting implementation

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── migration_checkpoint.rs
├── legacy_department_mapping.rs
├── legacy_identity_preservation.rs
├── legacy_hierarchy_validation.rs
├── manager_reference_mapping.rs
├── responsibility_centre_mapping.rs
├── financial_account_mapping.rs
├── allocation_rule_mapping.rs
├── cost_pool_mapping.rs
├── allocation_history_mapping.rs
├── internal_bill_mapping.rs
├── financial_summary_mapping.rs
├── duplicate_detection.rs
├── migration_validation.rs
├── cutover_verification.rs
└── reconciliation.rs
```

### 107.1 Existing record reconciliation

| Existing record            | Proposed migration treatment                                                            |
| -------------------------- | --------------------------------------------------------------------------------------- |
| DEPARTMENT                 | Preserve identity and migrate operational authority to Departmental                     |
| DEPARTMENT_ALLOCATION_RULE | Reconcile with Costing rules                                                            |
| DEPARTMENT_COST_POOL       | Reconcile with Costing pools                                                            |
| DEPARTMENT_ALLOCATION      | Preserve historical allocation evidence and reconcile with Costing                      |
| DEPARTMENT_FINANCIALS      | Determine whether records are authoritative facts or derived summaries before migration |
| INTER_DEPARTMENT_BILL      | Separate internal service and charge administration from financial recognition          |

### 107.2 Existing field reconciliation

| Existing field       | Proposed treatment                 |
| -------------------- | ---------------------------------- |
| department_code      | Effective-dated code and namespace |
| department_name      | Effective-dated name               |
| department_type      | Extensible classification          |
| parent_department_id | Versioned hierarchy relationship   |
| manager_id           | Authoritative manager reference    |
| manager_name         | Derived display information        |
| cost_center_code     | Responsibility centre reference    |
| revenue_center_code  | Revenue centre reference           |
| status               | Validated lifecycle state          |
| budget_id            | Versioned budget relationship      |
| account_code         | Approved financial account mapping |
| created_at           | Preserved creation evidence        |
| updated_at           | Revision and recording evidence    |

### 107.3 Migration requirements

Migration shall preserve existing identifiers wherever possible.

Invalid hierarchies, missing parents, ambiguous managers, duplicate codes and inconsistent financial mappings shall be quarantined for resolution.

Historical allocation results must not be silently recalculated and reposted.

There shall be exactly one authoritative writer for each migrated responsibility at every stage of the transition.

### Part XXXIII — Performance and independent verification

### 108\. Performance engineering

```text
src/performance_engineering/
├── mod.rs
├── resource_requirements.rs
├── department_lookup_requirements.rs
├── hierarchy_traversal_requirements.rs
├── large_hierarchy_requirements.rs
├── membership_query_requirements.rs
├── service_request_workload.rs
├── allocation_driver_workload.rs
├── restructuring_workload.rs
├── financial_projection_workload.rs
├── backpressure_requirements.rs
└── performance_evidence.rs
```

The system shall support small organisations and institutions with very large departmental populations.

Scalability requirements shall include indexed scoped queries, bounded streaming, incremental projections, partition-aware operations and configurable resource budgets.

Actual scalability claims must be supported by benchmarks.

### 109\. Independent verification

```text
src/verification/
├── mod.rs
├── invariant_verification.rs
├── department_identity_verification.rs
├── hierarchy_verification.rs
├── relationship_verification.rs
├── management_verification.rs
├── membership_verification.rs
├── responsibility_centre_verification.rs
├── resource_assignment_verification.rs
├── internal_service_verification.rs
├── allocation_driver_verification.rs
├── financial_reference_verification.rs
├── restructuring_verification.rs
├── recovery_verification.rs
└── independent_verification.rs
```

Independent verification shall establish that departmental identity, responsibility assignments, hierarchy history, resource operations and financial references agree with their respective authoritative records.

### Part XXXIV — Core domain model

### 110\. Proposed primary types

```text
DepartmentId
DepartmentCode
Department
DepartmentRevision
DepartmentContext
DepartmentClassification
DepartmentStatus

OrganisationUnitReference
OrganisationStructure
OrganisationStructureRevision
HierarchyRelationship
HierarchySnapshot
DepartmentRelationship

DepartmentMandate
ManagementPosition
ManagerAssignment
DelegatedResponsibility
DepartmentMembership

ResponsibilityCentre
ResponsibilityCentreId
ResponsibilityDimension
ResponsibilityAssignment

DepartmentalPlan
DepartmentalObjective
DepartmentalTarget
DepartmentalCapacity

ResourceAssignment
InternalService
InternalServiceRequest
InternalServiceDelivery
InterdepartmentalOperation
InternalChargeRequirement

AllocationDriver
AllocationDriverObservation
CostPoolReference
BudgetReference
FinancialFactReference

DepartmentRestructuring
DepartmentSuccessorMapping
DepartmentalReconciliation
AuthorityReceipt
```

### 111\. Illustrative department aggregate

```rust
pub struct Department {
    id: DepartmentId,
    organisation: OrganisationReference,
    code: DepartmentCode,
    name: DepartmentName,
    classification: ClassificationReference,
    mandate: Option<MandateReference>,
    status: DepartmentStatus,
    effective_interval: ValidityInterval,
    revision: Revision,
}
```

This is a conceptual model, not compiled repository code.

Hierarchy relationships, management assignments, memberships and financial responsibility mappings shall be independently versioned where necessary.

The aggregate shall not contain unbounded embedded collections of every departmental member, transaction or subordinate department.

### 112\. Command model

```text
CreateDepartment
ActivateDepartment
RenameDepartment
ChangeDepartmentClassification
SuspendDepartment
ReactivateDepartment
CloseDepartment

AssignDepartmentParent
RemoveDepartmentParent
ChangeDepartmentRelationship

AssignDepartmentManager
TerminateManagerAssignment
AssignDepartmentMember
TransferDepartmentMember

AssignResponsibilityCentre
AssignDepartmentResource
RequestResourceTransfer

RequestInternalService
AcceptInternalService
RecordServiceDelivery
RequestInternalCharge

RecordAllocationDriver
RequestCostAllocation

ProposeDepartmentMerger
ProposeDepartmentSplit
ApproveRestructuring
ExecuteRestructuring

ReconcileDepartmentOperation
```

Commands shall carry operation identity, authorised context, expected revision and applicable evidence.

### 113\. Temporal semantics

| Time dimension       | Purpose                                    |
| -------------------- | ------------------------------------------ |
| Effective time       | When a business change becomes applicable  |
| Recording time       | When the system records the change         |
| Approval time        | When authority approves the operation      |
| Commitment time      | When the authoritative transaction commits |
| Observation time     | When operational evidence was measured     |
| Synchronisation time | When distributed records were exchanged    |

Historical departmental reporting shall preserve both the effective history and the history of when information became known.

### Part XXXV — Configuration and documentation

### 114\. Configuration

```text
config/
├── profiles/
│   ├── small_organisation/
│   ├── enterprise/
│   ├── multinational/
│   ├── public_sector/
│   └── nonprofit/
├── department_policies/
├── hierarchy_policies/
├── management_policies/
├── membership_policies/
├── responsibility_policies/
├── resource_policies/
├── service_policies/
├── allocation_driver_policies/
├── performance_policies/
├── restructuring_policies/
├── offline_policies/
└── README.md
```

### 115\. Reference data

```text
reference_data/
├── department_classifications/
├── organisational_structure_profiles/
├── responsibility_centre_profiles/
├── internal_service_templates/
├── allocation_driver_definitions/
├── metric_definitions/
├── sector_profiles/
├── provenance/
└── README.md
```

Reference data shall preserve source, version, applicability, effective dates and licensing requirements.

### 116\. Schemas

```text
schemas/
├── departments/
├── department_revisions/
├── hierarchies/
├── relationships/
├── management_assignments/
├── memberships/
├── responsibility_centres/
├── resource_assignments/
├── internal_services/
├── service_requests/
├── internal_operations/
├── allocation_drivers/
├── restructuring/
├── reconciliation/
└── events/
```

Schemas shall be reconciled with existing repository-wide contract infrastructure.

### 117\. Documentation

```text
docs/
├── architecture/
│   ├── overview.md
│   ├── authority-boundaries.md
│   ├── dependency-rules.md
│   ├── domain-model.md
│   ├── lifecycle-model.md
│   └── consistency-model.md
├── organisation/
│   ├── departments.md
│   ├── hierarchies.md
│   ├── matrix-structures.md
│   └── relationships.md
├── governance/
│   ├── mandates.md
│   ├── management.md
│   ├── delegation.md
│   └── accountability.md
├── responsibility-accounting/
│   ├── responsibility-centres.md
│   ├── financial-dimensions.md
│   ├── allocation-drivers.md
│   └── internal-charging.md
├── resources/
├── internal-services/
├── planning/
├── budgeting/
├── performance/
├── actuarial-integration/
├── restructuring/
├── financial-processing/
├── integration/
├── offline/
├── concurrency/
├── distributed/
├── federation/
├── recovery/
├── security/
├── privacy/
├── compliance/
├── migration/
├── testing/
├── decisions/
└── components/
    └── README.md
```

Every implemented source file shall have corresponding engineering documentation describing its responsibilities, dependencies, inputs, outputs, invariants, security requirements, failure behaviour and verification requirements.

### Part XXXVI — User experience

### 118\. Departmental workspace

### Departments

Illustrative

Active departments

### 24

Responsibility centres

### 38

Internal service requests

### 76

Awaiting reconciliation

### 5

Finance

12 members

$45,000

Expenditure

Production

150 members

$180,000

Expenditure

Sales

32 members

$68,000

Expenditure

Maintenance

24 members

$35,000

Expenditure

Administration

18 members

$28,000

Expenditure

### 119\. Department financial overview

### Department financial overview

Production

Attributed revenue

Actual expenditure

Approved budget

Remaining against budget

Budget utilisation

90.0%

Synthetic financial figures. Remaining budget shown here excludes outstanding commitments and encumbrances.

### 120\. Departmental navigation

The proposed departmental workspace shall expose the following applicable capabilities:

```text
Department
├── Overview
├── Organisation chart
├── Responsibilities
├── Management
├── Members
├── Resources
├── Internal services
├── Service requests
├── Budgets
├── Expenditure
├── Revenue
├── Cost allocations
├── Performance
├── Reports
├── History
└── Settings
```

Available capabilities shall depend on the Book type, departmental profile, applicable entitlement and actor authority.

The interface shall progressively expose complexity rather than presenting every enterprise feature to every user.

### Part XXXVII — Testing and engineering assurance

### 121\. Test architecture

```text
tests/
├── unit/
│   ├── departments/
│   ├── hierarchy/
│   ├── relationships/
│   ├── management/
│   ├── membership/
│   ├── responsibility_centres/
│   ├── resource_assignments/
│   ├── internal_services/
│   ├── allocation_drivers/
│   └── restructuring/
├── property/
│   ├── stable_department_identity.rs
│   ├── hierarchy_acyclicity.rs
│   ├── relationship_validity.rs
│   ├── membership_consistency.rs
│   ├── resource_assignment_conservation.rs
│   ├── allocation_driver_determinism.rs
│   ├── historical_reporting_consistency.rs
│   ├── idempotency.rs
│   └── lifecycle_invariants.rs
├── integration/
│   ├── accounting/
│   ├── costing/
│   ├── budgeting/
│   ├── payroll/
│   ├── assets/
│   ├── inventory/
│   ├── procurement/
│   ├── projects/
│   ├── maintenance/
│   ├── manufacturing/
│   └── reporting/
├── concurrency/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── recovery/
├── security/
├── privacy/
├── migration/
├── interoperability/
├── performance/
└── conformance/
```

Cross-domain tests shall execute through approved Application or integration-suite boundaries.

Nested Rust integration test modules must be explicitly registered with the test harness.

### 122\. Benchmarks

```text
benches/
├── department_lookup.rs
├── department_registration.rs
├── hierarchy_traversal.rs
├── large_hierarchy_validation.rs
├── concurrent_hierarchy_changes.rs
├── membership_queries.rs
├── responsibility_resolution.rs
├── resource_assignments.rs
├── internal_service_requests.rs
├── allocation_driver_ingestion.rs
├── departmental_projection.rs
├── historical_reporting.rs
├── restructuring_validation.rs
└── large_department_population.rs
```

Benchmarks shall measure latency, throughput, memory consumption, storage overhead and recovery behaviour.

### 123\. Verification evidence

```text
verification/
├── requirements-matrix.md
├── invariants-matrix.md
├── ownership-matrix.md
├── integration-matrix.md
├── security-matrix.md
├── failure-matrix.md
├── migration-matrix.md
├── concurrency-matrix.md
├── performance-matrix.md
└── readiness-assessment.md

evidence/
├── test-results/
├── conformance/
├── benchmarks/
├── security/
├── recovery/
├── migration/
└── release/
```

All evidence shall be associated with an exact repository commit and reproducible verification environment.

### Part XXXVIII — Mandatory departmental invariants

### 124\. Normative invariants

The following 100 invariants constitute the proposed minimum departmental correctness contract.

| ID      | Mandatory invariant                                                                           |
| ------- | --------------------------------------------------------------------------------------------- |
| DPT-001 | Every departmental operation belongs to an authorised Book context.                           |
| DPT-002 | Organisation isolation is enforced.                                                           |
| DPT-003 | Department identities remain stable.                                                          |
| DPT-004 | Department codes have explicit uniqueness scopes.                                             |
| DPT-005 | Renaming a department does not change its identity.                                           |
| DPT-006 | Department revisions remain traceable.                                                        |
| DPT-007 | Historical department names remain resolvable.                                                |
| DPT-008 | Departments do not automatically become legal entities.                                       |
| DPT-009 | Departments do not automatically become separate Books.                                       |
| DPT-010 | Departments do not maintain independent authoritative ledgers.                                |
| DPT-011 | Hierarchical parent relationships cannot contain cycles.                                      |
| DPT-012 | Invalid parent references are rejected.                                                       |
| DPT-013 | Hierarchy changes preserve historical relationships.                                          |
| DPT-014 | Different relationship types retain distinct meanings.                                        |
| DPT-015 | Matrix structures preserve applicable authority boundaries.                                   |
| DPT-016 | Hierarchy traversal cannot silently truncate results.                                         |
| DPT-017 | Management assignments reference authoritative identities.                                    |
| DPT-018 | Management assignments preserve validity intervals.                                           |
| DPT-019 | Conflicting exclusive management assignments are detected.                                    |
| DPT-020 | Expired assignments cannot establish current authority.                                       |
| DPT-021 | Delegation cannot exceed the delegating authority.                                            |
| DPT-022 | Membership does not automatically grant unrestricted access.                                  |
| DPT-023 | Workforce identities are not duplicated.                                                      |
| DPT-024 | Payroll remains authoritative for remuneration.                                               |
| DPT-025 | Headcount and FTE measurements preserve their definitions.                                    |
| DPT-026 | Responsibility centres remain distinct from financial accounts.                               |
| DPT-027 | Responsibility assignments preserve historical validity.                                      |
| DPT-028 | Multiple responsibility dimensions cannot duplicate financial totals.                         |
| DPT-029 | Costing remains authoritative for cost calculations.                                          |
| DPT-030 | Budgeting remains authoritative for approved budgets.                                         |
| DPT-031 | Accounting remains authoritative for financial recognition.                                   |
| DPT-032 | Ledger Core remains authoritative for posting integrity.                                      |
| DPT-033 | Departmental does not independently post journals.                                            |
| DPT-034 | Financial references preserve currency and measurement context.                               |
| DPT-035 | Monetary amounts use exact representations.                                                   |
| DPT-036 | Missing financial evidence does not silently become zero.                                     |
| DPT-037 | Missing allocation drivers do not silently become equal allocation.                           |
| DPT-038 | Allocation inclusion requirements are enforced.                                               |
| DPT-039 | Allocation exclusion requirements are enforced.                                               |
| DPT-040 | Allocation drivers preserve source and measurement periods.                                   |
| DPT-041 | Allocation requests are idempotent.                                                           |
| DPT-042 | Allocation corrections preserve historical results.                                           |
| DPT-043 | Unallocated costs remain distinguishable.                                                     |
| DPT-044 | Cost pool closure requires applicable reconciliation.                                         |
| DPT-045 | Revenue attribution cannot duplicate recognised revenue.                                      |
| DPT-046 | Internal charges cannot inflate external financial results.                                   |
| DPT-047 | Intercompany transactions remain distinct from internal departmental charges.                 |
| DPT-048 | Internal service identities remain stable.                                                    |
| DPT-049 | Duplicate service requests are detected.                                                      |
| DPT-050 | Service delivery requires applicable execution evidence.                                      |
| DPT-051 | Internal service completion does not imply financial commitment.                              |
| DPT-052 | Internal charge approval does not imply ledger commitment.                                    |
| DPT-053 | Resource assignments preserve applicable ownership.                                           |
| DPT-054 | Exclusive resource assignments cannot conflict.                                               |
| DPT-055 | Inventory remains authoritative for stock quantities.                                         |
| DPT-056 | Assets remains authoritative for financial asset records.                                     |
| DPT-057 | Maintenance remains authoritative for maintenance execution.                                  |
| DPT-058 | Projects remains authoritative for project execution.                                         |
| DPT-059 | Departmental budgets cannot bypass authoritative budget controls.                             |
| DPT-060 | Budget variances compare equivalent measurement bases.                                        |
| DPT-061 | Undefined ratios remain distinguishable from zero.                                            |
| DPT-062 | Performance thresholds are configurable and versioned.                                        |
| DPT-063 | Performance measures preserve scope and provenance.                                           |
| DPT-064 | Managerial recommendations do not constitute approval.                                        |
| DPT-065 | Approval evidence binds to applicable operation revisions.                                    |
| DPT-066 | Invalid lifecycle transitions are rejected.                                                   |
| DPT-067 | Department closure preserves historical records.                                              |
| DPT-068 | Department mergers preserve predecessor identities.                                           |
| DPT-069 | Department splits preserve successor mappings.                                                |
| DPT-070 | Restructuring cannot silently rewrite financial history.                                      |
| DPT-071 | Restated management reports remain explicitly identified.                                     |
| DPT-072 | Concurrent conflicting revisions are detected.                                                |
| DPT-073 | Duplicate operation requests are idempotent.                                                  |
| DPT-074 | Unknown operation outcomes remain distinguishable.                                            |
| DPT-075 | Recovery cannot duplicate resource movements.                                                 |
| DPT-076 | Recovery cannot duplicate financial commitments.                                              |
| DPT-077 | Offline operations respect applicable authority.                                              |
| DPT-078 | Synchronisation cannot silently overwrite confirmed history.                                  |
| DPT-079 | Federated organisations retain independent authority.                                         |
| DPT-080 | External evidence requires validation.                                                        |
| DPT-081 | Department access requires authoritative security decisions.                                  |
| DPT-082 | Confidential workforce information remains protected.                                         |
| DPT-083 | Confidential financial information remains protected.                                         |
| DPT-084 | Departmental membership cannot bypass segregation of duties.                                  |
| DPT-085 | Projections remain reconstructable.                                                           |
| DPT-086 | Projection freshness remains observable.                                                      |
| DPT-087 | Stale projections cannot establish authoritative commitment.                                  |
| DPT-088 | Queries cannot silently truncate authoritative history.                                       |
| DPT-089 | Arbitrary universal business capacity ceilings are prohibited.                                |
| DPT-090 | Resource protection limits remain configurable.                                               |
| DPT-091 | Failure in one department does not automatically disable unrelated departments.               |
| DPT-092 | Historical migration cannot duplicate financial postings.                                     |
| DPT-093 | Migrated identities remain traceable to original records.                                     |
| DPT-094 | Each authoritative responsibility has one designated writer.                                  |
| DPT-095 | Independent verification is supported.                                                        |
| DPT-096 | Departmental closure requires applicable reconciliation.                                      |
| DPT-097 | Generic actuarial and statistical models are not duplicated.                                  |
| DPT-098 | Departmental does not duplicate sibling domain authorities.                                   |
| DPT-099 | New department types do not require rewriting the core engine.                                |
| DPT-100 | Financial and organisational correctness cannot be sacrificed for performance or convenience. |

### Part XXXIX — Implementation roadmap

### 125\. Proposed implementation sequence

| Stage | Deliverable                                         |
| ----- | --------------------------------------------------- |
| 1     | Complete repository governance inspection           |
| 2     | Complete existing departmental source audit         |
| 3     | Identify every departmental API and source consumer |
| 4     | Reconcile Accounting ownership                      |
| 5     | Reconcile Costing ownership                         |
| 6     | Reconcile Budgeting ownership                       |
| 7     | Reconcile organisation and Book authority           |
| 8     | Approve normative Departmental contract             |
| 9     | Register crate and foundations                      |
| 10    | Implement stable department identities              |
| 11    | Implement departmental registry                     |
| 12    | Implement atomic revision-based updates             |
| 13    | Implement hierarchy validation                      |
| 14    | Implement historical relationships                  |
| 15    | Implement departmental policies                     |
| 16    | Implement organisational structures                 |
| 17    | Implement department mandates                       |
| 18    | Implement management assignments                    |
| 19    | Implement membership assignments                    |
| 20    | Implement responsibility centres                    |
| 21    | Implement financial dimension contracts             |
| 22    | Implement departmental resource assignments         |
| 23    | Implement internal service definitions              |
| 24    | Implement internal service requests                 |
| 25    | Implement service delivery evidence                 |
| 26    | Implement internal charge coordination              |
| 27    | Implement allocation driver evidence                |
| 28    | Integrate Costing                                   |
| 29    | Integrate Budgeting                                 |
| 30    | Integrate Accounting                                |
| 31    | Integrate financial commitment receipts             |
| 32    | Implement departmental reconciliation               |
| 33    | Complete first offline-capable vertical slice       |
| 34    | Implement departmental planning                     |
| 35    | Implement objectives and targets                    |
| 36    | Implement departmental capacity                     |
| 37    | Implement workforce coordination                    |
| 38    | Integrate Assets and Inventory                      |
| 39    | Integrate Procurement and Purchases                 |
| 40    | Integrate Projects and Maintenance                  |
| 41    | Integrate Manufacturing and Transport               |
| 42    | Implement shared services                           |
| 43    | Implement performance measurements                  |
| 44    | Implement benchmarking integration                  |
| 45    | Implement scorecards                                |
| 46    | Implement departmental economics                    |
| 47    | Implement actuarial integration                     |
| 48    | Implement sustainability integration                |
| 49    | Implement organisational restructuring              |
| 50    | Implement management succession                     |
| 51    | Implement sector profiles                           |
| 52    | Implement departmental intelligence                 |
| 53    | Verify synchronisation conflict handling            |
| 54    | Verify concurrency                                  |
| 55    | Verify distributed operation                        |
| 56    | Verify federated operation                          |
| 57    | Verify crash recovery                               |
| 58    | Implement legacy migration                          |
| 59    | Reconcile existing API compatibility                |
| 60    | Integrate user interfaces                           |
| 61    | Complete cross-backend conformance                  |
| 62    | Complete security and privacy verification          |
| 63    | Complete performance verification                   |
| 64    | Complete per-file engineering documentation         |
| 65    | Conduct independent D4 assessment                   |

Security, identity stability, transactional correctness, idempotency and recovery must be established from the first operational vertical slice.

They shall not be postponed until the final implementation stages.

### 126\. First end-to-end vertical slice

The first production-capable implementation should demonstrate an organisation with a Production department and an Administration department.

* Create both departments under the authorised organisation.

* Assign stable identities and responsibility centres.

* Assign authorised managers.

* Associate approved departmental budgets.

* Record an administrative service delivered to Production.

* Record validated allocation driver evidence.

* Request an applicable cost allocation through Costing.

* Obtain financial recognition through Accounting.

* Obtain authoritative ledger commitment evidence.

* Reconcile the internal departmental operation.

* Display current departmental financial information.

* Demonstrate recovery after an interrupted operation without duplicate financial effects.

The same foundational architecture shall subsequently support more complex organisations without introducing a separate departmental engine for each industry.

### Part XL — D4 readiness requirements

### 127\. Proposed acceptance gates

### Departmental D4 readiness checklist

### 0/44

### 0%

Manual assessment tracker. Checking an item does not execute tests or establish certification.

Repository governance reconciled

Complete existing departmental source audited

Existing consumers identified

Accounting ownership reconciled

Costing ownership reconciled

Budgeting ownership reconciled

Organisation and Book authority reconciled

Normative contract approved

Safe Rust enforced

Stable department identity verified

Department code uniqueness verified

Book and organisation isolation verified

Hierarchy acyclicity verified

Historical hierarchy correctness verified

Matrix relationships verified

Management assignments verified

Membership correctness verified

Responsibility centres verified

Financial dimensions verified

Resource assignments verified

Internal service lifecycle verified

Internal charging verified

Allocation driver correctness verified

Costing integration verified

Budgeting integration verified

Accounting integration verified

Ledger commitment references verified

Departmental reconciliation verified

Historical reporting verified

Restructuring correctness verified

Performance measurements verified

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

Copy checklistReset

### Part XLI — Final architectural specification

### 128\. Required reconciliation with existing crates

| Existing component | Required treatment                                                                  |
| ------------------ | ----------------------------------------------------------------------------------- |
| Accounting         | Extract operational department administration while retaining financial recognition |
| Costing            | Consolidate departmental allocation arithmetic and cost pool authority              |
| Budgeting          | Support approved departmental responsibility dimensions                             |
| Payroll            | Provide authoritative workforce and remuneration evidence                           |
| Assets             | Provide asset identity and applicable custody references                            |
| Inventory          | Provide authoritative resource movements                                            |
| Procurement        | Execute departmental acquisition requirements                                       |
| Purchases          | Provide executed acquisition evidence                                               |
| Projects           | Coordinate project-related departmental responsibilities                            |
| Maintenance        | Execute departmental maintenance requirements                                       |
| Manufacturing      | Provide production and operational performance evidence                             |
| Transport          | Provide transportation responsibility and service evidence                          |
| Reporting          | Publish current and historical departmental reports                                 |
| Analytics          | Provide reusable analytical and benchmarking models                                 |
| Automation         | Execute applicable scheduled requirements                                           |
| Workflow           | Execute departmental approval processes                                             |
| Security           | Enforce authoritative access decisions                                              |
| Ledger Core        | Preserve financial posting integrity                                                |

### 129\. What must never be duplicated

Departmental shall not contain another:

* Financial ledger or journal engine.

* Chart-of-accounts engine.

* Organisation or Book ownership registry.

* Employee identity database.

* Payroll engine.

* Financial asset register.

* Inventory balance engine.

* General-purpose costing engine.

* Budget calculation engine.

* Procurement engine.

* Project management engine.

* Maintenance execution engine.

* Manufacturing execution engine.

* Statistical or actuarial calculation library.

* General-purpose reporting engine.

* Workflow or automation engine.

* Authentication or cryptographic engine.

* Database engine.

* Distributed runtime.

### 130\. Final authority statement

Departmental owns organisational subdivision, departmental identity, departmental hierarchy, responsibility relationships, managerial accountability and internal departmental coordination.

Costing determines applicable costs and allocations.

Budgeting determines approved financial plans and budget controls.

Accounting determines financial recognition and measurement.

Ledger Core preserves authoritative financial posting integrity.

Departmental shall connect these authorities through validated responsibility dimensions, operational evidence and reconciled references.

The result shall be one universal departmental infrastructure capable of supporting anything from a small business with two departments to a multinational organisation with thousands of operating units, regional offices, responsibility centres and shared-service relationships.

Adding a new department, responsibility centre, industry profile or organisational structure shall not require rewriting the core Departmental engine.

### 131\. Repository verification status

| Verification activity                               | Status                                      |
| --------------------------------------------------- | ------------------------------------------- |
| Actual repository accessed                          | Completed                                   |
| Repository commit pinned                            | Completed                                   |
| All 341 business domain directory entries inspected | Completed                                   |
| departmental/ existence checked                     | Confirmed absent                            |
| department/ existence checked                       | Confirmed absent                            |
| Existing departmental implementation identified     | Completed                                   |
| Existing departmental source inspected              | Partial — first 12,000 of 48,192 characters |
| Existing departmental record kinds identified       | Completed from inspected source             |
| Accounting crate exports inspected                  | Partial                                     |
| Costing apportionment source inspected              | Partial                                     |
| Budgeting register source inspected                 | Partial                                     |
| Root engineering constitution inspected             | Partial                                     |
| Complete neighbouring design reconciliation         | Pending                                     |
| Complete workspace consumer audit                   | Pending                                     |
| Applicable ADR and dependency-rule reconciliation   | Pending                                     |
| Branch, issue, PR and work-claim reconciliation     | Pending                                     |
| Implementation                                      | Not performed                               |
| Compilation and conformance testing                 | Not performed                               |
| D4 certification                                    | Not established                             |
| Repository modification or pull request             | Not performed                               |

### 132\. Final recommendation

The repository already contains substantial departmental accounting functionality. Therefore, the correct architectural approach is controlled extraction, correction and expansion of the existing implementation, rather than building an unrelated second departmental system.

The proposed `domains/departmental/` crate is justified by its distinct operational responsibilities.

However, the complete repository discovery required by `AGENTS.md` has not yet been completed. This document must consequently remain a proposed design until the remaining source, contracts, architectural decisions and consumers have been reconciled.

The directory structure, package name, interfaces, events and 100 invariants above are proposed engineering requirements, not claims of existing implementation or established D4 readiness.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [DEPARTMENTAL-DESIGN.md](DEPARTMENTAL-DESIGN.md) line 364. The owner-local tree identifies the canonical master; its pinned narrative distinguishes department hierarchy and independently versioned reporting relationships; prior archive coverage totals are historical, not completion evidence.

Required invariant: An administrative display-name change shall preserve department identity and previous reporting descriptions; two same-named departments shall not collapse into a shared record, and descriptions do not establish authority or financial effects.

Proposed acceptance (NotRun): Construct synthetic Department-A revision 1 with label North and revision 2 label West, followed by Department-B revision 1 label West. Expect two independent identities and unchanged historical label North for Department-A revision 1; no staffing decision or posting is generated.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns department hierarchy and allocation scope.

#### Does not own

This file does not own identity authentication, access grants, external payments or authoritative posting.

#### Invariants

Revision 59 source observation at 2187ba166dcc (blob 4f96136da4eea0c107f31b6646a71d3ad2ab4791): The master has hierarchy, membership and allocation designs, but the directory has no crate manifest.

Proposed qualified behavior: Give Payroll a versioned department reference and approved allocation, never retroactively change workforce history or establish permission from reporting membership.

Revision 38 source observation at 2187ba166dcc (blob 4f96136da4eea0c107f31b6646a71d3ad2ab4791): Dedicated directory is design-only; departmental operations currently live in Accounting.
Proposed protected behavior: Use stable DepartmentId and versioned parent and cost-center mappings. Reject cycles; department creation only suggests a chart mapping.

#### Integration

```text
authorized workforce and department evidence
   ↓
scoped administration and qualification
   ↓
Payroll, Costing and Accounting consumers
```

#### Scalability

No semantic limit is imposed on eligible personnel, departments or revisions. Use explicit memory and work budgets.

#### Determinism

Freeze effective and recorded cuts, units, source versions and stable ordering.

#### Resource safety

Use bounded native Safe Rust concurrency and no external waits under write locks.

#### Errors

Distinguish unknown effect, stale revision, conflicting operation key, incomplete evidence and refusal.

#### Serialization

Encode versioned worker and employment identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Versioned scoped IDs and effective/revision cuts. Preserve exact decimal strings with their currency or time unit, and explicit missing and withheld states where applicable.

#### Testing

Proposed acceptance IDs WFX08, WFX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs WF02, WF05, WF06, WF07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---



---

## Revision 38: effective departments and cost allocations

**Update.** DepartmentId is permanent; version parent, display code and relationship to an authorized Accounting chart independently. Compare expected version and validate parent graph for same scope and cycles at the proposed effective cut. Append the change and durable receipt atomically; rename never deletes the identity or reproduces the chart. Historical reads pin effective and recorded cuts. Missing ancestor means incomplete rather than silently complete.

**Allocate.** Freeze pool revision, exact currency amount, rule version, eligible departments and independently sourced nonnegative same-unit weights. Intersect explicit include set with active eligible destinations; absent allows any eligible, explicit empty allows none, exclusions win. Unknown input blocks qualification. All-zero base leaves the pool open. For positive base, compute exact shares, floor to approved currency quantum and assign residual units by descending exact remainder then ascending stable ID. Sum equals target quantized pool; permutation yields identical output. Reject input that cannot be legally quantized rather than silently rounding; corrections use linked approval instead of negative ordinary pool amounts.

**Release and compatibility.** Preserve existing response shapes, retain allocation editions and original IDs, and never map legacy equal-share outputs to independently verified headcount. Recompute under authorized evidence, show differences and block cutover on unresolved mapping. Rerun creates immutable edition and an optional separately approved linked adjustment; cannot delete historical results. Bill approval emits candidate, never implies durable journal. Verify owner receipt by original effect ID before exposing Posted. Use bounded Safe Rust work and require atomic storage capability. WF05–WF09 and WF11 remain proposed acceptance tests.


### Revision 84: Identity-preserving department changes and qualified allocation

**Status:** planned; HD84 acceptance cases NotRun. Departmental is design-only; existing departmental handlers remain in Accounting.

- Separate canonical identity from display code, name, placement and responsibilities. Rename under expected revision while retaining stable ID, prior aliases and historical evidence. Reparent a scoped entire affected subtree only after acyclicity, parent eligibility and overlap validation; fail without mutation if parent is descendant. Distinguish omitted field from explicit clear. Membership commitments do not constitute Book access, accounting transfers or work performed.
- Pin cost pool, owner, currency, factor definition, measurement cut, version, beneficiary population and exact native evidence. Observed 3:1 headcounts allocate USD 120 as 90/30; suppress equal-share fallback unless explicitly authorized and disclosed. Verified zero denominator, missing inputs and qualified actual input are separate outcomes. Keep responsibility allocations exact, conserve native amount and define deterministic residual assignment. Compute through Costing; separately qualify approval, application and committed journal.
- Commit each durable effect/reservable capacity and outcome with original operation under capability-tested version fences; if owners act independently use recoverable intent/receipt links and don't report full success while any material result is unknown. A legacy approved bill or generated journal is not posted. Restructures preserve predecessor identity/remittance, reconcile aliases, personnel and budget obligations, and publish successor mappings separately. Verify identity relationships via staged migration, not just aggregate values. Reporting requires scoped access to supporting payroll or candidate evidence.

#### Ownership

This section owns the Rev134 Departmental department structures, lifecycle, dated authority, responsibility centres, financial dimensions and budget coordination design extension.

#### Does not own

This extension does not own live vehicle control, authoritative operating permissions, funds custody or accounting.

#### Invariants

This revision adds 375 contracts beside planned Rust paths and one acceptance specification. 616 of 1093 checked planned Departmental Rust paths remain without a companion or tracked implementation. Original design and existing companions remain byte-preserved.

#### Integration

```text
pinned Departmental operating plan and qualified evidence
   ↓
Rev134 Departmental design and acceptance
   ↓
implementers
```

#### Scalability

No semantic limit is imposed on valid records; use scoped and bounded work budgets instead.

#### Determinism

Use immutable editions, explicit civil time resolution and qualified outcome receipts.

#### Resource safety

Use safe Rust; no runtime modules or workflow changes are part of this archive.

#### Errors

Separate candidate, authorization, commitment, execution and financial evidence; retries cannot invent outcomes.

#### Serialization

Use versioned typed IDs, time, units, receipt kind and precision. Do not alter existing wire formats.

#### Testing

See [DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md](DEPARTMENTAL-STRUCTURE-AND-AUTHORITY-ACCEPTANCE-134.md) for eight proposed unrun cases.

## Rev135: departmental services, resources and performance

See [acceptance and compatibility contracts](DEPARTMENTAL-SERVICE-RESOURCE-ACCEPTANCE-135.md). This additive design pass covers 403 planned files and does not implement or replace the pinned legacy Accounting behavior. New runtime cases are NotRun.

## Rev136: Departmental authority, compatibility and validation

[Acceptance and implementation gates](DEPARTMENTAL-AUTHORITY-COMPATIBILITY-ACCEPTANCE-136.md): 566 remaining parsed Rust targets now have companion designs. This does not change code, approve owner policy or complete runtime acceptance.
