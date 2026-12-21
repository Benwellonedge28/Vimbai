Worked for 1m 7s

### VIMBAI — Universal Project Management Infrastructure

### Comprehensive design document for `domains/projects/`

| Document property       | Specification                                                 |
| ----------------------- | ------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                        |
| Target directory        | rust/crates/domains/projects/                                 |
| Proposed package        | vimbai_service_projects                                       |
| Design document         | PROJECTS-DESIGN.md                                            |
| Architectural layer     | Business domains                                              |
| Implementation language | Safe Rust                                                     |
| Target design readiness | D4                                                            |
| Architecture            | Modular, deterministic, concurrent, extensible and resilient  |
| Deployment              | Offline, local, self-hosted, cloud, distributed and federated |
| Scope                   | Universal project, programme and portfolio management         |

The Projects domain shall become Vimbai's authoritative infrastructure for planning, administering, executing, monitoring, controlling and completing projects, programmes and portfolios.

It shall support everything from an individual's home construction project to multinational infrastructure programmes involving multiple organisations, contractors, currencies, jurisdictions, funding sources and millions of operational records.

Projects shall own project administration and operational execution state without becoming another accounting engine, costing engine, financial ledger, procurement system, contract management system or general-purpose runtime.

### PART I — REPOSITORY INSPECTION

### 1\. Verified repository state

I accessed the actual Vimbai repository through the Repository Manager and inspected all four pages of the business domains directory inventory at a newly pinned commit.

| Property                 | Verified result                          |
| ------------------------ | ---------------------------------------- |
| Inspected commit         | d54b206c83021d8ca53121b4007d2d33e5e292bb |
| Domain directory entries | 331                                      |
| domains/projects/        | Not present                              |
| domains/contracts/       | Design document present                  |
| domains/procurement/     | Design document present                  |
| domains/sales/           | Design document present                  |
| domains/costing/         | Existing implementation and design       |
| domains/budgeting/       | Existing implementation and design       |
| domains/accounting/      | Existing implementation and design       |
| domains/workflow/        | Existing implementation and design       |
| domains/assets/          | Existing implementation and design       |

[Inspect the pinned Vimbai repository](https://github.com/Benwellonedge28/Vimbai/tree/d54b206c83021d8ca53121b4007d2d33e5e292bb/rust/crates/domains?utm_source=chatgpt.com).

The previously designed Domain Contracts component is now present in the repository.

The Projects domain must therefore complement Contracts, Procurement, Sales and existing financial components.

### 2\. Relevant existing structure

The following files are confirmed to exist.

```text
rust/crates/domains/
├── accounting/
│   ├── ACCOUNTING-DESIGN.md
│   └── src/
│       ├── progress.rs
│       ├── departments.rs
│       ├── revenue_recognition.rs
│       ├── fund_accounting.rs
│       ├── facts.rs
│       └── measures.rs
├── costing/
│   ├── COSTING-DESIGN.md
│   └── src/
│       ├── job_costing.rs
│       ├── cost_calculations.rs
│       ├── absorption.rs
│       ├── basis_apportionment.rs
│       ├── overhead_absorption.rs
│       └── statement.rs
├── budgeting/
│   ├── BUDGETING-DESIGN.md
│   └── src/
│       ├── budget_register.rs
│       ├── appropriation_control.rs
│       ├── activity_based_budget.rs
│       ├── rolling_forecast.rs
│       └── scenario_analysis.rs
├── finance/
│   └── src/
│       ├── investment_monitoring.rs
│       ├── net_present_value.rs
│       ├── internal_rate_return.rs
│       └── payback_period.rs
├── assets/
│   └── src/
│       ├── fixed_assets_register.rs
│       └── asset_schedule.rs
├── contracts/
│   └── CONTRACTS-DESIGN.md
├── procurement/
│   └── PROCUREMENT-DESIGN.md
├── sales/
│   └── SALES-DESIGN.md
├── inventory/
│   └── INVENTORY-DESIGN.md
├── risk/
│   └── RISK-DESIGN.md
├── environmental/
│   └── ENVIRONMENTAL-DESIGN.md
├── npo/
│   └── src/
│       └── npo.rs
├── automation/
│   └── src/
│       ├── engine.rs
│       └── task.rs
└── workflow/
    └── src/
        ├── orchestration.rs
        └── workflow.rs
```

These existing components establish important ownership boundaries. Project management must not be introduced by simply copying their financial and operational functionality into a new crate.

### 3\. Existing implementation findings

### 3.1 Job costing

Existing file: [`costing/src/job_costing.rs`](https://github.com/Benwellonedge28/Vimbai/blob/d54b206c83021d8ca53121b4007d2d33e5e292bb/rust/crates/domains/costing/src/job_costing.rs?utm_source=chatgpt.com).

The existing implementation already supports:

* Job creation and registration.

* Contract values.

* Job cost entries.

* Running job cost totals.

* Gross profit and margin calculations.

* Book-scoped records.

* Exact monetary arithmetic using `vimbai_common::Money`.

* Settlement calculations delegated to `vimbai_cost_accounting`.

The inspected implementation also contains a fixed retrieval limit of 500 jobs before company filtering.

Architectural decision: Projects shall introduce project identity, work breakdown structures, operational schedules, resource requirements and execution progress. Costing shall retain authoritative job costs, cost allocation and financial margins.

A project may contain multiple costing jobs. Projects shall not maintain another independently editable job cost register.

### 3.2 Accounting progress

Existing file: [`accounting/src/progress.rs`](https://github.com/Benwellonedge28/Vimbai/blob/d54b206c83021d8ca53121b4007d2d33e5e292bb/rust/crates/domains/accounting/src/progress.rs?utm_source=chatgpt.com).

The implementation explicitly supports financial performance reporting for arbitrary date windows without waiting for monthly closure.

It also explicitly refuses to:

* Present forecasts as actual financial figures.

* Compare incomplete periods with incompatible complete periods.

* Hide unposted transactions.

Projects shall preserve these principles.

Physical project progress, estimated completion, contractual performance and recognised financial performance shall remain separate measurements.

### 3.3 Appropriation control

Existing file: `budgeting/src/appropriation_control.rs`.

The existing implementation maintains approved, committed, spent and available amounts.

The inspected source documents inherited behaviours under which:

* Spending beyond committed amounts can produce negative commitments.

* Exhausted appropriations remain marked exhausted.

* Missing monetary inputs can be interpreted as zero.

These behaviours require reconciliation within Budgeting before strict project expenditure controls can depend on them.

Projects shall consume authoritative budget decisions rather than introduce a competing appropriation engine.

### 3.4 Investment monitoring

Existing file: `finance/src/investment_monitoring.rs`.

The implementation already manages investment portfolios, holdings, valuations and historical performance measurements.

Project portfolios must not be confused with financial investment portfolios.

Projects shall administer portfolios of operational initiatives. Finance and Investment shall retain financial asset portfolios and investment performance calculations.

### 3.5 Automation

Existing file: `automation/src/task.rs`.

The implementation defines scheduled automation tasks, execution endpoints, timeouts, retries and concurrency settings.

A project task is fundamentally different from an automation task.

| Project task                    | Automation task                       |
| ------------------------------- | ------------------------------------- |
| Represents work to accomplish   | Represents executable automated work  |
| May involve people or equipment | Executed by automation infrastructure |
| Has operational dependencies    | Has execution scheduling requirements |
| Has deliverables and progress   | Has execution results                 |
| May last months or years        | Runs according to execution policies  |

Projects shall not implement another general-purpose automation engine.

### 3.6 Dependency rules

The current repository's [`dependency-rules.md`](https://github.com/Benwellonedge28/Vimbai/blob/d54b206c83021d8ca53121b4007d2d33e5e292bb/docs/architecture/dependency-rules.md?utm_source=chatgpt.com) explicitly establishes rule R5:

> A domain may not import another domain.

Projects may depend on approved common, kernel, calculation, platform and adapter components.

Coordination with Costing, Accounting, Procurement, Contracts, Sales and other business domains shall occur through published contracts and application orchestration.

### PART II — INSTITUTIONAL PURPOSE

### 4\. Universal project management

Projects shall provide comprehensive Project, Programme and Portfolio Management (PPPM).

Its responsibilities shall include:

* Project initiation and feasibility assessment coordination.

* Business cases and project authorisation.

* Project scope and requirements.

* Work breakdown structures.

* Task and activity administration.

* Project scheduling and dependency analysis.

* Critical path analysis.

* Resource planning and allocation.

* Workforce and equipment requirements.

* Project budget coordination.

* Project costing integration.

* Procurement and contract coordination.

* Project execution and physical progress.

* Milestones and deliverables.

* Quality management.

* Risk and issue administration.

* Change management.

* Project performance measurement.

* Earned value management.

* Project forecasting.

* Programme and portfolio administration.

* Commissioning and handover.

* Benefits realisation.

* Project closure and historical preservation.

Projects shall support financial and non-financial projects.

A project shall not require revenue, expenditure or commercial activity to exist.

### 5\. Supported users

| User                       | Example application                 |
| -------------------------- | ----------------------------------- |
| Individual                 | Building a house                    |
| Household                  | Home renovation                     |
| Community                  | Community water supply              |
| Sole trader                | Customer installation project       |
| Small business             | Business expansion                  |
| Manufacturer               | Factory construction                |
| Farmer                     | Irrigation development              |
| Transport operator         | Fleet expansion                     |
| Mining company             | Mine development                    |
| Construction company       | Infrastructure construction         |
| Software company           | Software development                |
| Research institution       | Scientific research                 |
| Hospital                   | Hospital expansion                  |
| Educational institution    | School development                  |
| Nonprofit                  | Humanitarian programme              |
| Government                 | National infrastructure programme   |
| International organisation | Multinational development programme |

### 6\. Supported project methodologies

| Methodology          | Support                                    |
| -------------------- | ------------------------------------------ |
| Predictive           | Baseline-driven planning                   |
| Waterfall            | Sequential stages                          |
| Agile                | Iterative delivery                         |
| Scrum                | Sprint-based work administration           |
| Kanban               | Continuous work management                 |
| Hybrid               | Combined predictive and adaptive methods   |
| Critical Path Method | Dependency-driven scheduling               |
| Critical Chain       | Resource-constrained planning              |
| PERT                 | Probabilistic duration estimation          |
| Lean                 | Waste reduction and continuous improvement |
| Stage-gate           | Controlled phase transitions               |
| Programme management | Coordinated related projects               |
| Portfolio management | Strategic selection and prioritisation     |
| Custom               | Configurable methodology profiles          |

No single project management methodology shall be mandatory for every user.

### PART III — ARCHITECTURAL RESPONSIBILITIES

### 7\. Authoritative responsibility matrix

| Component                      | Authoritative responsibility                 |
| ------------------------------ | -------------------------------------------- |
| Projects                       | Project lifecycle and operational execution  |
| Costing                        | Job costs and cost allocation                |
| Budgeting                      | Financial budgets and appropriation controls |
| Accounting                     | Financial recognition and measurement        |
| Ledger Core                    | Financial posting integrity                  |
| Ledger Services                | Financial ledger access and reconciliation   |
| Contracts                      | Contractual agreements and obligations       |
| Procurement                    | Purchasing and supplier administration       |
| Sales                          | Customer commercial operations               |
| Inventory                      | Stock and material movements                 |
| Assets                         | Asset administration and depreciation        |
| Payroll                        | Remuneration and payroll calculations        |
| Human Resources, if introduced | Workforce administration                     |
| Finance                        | Financial appraisal and financing            |
| Investment                     | Investment administration                    |
| Treasury                       | Liquidity and treasury operations            |
| Risk                           | Authoritative risk assessment                |
| Actuarial                      | Actuarial calculations                       |
| Financial Mathematics          | Financial arithmetic                         |
| Statistics                     | Statistical calculations                     |
| Valuation                      | Economic and financial valuation             |
| Environmental                  | Environmental measurement and administration |
| Calendar                       | Temporal and calendar calculations           |
| Units                          | Measurement units and conversions            |
| Currency                       | Currency definitions                         |
| Common Money                   | Exact monetary representation                |
| Economic Events                | Representation of economic occurrences       |
| Jurisdiction                   | Jurisdiction definitions                     |
| Standards                      | Standards metadata                           |
| Compliance                     | Regulatory compliance                        |
| Audit                          | Independent audit                            |
| Documents                      | Document storage and administration          |
| Workflow                       | Workflow execution                           |
| Automation                     | Automated business operations                |
| Runtime                        | Execution and distributed infrastructure     |
| Identity                       | Authoritative identity                       |
| Security                       | Security enforcement                         |
| Access Control                 | RBAC and ABAC                                |
| Events                         | Event transport                              |
| Offline Sync                   | Replication and synchronisation              |
| Intelligence                   | Reasoning and recommendations                |
| Reporting                      | General reporting infrastructure             |
| Database adapters              | Durable persistence                          |

### 8\. Architectural relationships

### Strategic objectives

Business cases · Funding · Organisational objectives

### Projects

Project · Programme · Portfolio

Scope · Planning · Scheduling · Resources · Execution · Progress · Handover

Contracts

Procurement

Costing

Budgeting

Inventory

Assets

Payroll

Risk

### Accounting

Recognition · Measurement · Capitalisation · Expenses

### Ledger Core

Authoritative financial recording

These are logical business interactions, not direct sibling-domain dependencies.

### PART IV — MASTER DIRECTORY STRUCTURE

### 9\. Proposed complete crate architecture

```text
rust/crates/domains/projects/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── PROJECTS-DESIGN.md
├── PROJECTS-CONTRACT.md
├── DOMAIN-MODEL.md
├── AUTHORITY-MATRIX.md
├── RESPONSIBILITY-BOUNDARIES.md
├── DEPENDENCY-POLICY.md
├── PROJECT-LIFECYCLE.md
├── SCHEDULING-POLICY.md
├── RESOURCE-POLICY.md
├── BASELINE-POLICY.md
├── PROGRESS-POLICY.md
├── CHANGE-CONTROL-POLICY.md
├── FINANCIAL-INTEGRATION.md
├── OFFLINE-POLICY.md
├── CONCURRENCY-POLICY.md
├── SECURITY.md
├── PRIVACY.md
├── RECOVERY.md
├── INTEROPERABILITY.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── VERIFICATION.md
├── IMPLEMENTATION-STATUS.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── context/
│   ├── registry/
│   ├── policies/
│   ├── profiles/
│   ├── initiation/
│   ├── feasibility/
│   ├── business_case/
│   ├── governance/
│   ├── stakeholders/
│   ├── scope/
│   ├── requirements/
│   ├── planning/
│   ├── work_breakdown/
│   ├── activities/
│   ├── dependencies/
│   ├── scheduling/
│   ├── baselines/
│   ├── estimation/
│   ├── resources/
│   ├── workforce/
│   ├── equipment/
│   ├── materials/
│   ├── capacity/
│   ├── assignments/
│   ├── time_tracking/
│   ├── funding/
│   ├── budget_control/
│   ├── cost_control/
│   ├── procurement/
│   ├── contracts/
│   ├── execution/
│   ├── progress/
│   ├── milestones/
│   ├── deliverables/
│   ├── quality/
│   ├── risk/
│   ├── issues/
│   ├── changes/
│   ├── performance/
│   ├── earned_value/
│   ├── forecasting/
│   ├── scenarios/
│   ├── sustainability/
│   ├── safety/
│   ├── compliance/
│   ├── communication/
│   ├── collaboration/
│   ├── methodologies/
│   ├── industries/
│   ├── programmes/
│   ├── portfolios/
│   ├── commissioning/
│   ├── handover/
│   ├── benefits/
│   ├── closure/
│   ├── lifecycle/
│   ├── evidence/
│   ├── integration/
│   ├── reconciliation/
│   ├── persistence/
│   ├── queries/
│   ├── projections/
│   ├── events/
│   ├── offline/
│   ├── synchronisation/
│   ├── concurrency/
│   ├── resilience/
│   ├── recovery/
│   ├── security/
│   ├── privacy/
│   ├── interoperability/
│   ├── migration/
│   ├── diagnostics/
│   ├── performance_budget/
│   └── verification/
│
├── configuration/
├── schemas/
├── fixtures/
├── tests/
├── benches/
├── examples/
├── verification/
├── evidence/
└── docs/
```

The architecture is a proposed target structure. Related modules may be consolidated where detailed implementation establishes that separate files would introduce unnecessary fragmentation.

### PART V — FOUNDATION

### 10\. Foundation directory

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── project.rs
├── programme.rs
├── portfolio.rs
├── revision.rs
├── operation.rs
├── errors.rs
├── outcomes.rs
├── invariants.rs
├── validation.rs
└── ports/
    ├── mod.rs
    ├── command.rs
    ├── query.rs
    ├── repository.rs
    └── authority.rs
```

### 11\. Principal domain entities

| Entity               | Purpose                                |
| -------------------- | -------------------------------------- |
| Project              | Authoritative project identity         |
| Programme            | Coordinated related projects           |
| Portfolio            | Strategic collection of initiatives    |
| ProjectCharter       | Approved project mandate               |
| ProjectScope         | Authorised project boundaries          |
| WorkPackage          | Manageable subdivision of work         |
| Activity             | Individual unit of operational work    |
| Milestone            | Significant project achievement        |
| Deliverable          | Required project output                |
| ProjectBaseline      | Approved reference plan                |
| ResourceRequirement  | Required operational capacity          |
| ResourceAssignment   | Allocated resource                     |
| ProgressObservation  | Recorded physical progress             |
| ChangeRequest        | Proposed controlled modification       |
| ProjectIssue         | Existing operational problem           |
| ProjectRiskReference | Reference to assessed uncertainty      |
| ProjectForecast      | Estimated future project outcome       |
| AcceptanceRecord     | Verified deliverable acceptance        |
| HandoverRecord       | Transfer of operational responsibility |
| ClosureRecord        | Verified project closure               |

Projects shall use shared Money, identifiers, temporal representations and measurement types wherever applicable.

### PART VI — EXECUTION CONTEXT

### 12\. Context directory

```text
src/context/
├── mod.rs
├── project_context.rs
├── book_scope.rs
├── organisation_reference.rs
├── actor_reference.rs
├── project_authority.rs
├── department_reference.rs
├── location_reference.rs
├── jurisdiction_reference.rs
├── temporal_context.rs
├── policy_snapshot.rs
├── reference_data_snapshot.rs
└── validation.rs
```

Every command shall bind to verified Book, organisation, actor, project, revision and authority evidence.

No operation shall depend on an unverified client assertion or mutable global selected project.

### PART VII — PROJECT REGISTRY

### 13\. Registry directory

```text
src/registry/
├── mod.rs
├── project_register.rs
├── registration.rs
├── project_numbering.rs
├── project_classification.rs
├── external_identifier.rs
├── project_owner_reference.rs
├── project_manager_reference.rs
├── sponsor_reference.rs
├── department_reference.rs
├── parent_project_reference.rs
├── programme_membership.rs
├── portfolio_membership.rs
├── duplicate_detection.rs
├── archival_reference.rs
└── reconciliation.rs
```

The registry shall support independent projects, subprojects, programmes, portfolios and externally administered projects.

A project shall have stable identity throughout its lifetime, including changes to its name, management, funding or organisational structure.

### PART VIII — POLICIES AND PROFILES

### 14\. Policies directory

```text
src/policies/
├── mod.rs
├── policy_reference.rs
├── policy_version.rs
├── applicability.rs
├── initiation_policy.rs
├── approval_policy.rs
├── planning_policy.rs
├── scheduling_policy.rs
├── resource_policy.rs
├── progress_policy.rs
├── baseline_policy.rs
├── change_policy.rs
├── expenditure_control_reference.rs
├── quality_policy.rs
├── handover_policy.rs
├── closure_policy.rs
└── resolution.rs
```

### 15\. Profiles directory

```text
src/profiles/
├── mod.rs
├── project_profile.rs
├── profile_registry.rs
├── capability_requirements.rs
├── configuration.rs
├── personal/
│   ├── mod.rs
│   └── personal_project.rs
├── household/
│   ├── mod.rs
│   └── household_project.rs
├── community/
│   ├── mod.rs
│   └── community_project.rs
├── commercial/
│   ├── mod.rs
│   ├── sole_trader.rs
│   ├── small_business.rs
│   └── enterprise.rs
├── institutional/
│   ├── mod.rs
│   ├── nonprofit.rs
│   ├── government.rs
│   └── international.rs
└── custom/
    ├── mod.rs
    └── profile_binding.rs
```

Adding another Book type shall require adapting its project profile and capability bindings, not rewriting the entire Projects crate.

### PART IX — PROJECT INITIATION

### 16\. Initiation directory

```text
src/initiation/
├── mod.rs
├── project_proposal.rs
├── project_request.rs
├── project_purpose.rs
├── strategic_alignment.rs
├── problem_statement.rs
├── opportunity_statement.rs
├── preliminary_scope.rs
├── preliminary_requirements.rs
├── preliminary_resource_estimate.rs
├── preliminary_cost_reference.rs
├── project_sponsor.rs
├── project_charter.rs
├── authorisation_reference.rs
├── initiation_decision.rs
└── registration.rs
```

Projects may originate from customer contracts, government programmes, organisational strategies, internal investment decisions, community needs or individual objectives.

A proposed project shall remain distinguishable from an approved project.

### PART X — FEASIBILITY

### 17\. Feasibility directory

```text
src/feasibility/
├── mod.rs
├── feasibility_case.rs
├── feasibility_requirement.rs
├── technical_feasibility.rs
├── operational_feasibility.rs
├── resource_feasibility.rs
├── schedule_feasibility.rs
├── commercial_feasibility_reference.rs
├── financial_feasibility_reference.rs
├── legal_feasibility_reference.rs
├── environmental_feasibility_reference.rs
├── social_feasibility_reference.rs
├── risk_assessment_reference.rs
├── alternatives.rs
├── assumptions.rs
├── constraints.rs
└── feasibility_outcome.rs
```

Finance shall remain responsible for financial appraisal.

Projects shall coordinate the feasibility assessment and preserve its supporting evidence.

### PART XI — BUSINESS CASE

### 18\. Business case directory

```text
src/business_case/
├── mod.rs
├── business_case.rs
├── strategic_objective.rs
├── expected_outcome.rs
├── expected_benefit.rs
├── investment_reference.rs
├── cost_estimate_reference.rs
├── funding_reference.rs
├── financial_appraisal/
│   ├── mod.rs
│   ├── npv_reference.rs
│   ├── irr_reference.rs
│   ├── payback_reference.rs
│   ├── profitability_reference.rs
│   └── sensitivity_reference.rs
├── alternative_analysis.rs
├── assumptions.rs
├── decision_reference.rs
└── business_case_revision.rs
```

The existing Finance implementations of net present value, internal rate of return and payback shall be reused through approved interfaces.

No competing financial appraisal formulas shall be introduced.

### PART XII — PROJECT GOVERNANCE

### 19\. Governance directory

```text
src/governance/
├── mod.rs
├── governance_profile.rs
├── project_sponsor_reference.rs
├── steering_committee_reference.rs
├── project_manager_reference.rs
├── project_board_reference.rs
├── responsibility_assignment.rs
├── raci_matrix.rs
├── decision_authority.rs
├── delegated_authority_reference.rs
├── stage_gate.rs
├── approval_requirement.rs
├── escalation_requirement.rs
├── decision_register.rs
└── governance_review.rs
```

Projects shall administer business governance requirements.

Identity, Access Control, Security and Workflow shall provide their respective enforcement and execution capabilities.

### PART XIII — STAKEHOLDERS

### 20\. Stakeholders directory

```text
src/stakeholders/
├── mod.rs
├── stakeholder_reference.rs
├── stakeholder_register.rs
├── stakeholder_role.rs
├── stakeholder_interest.rs
├── influence_assessment.rs
├── engagement_requirement.rs
├── engagement_plan.rs
├── consultation_record.rs
├── feedback_reference.rs
├── communication_requirement.rs
└── reconciliation.rs
```

Projects shall reference authoritative people and organisation records rather than create another identity registry.

### PART XIV — PROJECT SCOPE

### 21\. Scope directory

```text
src/scope/
├── mod.rs
├── scope_statement.rs
├── scope_boundary.rs
├── included_work.rs
├── excluded_work.rs
├── assumptions.rs
├── constraints.rs
├── acceptance_criteria.rs
├── scope_baseline.rs
├── scope_validation.rs
├── scope_verification.rs
├── scope_deviation.rs
└── scope_change_reference.rs
```

Scope shall define what the project is authorised to accomplish.

Unapproved additional work must remain visible as a scope deviation or change request.

### PART XV — REQUIREMENTS MANAGEMENT

### 22\. Requirements directory

```text
src/requirements/
├── mod.rs
├── requirement.rs
├── requirement_register.rs
├── requirement_source.rs
├── functional_requirement.rs
├── nonfunctional_requirement.rs
├── operational_requirement.rs
├── regulatory_requirement_reference.rs
├── contractual_requirement_reference.rs
├── requirement_priority.rs
├── requirement_dependency.rs
├── acceptance_criteria.rs
├── requirement_traceability.rs
├── requirement_verification.rs
└── requirement_change.rs
```

Every applicable requirement shall be traceable to its origin, implementation work and verification evidence.

### PART XVI — PROJECT PLANNING

### 23\. Planning directory

```text
src/planning/
├── mod.rs
├── project_plan.rs
├── planning_revision.rs
├── planning_horizon.rs
├── planning_assumption.rs
├── planning_constraint.rs
├── execution_strategy.rs
├── phase_plan.rs
├── resource_plan.rs
├── procurement_plan_reference.rs
├── contract_plan_reference.rs
├── budget_plan_reference.rs
├── risk_plan_reference.rs
├── quality_plan.rs
├── communication_plan.rs
├── rolling_wave_planning.rs
├── integrated_plan.rs
└── planning_validation.rs
```

Projects shall integrate operational plans without copying the authoritative plans of other domains.

### PART XVII — WORK BREAKDOWN STRUCTURE

### 24\. Work breakdown directory

```text
src/work_breakdown/
├── mod.rs
├── work_breakdown_structure.rs
├── work_breakdown_node.rs
├── work_package.rs
├── control_account_reference.rs
├── planning_package.rs
├── decomposition.rs
├── hierarchy.rs
├── numbering.rs
├── dictionary.rs
├── responsibility_reference.rs
├── deliverable_binding.rs
├── cost_object_reference.rs
├── progress_rollup.rs
├── hierarchy_validation.rs
└── revision.rs
```

### 25\. Example work breakdown structure

### Hospital construction project

1\. Planning and design

1.1 Feasibility study

1.2 Architectural design

1.3 Engineering design

2\. Construction

2.1 Site preparation

2.2 Foundations

2.3 Structural works

2.4 Electrical installation

3\. Commissioning

3.1 Equipment installation

3.2 Operational testing

3.3 Final inspection

4\. Handover

4.1 Acceptance

4.2 Asset transfer

4.3 Project closure

The hierarchy shall support configurable depth, bounded traversal and cycle prevention.

Financial costs shall be attributed through authoritative cost-object references.

### PART XVIII — ACTIVITIES AND TASKS

### 26\. Activities directory

```text
src/activities/
├── mod.rs
├── activity.rs
├── activity_register.rs
├── activity_type.rs
├── activity_status.rs
├── activity_requirement.rs
├── activity_duration.rs
├── activity_effort.rs
├── activity_priority.rs
├── activity_owner.rs
├── activity_assignment.rs
├── activity_constraint.rs
├── activity_checklist.rs
├── activity_completion.rs
├── recurring_activity.rs
├── activity_revision.rs
└── validation.rs
```

Activities shall distinguish duration, effort, quantity, completion and resource consumption.

Ten days of elapsed time shall not automatically mean ten person-days of work.

### PART XIX — DEPENDENCIES

### 27\. Dependencies directory

```text
src/dependencies/
├── mod.rs
├── dependency.rs
├── dependency_graph.rs
├── dependency_type.rs
├── finish_to_start.rs
├── start_to_start.rs
├── finish_to_finish.rs
├── start_to_finish.rs
├── lead.rs
├── lag.rs
├── external_dependency.rs
├── cross_project_dependency.rs
├── contractual_dependency_reference.rs
├── cycle_detection.rs
├── topological_order.rs
├── dependency_validation.rs
└── impact_analysis.rs
```

Dependencies shall support all four standard activity relationship types.

Cycles that make an executable schedule invalid shall be rejected or explicitly represented as unresolved planning problems.

### PART XX — PROJECT SCHEDULING

### 28\. Scheduling directory

```text
src/scheduling/
├── mod.rs
├── schedule.rs
├── schedule_revision.rs
├── scheduling_context.rs
├── calendar_reference.rs
├── working_time_reference.rs
├── scheduling_constraint.rs
├── scheduling_result.rs
│
├── critical_path/
│   ├── mod.rs
│   ├── forward_pass.rs
│   ├── backward_pass.rs
│   ├── earliest_start.rs
│   ├── earliest_finish.rs
│   ├── latest_start.rs
│   ├── latest_finish.rs
│   ├── total_float.rs
│   ├── free_float.rs
│   ├── critical_activity.rs
│   └── critical_path_result.rs
│
├── critical_chain/
│   ├── mod.rs
│   ├── resource_constraint.rs
│   ├── chain_selection.rs
│   ├── project_buffer.rs
│   ├── feeding_buffer.rs
│   └── buffer_monitoring.rs
│
├── probabilistic/
│   ├── mod.rs
│   ├── duration_distribution_reference.rs
│   ├── pert_reference.rs
│   ├── simulation_reference.rs
│   ├── completion_probability.rs
│   └── uncertainty_result.rs
│
├── optimisation/
│   ├── mod.rs
│   ├── resource_levelling.rs
│   ├── resource_smoothing.rs
│   ├── schedule_compression.rs
│   ├── crashing_scenario.rs
│   ├── fast_tracking_scenario.rs
│   ├── objective.rs
│   └── solution_validation.rs
│
└── recalculation/
    ├── mod.rs
    ├── incremental_recalculation.rs
    ├── affected_activity.rs
    ├── schedule_invalidation.rs
    ├── rescheduling.rs
    └── reconciliation.rs
```

Projects shall own project-specific scheduling algorithms.

Calendar shall supply temporal calculations. Runtime shall provide execution resources. Statistics shall supply shared probabilistic mathematics.

### 29\. Illustrative project schedule

### Project Gantt chart

Illustrative schedule · 18 weeks

Highlight critical path

Critical activity

Other activity

Schedule calculations shall be reproducible from the applicable activity graph, duration estimates, calendars, constraints and resource assumptions.

Optimisation shall never silently change an approved baseline.

### PART XXI — BASELINES

### 30\. Baselines directory

```text
src/baselines/
├── mod.rs
├── project_baseline.rs
├── baseline_version.rs
├── scope_baseline.rs
├── schedule_baseline.rs
├── resource_baseline.rs
├── cost_baseline_reference.rs
├── budget_baseline_reference.rs
├── performance_measurement_baseline.rs
├── baseline_approval.rs
├── baseline_activation.rs
├── baseline_comparison.rs
├── rebaseline_request.rs
├── supersession.rs
└── historical_reconstruction.rs
```

Approved baselines shall remain historically preserved.

Projects shall distinguish the original baseline, current approved baseline, actual performance and latest forecast.

Rebaselining shall not conceal historical overruns or delays.

### PART XXII — ESTIMATION

### 31\. Estimation directory

```text
src/estimation/
├── mod.rs
├── estimate.rs
├── estimate_revision.rs
├── estimate_assumption.rs
├── estimate_confidence.rs
├── duration_estimate.rs
├── effort_estimate.rs
├── quantity_estimate.rs
├── resource_estimate.rs
├── cost_estimate_reference.rs
├── analogous_estimation.rs
├── parametric_estimation.rs
├── bottom_up_estimation.rs
├── three_point_estimation.rs
├── expert_estimate.rs
├── historical_reference.rs
├── estimate_validation.rs
└── estimate_reconciliation.rs
```

Estimates shall preserve their assumptions, methodology, uncertainty and evidence.

Estimated figures shall never be presented as recorded actuals.

### PART XXIII — RESOURCE MANAGEMENT

### 32\. Resources directory

```text
src/resources/
├── mod.rs
├── resource_reference.rs
├── resource_requirement.rs
├── resource_category.rs
├── resource_breakdown_structure.rs
├── resource_pool_reference.rs
├── resource_availability.rs
├── resource_calendar_reference.rs
├── resource_constraint.rs
├── resource_request.rs
├── resource_reservation.rs
├── resource_allocation.rs
├── resource_release.rs
├── resource_substitution.rs
├── resource_conflict.rs
├── resource_utilisation.rs
└── reconciliation.rs
```

Projects shall own project resource requirements and assignments, not the underlying workforce, asset or inventory records.

### 33\. Supported resource families

| Resource            | Authoritative source                        |
| ------------------- | ------------------------------------------- |
| Employees           | Workforce authority                         |
| Contractors         | Contracts and Procurement                   |
| Machinery           | Assets                                      |
| Vehicles            | Transport and Assets                        |
| Raw materials       | Inventory                                   |
| Consumables         | Inventory                                   |
| Financial resources | Budgeting and Treasury                      |
| Facilities          | Assets or applicable facility authority     |
| Computing resources | Runtime or approved external infrastructure |
| External services   | Procurement and Contracts                   |

### PART XXIV — WORKFORCE

### 34\. Workforce directory

```text
src/workforce/
├── mod.rs
├── worker_reference.rs
├── project_team.rs
├── team_membership.rs
├── role_requirement.rs
├── skill_requirement.rs
├── competency_reference.rs
├── certification_reference.rs
├── workforce_availability.rs
├── shift_requirement.rs
├── workforce_assignment.rs
├── contractor_reference.rs
├── labour_effort.rs
├── labour_cost_reference.rs
├── workforce_conflict.rs
└── reconciliation.rs
```

Payroll calculations, employee master records, leave balances and employment contracts shall remain outside Projects.

### PART XXV — EQUIPMENT

### 35\. Equipment directory

```text
src/equipment/
├── mod.rs
├── equipment_reference.rs
├── equipment_requirement.rs
├── equipment_availability.rs
├── equipment_reservation.rs
├── equipment_assignment.rs
├── operating_time.rs
├── utilisation_observation.rs
├── downtime_observation.rs
├── maintenance_reference.rs
├── equipment_cost_reference.rs
├── equipment_release.rs
└── reconciliation.rs
```

Projects shall not calculate another depreciation schedule or maintain a competing fixed asset register.

### PART XXVI — MATERIALS

### 36\. Materials directory

```text
src/materials/
├── mod.rs
├── material_reference.rs
├── material_requirement.rs
├── bill_of_quantities.rs
├── quantity_requirement.rs
├── material_schedule.rs
├── reservation_reference.rs
├── procurement_request_reference.rs
├── delivery_reference.rs
├── consumption_reference.rs
├── waste_reference.rs
├── return_reference.rs
├── shortage_detection.rs
└── reconciliation.rs
```

Inventory shall own stock balances, movements and inventory valuation.

Projects shall administer material requirements and reference verified inventory outcomes.

### PART XXVII — CAPACITY AND ASSIGNMENTS

### 37\. Capacity directory

```text
src/capacity/
├── mod.rs
├── capacity_requirement.rs
├── capacity_availability.rs
├── capacity_window.rs
├── capacity_constraint.rs
├── capacity_demand.rs
├── capacity_gap.rs
├── overload_detection.rs
├── underutilisation_detection.rs
├── cross_project_capacity.rs
└── capacity_forecast.rs
```

### 38\. Assignments directory

```text
src/assignments/
├── mod.rs
├── assignment.rs
├── assignment_requirement.rs
├── assignment_authority.rs
├── assignment_period.rs
├── assignment_quantity.rs
├── assignment_confirmation.rs
├── assignment_conflict.rs
├── reassignment.rs
├── assignment_release.rs
└── reconciliation.rs
```

Concurrent project assignments must not allocate exclusive resources beyond their authoritative available capacity.

### PART XXVIII — TIME TRACKING

### 39\. Time tracking directory

```text
src/time_tracking/
├── mod.rs
├── timesheet.rs
├── time_entry.rs
├── activity_time.rs
├── billable_time.rs
├── nonbillable_time.rs
├── overtime_reference.rs
├── time_entry_evidence.rs
├── time_entry_approval.rs
├── time_entry_correction.rs
├── payroll_reference.rs
├── costing_reference.rs
└── reconciliation.rs
```

Time records shall provide authorised inputs to Payroll, Costing and Invoicing.

They shall not independently calculate wages or create financial postings.

### PART XXIX — PROJECT FUNDING

### 40\. Funding directory

```text
src/funding/
├── mod.rs
├── funding_requirement.rs
├── funding_source_reference.rs
├── funding_agreement_reference.rs
├── funding_allocation_reference.rs
├── funding_condition_reference.rs
├── restricted_funding_reference.rs
├── grant_reference.rs
├── appropriation_reference.rs
├── loan_reference.rs
├── equity_funding_reference.rs
├── funding_schedule_reference.rs
├── funding_gap.rs
└── reconciliation.rs
```

Projects shall support internally funded, debt-funded, grant-funded, donor-funded and publicly appropriated projects.

Funding availability shall remain an authoritative financial decision.

### PART XXX — BUDGET CONTROL

### 41\. Budget control directory

```text
src/budget_control/
├── mod.rs
├── project_budget_reference.rs
├── budget_baseline_reference.rs
├── work_package_budget_reference.rs
├── appropriation_reference.rs
├── budget_authority_reference.rs
├── expenditure_request.rs
├── commitment_reference.rs
├── budget_control_result.rs
├── budget_variance_reference.rs
├── budget_change_request.rs
├── contingency_reference.rs
├── management_reserve_reference.rs
└── reconciliation.rs
```

Projects shall not establish a second budget register.

Every controlled expenditure shall obtain the applicable Budgeting decision before proceeding.

Budget availability shall not be inferred from stale project dashboard figures.

### PART XXXI — PROJECT COST CONTROL

### 42\. Cost control directory

```text
src/cost_control/
├── mod.rs
├── project_cost_object.rs
├── job_reference.rs
├── work_package_cost_reference.rs
├── direct_cost_reference.rs
├── indirect_cost_reference.rs
├── labour_cost_reference.rs
├── equipment_cost_reference.rs
├── material_cost_reference.rs
├── overhead_reference.rs
├── actual_cost_reference.rs
├── committed_cost_reference.rs
├── accrued_cost_reference.rs
├── cost_variance_reference.rs
├── cost_forecast_reference.rs
├── cost_allocation_reference.rs
└── reconciliation.rs
```

The existing `costing/src/job_costing.rs` shall remain the authority for its job cost records.

Projects shall establish the relationship between projects, work packages and existing costing jobs.

### 43\. Cost relationship model

### Project

Operational project identity

Work package A

Costing job references

Work package B

Costing job references

### Costing

Actual costs · Allocation · Job settlements

### Accounting and Ledger Core

Recognised and posted financial consequences

Cost attribution shall prevent double-counting when one costing job relates to multiple work packages.

### PART XXXII — PROCUREMENT INTEGRATION

### 44\. Procurement directory

```text
src/procurement/
├── mod.rs
├── procurement_requirement.rs
├── procurement_schedule.rs
├── procurement_plan_reference.rs
├── requisition_reference.rs
├── tender_reference.rs
├── supplier_reference.rs
├── purchase_order_reference.rs
├── delivery_reference.rs
├── inspection_reference.rs
├── procurement_delay.rs
├── procurement_dependency.rs
└── reconciliation.rs
```

Projects shall identify what must be acquired and when.

Procurement shall administer sourcing, tenders, suppliers, purchase orders and acquisition decisions.

### PART XXXIII — CONTRACT INTEGRATION

### 45\. Contracts directory

```text
src/contracts/
├── mod.rs
├── project_contract_reference.rs
├── customer_contract_reference.rs
├── supplier_contract_reference.rs
├── subcontract_reference.rs
├── statement_of_work_reference.rs
├── contractual_obligation_reference.rs
├── contractual_milestone_reference.rs
├── performance_requirement_reference.rs
├── variation_reference.rs
├── retention_reference.rs
├── claim_reference.rs
├── acceptance_reference.rs
└── reconciliation.rs
```

Projects shall administer operational execution of contracted work.

Contracts shall remain authoritative for contractual terms, amendments, execution evidence and legal obligations.

### PART XXXIV — PROJECT EXECUTION

### 46\. Execution directory

```text
src/execution/
├── mod.rs
├── execution_plan.rs
├── execution_authorisation.rs
├── work_release.rs
├── activity_start.rs
├── activity_pause.rs
├── activity_resume.rs
├── activity_completion.rs
├── work_package_execution.rs
├── daily_work_record.rs
├── site_record.rs
├── execution_exception.rs
├── operational_event.rs
├── execution_evidence.rs
└── reconciliation.rs
```

Every significant execution event shall preserve its originating operation, effective time, recorded time, actor, project revision and evidence.

### PART XXXV — PHYSICAL PROGRESS

### 47\. Progress directory

```text
src/progress/
├── mod.rs
├── progress_observation.rs
├── progress_measurement.rs
├── progress_method.rs
├── progress_evidence.rs
├── quantity_based_progress.rs
├── milestone_based_progress.rs
├── weighted_progress.rs
├── units_completed.rs
├── effort_based_progress.rs
├── zero_hundred_method.rs
├── fifty_fifty_method.rs
├── apportioned_effort.rs
├── level_of_effort.rs
├── work_package_progress.rs
├── project_progress.rs
├── progress_correction.rs
├── progress_validation.rs
└── reconciliation.rs
```

### 48\. Independent progress dimensions

| Dimension            | Meaning                             |
| -------------------- | ----------------------------------- |
| Physical progress    | Actual work completed               |
| Schedule progress    | Work completed relative to schedule |
| Financial progress   | Actual financial expenditure        |
| Contractual progress | Contractual obligations fulfilled   |
| Billing progress     | Amount invoiced                     |
| Cash progress        | Amount paid or received             |
| Quality progress     | Work verified and accepted          |

A project that has consumed 80% of its budget may have completed only 40% of its physical work.

These measurements must never be treated as interchangeable.

### PART XXXVI — MILESTONES AND DELIVERABLES

### 49\. Milestones directory

```text
src/milestones/
├── mod.rs
├── milestone.rs
├── milestone_register.rs
├── milestone_requirement.rs
├── milestone_dependency.rs
├── planned_completion.rs
├── forecast_completion.rs
├── actual_completion.rs
├── completion_evidence.rs
├── milestone_acceptance.rs
├── contractual_reference.rs
├── billing_trigger_reference.rs
└── reconciliation.rs
```

### 50\. Deliverables directory

```text
src/deliverables/
├── mod.rs
├── deliverable.rs
├── deliverable_register.rs
├── deliverable_requirement.rs
├── deliverable_version.rs
├── responsible_party_reference.rs
├── document_reference.rs
├── acceptance_criteria.rs
├── submission.rs
├── inspection_reference.rs
├── acceptance.rs
├── rejection.rs
├── rework_request.rs
└── completion.rs
```

Milestone completion shall not automatically create revenue or trigger an invoice unless the applicable contractual and financial requirements are satisfied.

### PART XXXVII — QUALITY MANAGEMENT

### 51\. Quality directory

```text
src/quality/
├── mod.rs
├── quality_plan.rs
├── quality_requirement.rs
├── quality_standard_reference.rs
├── inspection_plan.rs
├── inspection_requirement.rs
├── inspection_evidence.rs
├── test_requirement.rs
├── test_result_reference.rs
├── acceptance_criteria.rs
├── nonconformance.rs
├── defect_reference.rs
├── corrective_action.rs
├── preventive_action.rs
├── rework_reference.rs
├── quality_acceptance.rs
└── reconciliation.rs
```

Projects shall administer project-specific quality requirements and acceptance.

Specialised laboratory, manufacturing or inspection systems shall remain authoritative for their measurements.

### PART XXXVIII — PROJECT RISK

### 52\. Risk directory

```text
src/risk/
├── mod.rs
├── project_risk_reference.rs
├── risk_register_view.rs
├── risk_identification.rs
├── risk_owner_reference.rs
├── risk_assessment_reference.rs
├── schedule_risk_reference.rs
├── cost_risk_reference.rs
├── resource_risk_reference.rs
├── contractual_risk_reference.rs
├── environmental_risk_reference.rs
├── risk_response_plan.rs
├── mitigation_activity.rs
├── contingency_reference.rs
├── risk_trigger.rs
├── residual_risk_reference.rs
└── reconciliation.rs
```

Risk shall remain authoritative for probability, severity, exposure and risk measurement.

Projects shall administer project-specific responses and mitigation activities.

### PART XXXIX — ISSUES

### 53\. Issues directory

```text
src/issues/
├── mod.rs
├── project_issue.rs
├── issue_register.rs
├── issue_category.rs
├── issue_priority.rs
├── issue_owner.rs
├── issue_impact.rs
├── issue_dependency.rs
├── resolution_plan.rs
├── escalation_reference.rs
├── corrective_action.rs
├── resolution_evidence.rs
└── closure.rs
```

A risk represents uncertainty about future outcomes. An issue represents an existing problem requiring administration.

### PART XL — CHANGE CONTROL

### 54\. Changes directory

```text
src/changes/
├── mod.rs
├── change_request.rs
├── change_register.rs
├── change_reason.rs
├── scope_change.rs
├── requirement_change.rs
├── schedule_change.rs
├── resource_change.rs
├── quality_change.rs
├── cost_impact_reference.rs
├── budget_impact_reference.rs
├── contractual_impact_reference.rs
├── risk_impact_reference.rs
├── dependency_impact.rs
├── integrated_impact_assessment.rs
├── change_approval_reference.rs
├── change_rejection.rs
├── change_implementation.rs
├── baseline_revision_reference.rs
└── verification.rs
```

Changes shall be evaluated across scope, schedule, resources, financial consequences, contracts, quality and risk.

Unapproved changes shall not silently alter approved project baselines.

### PART XLI — PROJECT PERFORMANCE

### 55\. Performance directory

```text
src/performance/
├── mod.rs
├── performance_measure.rs
├── measurement_context.rs
├── performance_period.rs
├── physical_performance.rs
├── schedule_performance.rs
├── resource_performance.rs
├── quality_performance.rs
├── financial_performance_reference.rs
├── contractual_performance_reference.rs
├── productivity_measure.rs
├── variance_reference.rs
├── trend_reference.rs
├── performance_threshold.rs
├── performance_exception.rs
└── reconciliation.rs
```

Performance shall be available continuously for authorised date windows.

Users shall not have to wait until month-end or year-end to understand project performance.

### PART XLII — EARNED VALUE MANAGEMENT

### 56\. Earned value directory

```text
src/earned_value/
├── mod.rs
├── measurement_baseline.rs
├── measurement_method.rs
├── planned_value.rs
├── earned_value.rs
├── actual_cost_reference.rs
├── budget_at_completion_reference.rs
├── measurement_snapshot.rs
├── schedule_variance.rs
├── cost_variance.rs
├── schedule_performance_index.rs
├── cost_performance_index.rs
├── estimate_at_completion.rs
├── estimate_to_complete.rs
├── variance_at_completion.rs
├── to_complete_performance_index.rs
├── calculation_reference.rs
├── measurement_validation.rs
└── reconciliation.rs
```

Projects shall own earned value measurement methodology and its project-specific inputs.

Reusable arithmetic shall be delegated to existing calculation authorities or consolidated into an appropriate calculations component after inspection.

### 57\. Earned value measurements

| Measurement | Definition             |
| ----------- | ---------------------- |
| PV          | Planned value          |
| EV          | Earned value           |
| AC          | Actual cost            |
| BAC         | Budget at completion   |
| CV          | EV − AC                |
| SV          | EV − PV                |
| CPI         | EV ÷ AC                |
| SPI         | EV ÷ PV                |
| EAC         | Estimate at completion |
| ETC         | Estimate to complete   |
| VAC         | BAC − EAC              |

### 58\. Interactive earned value example

### Project performance calculator

Illustrative earned value analysis

Budget at completion ($)

Planned value ($)

Earned value ($)

Actual cost ($)

Planned value

$500,000.00

Earned value

$400,000.00

Actual cost

$450,000.00

Cost variance

### -$50,000.00

Schedule variance

### -$100,000.00

Cost performance index

### 0.889

Schedule performance index

### 0.800

Estimated cost at completion

### $1,125,000.00

Estimated remaining cost

$675,000.00

Forecast budget variance

-$125,000.00

Forecast assumes current cost efficiency continues. Schedule variance is expressed in budget-value units, not days.

The production implementation shall use exact shared decimal arithmetic, not the floating-point arithmetic used in this illustrative calculator.

Undefined ratios must remain undefined rather than silently becoming zero.

### PART XLIII — PROJECT FORECASTING

### 59\. Forecasting directory

```text
src/forecasting/
├── mod.rs
├── forecast.rs
├── forecast_revision.rs
├── forecast_assumption.rs
├── forecast_method.rs
├── completion_date_forecast.rs
├── remaining_duration_forecast.rs
├── resource_demand_forecast.rs
├── material_demand_forecast.rs
├── cost_forecast_reference.rs
├── cash_flow_forecast_reference.rs
├── funding_forecast_reference.rs
├── revenue_forecast_reference.rs
├── uncertainty_reference.rs
├── confidence_interval_reference.rs
├── forecast_comparison.rs
└── forecast_validation.rs
```

### 60\. Illustrative project performance trajectory

Forecasts shall be explicitly identified as estimates and retain their applicable assumptions.

The actual financial figures shall originate from authoritative financial records.

### PART XLIV — SCENARIO MANAGEMENT

### 61\. Scenarios directory

```text
src/scenarios/
├── mod.rs
├── scenario.rs
├── scenario_revision.rs
├── scenario_assumption.rs
├── baseline_reference.rs
├── schedule_scenario.rs
├── resource_scenario.rs
├── procurement_scenario.rs
├── funding_scenario_reference.rs
├── cost_scenario_reference.rs
├── risk_scenario_reference.rs
├── sensitivity_reference.rs
├── scenario_comparison.rs
├── scenario_selection.rs
└── scenario_promotion.rs
```

Scenarios shall allow users to evaluate alternatives without changing actual records or approved plans.

An accepted scenario must pass applicable change controls before becoming an operational baseline.

### PART XLV — SUSTAINABILITY

### 62\. Sustainability directory

```text
src/sustainability/
├── mod.rs
├── sustainability_requirement.rs
├── environmental_objective.rs
├── emissions_reference.rs
├── energy_consumption_reference.rs
├── water_consumption_reference.rs
├── material_consumption_reference.rs
├── waste_reference.rs
├── biodiversity_reference.rs
├── social_impact_reference.rs
├── sustainability_milestone.rs
├── sustainability_evidence.rs
└── reconciliation.rs
```

Environmental shall own environmental calculations and measurement records.

Projects shall administer project sustainability objectives and track verified results.

### PART XLVI — SAFETY AND COMPLIANCE

### 63\. Safety directory

```text
src/safety/
├── mod.rs
├── project_safety_requirement.rs
├── safety_plan_reference.rs
├── hazard_reference.rs
├── safety_assessment_reference.rs
├── permit_to_work_reference.rs
├── safety_inspection_reference.rs
├── incident_reference.rs
├── stop_work_requirement.rs
├── corrective_action_reference.rs
└── safety_verification.rs
```

### 64\. Compliance directory

```text
src/compliance/
├── mod.rs
├── compliance_requirement_reference.rs
├── jurisdiction_reference.rs
├── regulatory_approval_reference.rs
├── construction_permit_reference.rs
├── environmental_permit_reference.rs
├── professional_certification_reference.rs
├── inspection_requirement_reference.rs
├── compliance_deadline.rs
├── compliance_evidence.rs
├── compliance_exception.rs
└── reconciliation.rs
```

Projects shall not autonomously certify regulatory compliance or physical safety.

Such decisions require applicable authoritative evidence.

### PART XLVII — COMMUNICATION AND COLLABORATION

### 65\. Communication directory

```text
src/communication/
├── mod.rs
├── communication_plan.rs
├── communication_requirement.rs
├── stakeholder_reference.rs
├── meeting_reference.rs
├── meeting_decision.rs
├── action_item.rs
├── status_update.rs
├── progress_report_reference.rs
├── escalation_request.rs
└── notification_request.rs
```

### 66\. Collaboration directory

```text
src/collaboration/
├── mod.rs
├── collaboration_context.rs
├── contributor_reference.rs
├── project_comment.rs
├── activity_comment.rs
├── document_reference.rs
├── review_request.rs
├── review_response.rs
├── shared_plan_reference.rs
├── concurrent_edit_reference.rs
└── collaboration_evidence.rs
```

Notifications, Documents and Events shall provide delivery, storage and transport infrastructure.

Projects shall provide the business context.

### PART XLVIII — PROJECT METHODOLOGIES

### 67\. Methodologies directory

```text
src/methodologies/
├── mod.rs
├── methodology_profile.rs
├── methodology_registry.rs
├── applicability.rs
│
├── predictive/
│   ├── mod.rs
│   ├── phase.rs
│   ├── phase_gate.rs
│   ├── baseline_requirement.rs
│   └── completion_requirement.rs
│
├── agile/
│   ├── mod.rs
│   ├── backlog.rs
│   ├── backlog_item.rs
│   ├── epic.rs
│   ├── feature.rs
│   ├── user_story.rs
│   ├── iteration.rs
│   ├── increment.rs
│   ├── release_reference.rs
│   └── acceptance.rs
│
├── scrum/
│   ├── mod.rs
│   ├── sprint.rs
│   ├── sprint_goal.rs
│   ├── sprint_backlog.rs
│   ├── sprint_review.rs
│   ├── retrospective.rs
│   └── velocity_measure.rs
│
├── kanban/
│   ├── mod.rs
│   ├── workflow_stage.rs
│   ├── work_in_progress_policy.rs
│   ├── throughput_measure.rs
│   ├── cycle_time.rs
│   └── lead_time.rs
│
├── lean/
│   ├── mod.rs
│   ├── value_stream_reference.rs
│   ├── waste_observation.rs
│   └── improvement_activity.rs
│
├── hybrid/
│   ├── mod.rs
│   ├── methodology_binding.rs
│   ├── phase_iteration_mapping.rs
│   └── governance_binding.rs
│
└── custom/
    ├── mod.rs
    └── methodology_configuration.rs
```

These methodologies shall reuse the same authoritative activities, requirements, deliverables and progress records.

A Scrum backlog item shall not require a competing project task database.

### PART XLIX — INDUSTRY PROFILES

### 68\. Industries directory

```text
src/industries/
├── mod.rs
├── industry_profile.rs
├── industry_registry.rs
├── applicability.rs
│
├── construction/
│   ├── mod.rs
│   ├── site_profile.rs
│   ├── bill_of_quantities_profile.rs
│   ├── subcontract_profile.rs
│   ├── progress_certification.rs
│   ├── variation_profile.rs
│   └── handover_profile.rs
│
├── infrastructure/
│   ├── mod.rs
│   ├── roads.rs
│   ├── bridges.rs
│   ├── railways.rs
│   ├── airports.rs
│   ├── water_infrastructure.rs
│   └── public_utilities.rs
│
├── energy/
│   ├── mod.rs
│   ├── generation_project.rs
│   ├── transmission_project.rs
│   ├── distribution_project.rs
│   └── renewable_energy_project.rs
│
├── manufacturing/
│   ├── mod.rs
│   ├── factory_project.rs
│   ├── production_line_project.rs
│   └── equipment_installation.rs
│
├── mining/
│   ├── mod.rs
│   ├── exploration_project.rs
│   ├── mine_development.rs
│   └── rehabilitation_project.rs
│
├── agriculture/
│   ├── mod.rs
│   ├── farm_development.rs
│   ├── irrigation_project.rs
│   └── agricultural_expansion.rs
│
├── technology/
│   ├── mod.rs
│   ├── software_development.rs
│   ├── system_implementation.rs
│   ├── data_migration.rs
│   └── infrastructure_deployment.rs
│
├── research/
│   ├── mod.rs
│   ├── research_project.rs
│   ├── experimental_milestone.rs
│   └── research_deliverable.rs
│
├── healthcare/
│   ├── mod.rs
│   ├── hospital_project.rs
│   └── healthcare_programme.rs
│
├── education/
│   ├── mod.rs
│   ├── school_project.rs
│   └── educational_programme.rs
│
├── humanitarian/
│   ├── mod.rs
│   ├── relief_project.rs
│   ├── development_project.rs
│   └── donor_funded_project.rs
│
├── transport/
│   ├── mod.rs
│   ├── fleet_expansion.rs
│   └── transport_infrastructure.rs
│
├── public_sector/
│   ├── mod.rs
│   ├── capital_project.rs
│   ├── public_investment.rs
│   └── national_programme.rs
│
├── personal/
│   ├── mod.rs
│   ├── home_construction.rs
│   ├── renovation.rs
│   └── personal_development.rs
│
└── custom/
    ├── mod.rs
    └── industry_binding.rs
```

Industry modules shall contain project-specific profile bindings and requirements.

They shall not become independent construction, manufacturing, mining, transport or agricultural business engines.

### PART L — PROGRAMME MANAGEMENT

### 69\. Programmes directory

```text
src/programmes/
├── mod.rs
├── programme.rs
├── programme_register.rs
├── programme_charter.rs
├── programme_objective.rs
├── project_membership.rs
├── programme_governance.rs
├── programme_dependency.rs
├── programme_roadmap.rs
├── programme_schedule.rs
├── programme_resource_requirement.rs
├── programme_budget_reference.rs
├── programme_risk_reference.rs
├── programme_progress.rs
├── programme_benefit.rs
├── programme_change.rs
├── programme_handover.rs
└── programme_closure.rs
```

A programme shall coordinate related projects whose combined outcomes contribute to a broader objective.

For example, a national electricity programme may contain generation, transmission, distribution and rural electrification projects.

### PART LI — PORTFOLIO MANAGEMENT

### 70\. Portfolios directory

```text
src/portfolios/
├── mod.rs
├── portfolio.rs
├── portfolio_register.rs
├── portfolio_objective.rs
├── strategic_alignment.rs
├── initiative_reference.rs
├── project_membership.rs
├── programme_membership.rs
├── project_selection.rs
├── prioritisation.rs
├── selection_criteria.rs
├── scoring_policy.rs
├── portfolio_constraint.rs
├── resource_allocation_plan.rs
├── budget_reference.rs
├── investment_appraisal_reference.rs
├── risk_exposure_reference.rs
├── portfolio_balance.rs
├── portfolio_scenario.rs
├── portfolio_performance.rs
├── portfolio_review.rs
└── portfolio_reconciliation.rs
```

Portfolio selection shall support configurable strategic, financial, environmental, social, operational and risk criteria.

Portfolio projections must prevent double-counting projects that belong to multiple reporting groupings.

### PART LII — COMMISSIONING

### 71\. Commissioning directory

```text
src/commissioning/
├── mod.rs
├── commissioning_plan.rs
├── commissioning_requirement.rs
├── commissioning_activity.rs
├── installation_reference.rs
├── readiness_assessment.rs
├── operational_test_reference.rs
├── safety_verification_reference.rs
├── quality_verification_reference.rs
├── defect_register_reference.rs
├── commissioning_evidence.rs
├── commissioning_acceptance.rs
└── completion.rs
```

Commissioning shall distinguish installation completion from verified operational readiness.

### PART LIII — HANDOVER

### 72\. Handover directory

```text
src/handover/
├── mod.rs
├── handover_plan.rs
├── handover_requirement.rs
├── receiving_party_reference.rs
├── deliverable_transfer.rs
├── asset_transfer_reference.rs
├── documentation_transfer.rs
├── operational_training_reference.rs
├── warranty_reference.rs
├── maintenance_reference.rs
├── outstanding_defect_reference.rs
├── acceptance_evidence.rs
├── responsibility_transfer.rs
└── completion.rs
```

Asset recognition, capitalisation and depreciation commencement shall remain decisions of Assets and Accounting.

Handover provides the relevant operational evidence.

### PART LIV — BENEFITS REALISATION

### 73\. Benefits directory

```text
src/benefits/
├── mod.rs
├── benefit.rs
├── benefit_register.rs
├── benefit_owner_reference.rs
├── expected_benefit.rs
├── benefit_baseline.rs
├── benefit_measurement.rs
├── financial_benefit_reference.rs
├── operational_benefit.rs
├── social_benefit_reference.rs
├── environmental_benefit_reference.rs
├── benefit_realisation_plan.rs
├── benefit_review.rs
├── post_implementation_review.rs
└── reconciliation.rs
```

Benefits may continue to be measured after project closure.

Expected benefits shall remain distinguishable from realised benefits.

### PART LV — PROJECT CLOSURE

### 74\. Closure directory

```text
src/closure/
├── mod.rs
├── closure_case.rs
├── closure_requirements.rs
├── scope_reconciliation.rs
├── deliverable_reconciliation.rs
├── resource_release.rs
├── procurement_reconciliation.rs
├── contract_reconciliation.rs
├── budget_reconciliation.rs
├── cost_reconciliation.rs
├── financial_reconciliation.rs
├── outstanding_issue_reference.rs
├── outstanding_obligation_reference.rs
├── lessons_learned.rs
├── final_project_review.rs
├── closure_approval.rs
├── archival_request.rs
└── closure_confirmation.rs
```

Closing a project shall not delete its financial history, contractual obligations, warranties, outstanding claims or supporting evidence.

### PART LVI — PROJECT LIFECYCLE

### 75\. Lifecycle directory

```text
src/lifecycle/
├── mod.rs
├── lifecycle_state.rs
├── lifecycle_transition.rs
├── transition_guard.rs
├── transition_requirement.rs
├── transition_evidence.rs
├── suspension.rs
├── resumption.rs
├── cancellation.rs
├── reopening.rs
├── historical_state.rs
└── reconciliation.rs
```

### 76\. Complete lifecycle

01

Proposal

02

Feasibility assessment

03

Business case

04

Authorisation

05

Scope and requirements

06

Detailed planning

07

Baseline approval

08

Execution

09

Monitoring and control

10

Commissioning

11

Acceptance and handover

12

Closure verification

13

Closed and archived

14

Post-project benefits review

Planning, execution and monitoring may overlap. Controlled branches support suspension, cancellation, change and reauthorisation.

### 77\. Independent state dimensions

| Dimension     | Example states                            |
| ------------- | ----------------------------------------- |
| Authorisation | Proposed, approved, rejected              |
| Planning      | Draft, baselined, revised                 |
| Execution     | Not started, active, suspended, completed |
| Schedule      | On schedule, delayed, indeterminate       |
| Financial     | Within budget, over budget, unreconciled  |
| Quality       | Pending, accepted, rejected               |
| Contractual   | Pending, fulfilled, disputed              |
| Closure       | Open, under review, closed                |

The system shall not reduce every project condition to a single status field.

### PART LVII — CONTINUOUS FINANCIAL INTEGRATION

### 78\. Project financial lifecycle

| Operational event               | Financial authority            |
| ------------------------------- | ------------------------------ |
| Project approved                | Budgeting                      |
| Funding committed               | Finance or Treasury            |
| Purchase requested              | Procurement and Budgeting      |
| Purchase order issued           | Procurement                    |
| Materials received              | Inventory and Accounting       |
| Materials consumed              | Inventory and Costing          |
| Labour performed                | Payroll and Costing            |
| Equipment used                  | Assets and Costing             |
| Contractor work certified       | Contracts and Accounting       |
| Invoice issued                  | Invoicing                      |
| Customer obligation established | Receivables                    |
| Supplier obligation established | Payables                       |
| Revenue recognised              | Accounting                     |
| Construction costs capitalised  | Accounting and Assets          |
| Impairment assessed             | Accounting and Valuation       |
| Project expenditure posted      | Ledger Core                    |
| Final financial reconciliation  | Accounting and Ledger Services |

### 79\. Capital projects

Projects shall support:

* Construction in progress.

* Assets under development.

* Internally generated intangible asset projects.

* Infrastructure development.

* Major asset improvements.

* Research and development projects.

* Rehabilitation and decommissioning projects.

Accounting shall determine whether expenditure is capitalised, expensed, deferred or otherwise recognised under the applicable accounting framework.

Projects shall not assume that every project expenditure qualifies for capitalisation.

### 80\. Applicable accounting frameworks

Project facts shall support financial processing under applicable frameworks, including:

| Framework or standard | Potential relevance                           |
| --------------------- | --------------------------------------------- |
| IFRS 15               | Revenue from contracts with customers         |
| IAS 2                 | Applicable inventory and production costs     |
| IAS 16                | Property, plant and equipment                 |
| IAS 23                | Borrowing costs                               |
| IAS 36                | Impairment                                    |
| IAS 37                | Provisions and contingent obligations         |
| IAS 38                | Intangible assets and development expenditure |
| IFRS 16               | Applicable leases                             |
| IPSAS                 | Public-sector project accounting              |
| IFRS for SMEs         | Applicable smaller entities                   |
| National GAAP         | Jurisdiction-specific requirements            |

Accounting and Standards shall determine applicable editions and recognition rules.

Projects shall supply verified operational facts rather than implement these standards independently.

### PART LVIII — ACTUARIAL AND LONG-TERM PROJECT INTEGRATION

### 81\. Actuarial requirements

Long-term projects may involve uncertain future obligations and exposures.

| Project exposure                 | Authoritative assessment          |
| -------------------------------- | --------------------------------- |
| Construction insurance           | Insurance                         |
| Contractor insurance             | Insurance                         |
| Employee benefit obligations     | Payroll and Actuarial             |
| Pension obligations              | Pensions and Actuarial            |
| Long-term guarantees             | Finance, Contracts and Risk       |
| Rehabilitation obligations       | Accounting, Valuation and Risk    |
| Environmental restoration        | Environmental and Accounting      |
| Uncertain future cash flows      | Finance and Financial Mathematics |
| Long-duration risk distributions | Statistics and Risk               |

Projects shall preserve relevant assumptions, exposure references and mitigation requirements.

It shall not implement another actuarial engine.

### PART LIX — EVIDENCE

### 82\. Evidence directory

```text
src/evidence/
├── mod.rs
├── evidence_reference.rs
├── evidence_manifest.rs
├── project_charter_evidence.rs
├── approval_evidence.rs
├── baseline_evidence.rs
├── progress_evidence.rs
├── timesheet_evidence.rs
├── delivery_evidence.rs
├── inspection_evidence.rs
├── change_evidence.rs
├── milestone_evidence.rs
├── acceptance_evidence.rs
├── handover_evidence.rs
├── closure_evidence.rs
├── financial_outcome_reference.rs
├── chronology.rs
└── verification.rs
```

Evidence may include photographs, videos, scanned documents, measurements, sensor observations, signatures, certificates and authorised external records.

Documents and Multimodal shall retain their respective storage and extraction responsibilities.

### PART LX — INTEGRATION CONTRACTS

### 83\. Integration directory

```text
src/integration/
├── mod.rs
├── authority_reference.rs
├── integration_operation.rs
├── outcome_reference.rs
│
├── accounting/
│   ├── mod.rs
│   ├── project_fact.rs
│   ├── performance_fact.rs
│   ├── asset_readiness_fact.rs
│   ├── completion_fact.rs
│   └── recognition_outcome.rs
│
├── costing/
│   ├── mod.rs
│   ├── job_reference.rs
│   ├── cost_object_binding.rs
│   ├── resource_consumption_fact.rs
│   └── cost_outcome.rs
│
├── budgeting/
│   ├── mod.rs
│   ├── budget_reference.rs
│   ├── control_request.rs
│   └── control_outcome.rs
│
├── procurement/
│   ├── mod.rs
│   ├── acquisition_requirement.rs
│   └── delivery_outcome.rs
│
├── contracts/
│   ├── mod.rs
│   ├── obligation_reference.rs
│   ├── performance_evidence.rs
│   └── contractual_outcome.rs
│
├── inventory/
│   ├── mod.rs
│   ├── material_requirement.rs
│   └── consumption_outcome.rs
│
├── assets/
│   ├── mod.rs
│   ├── equipment_reference.rs
│   ├── asset_completion_fact.rs
│   └── asset_outcome.rs
│
├── payroll/
│   ├── mod.rs
│   ├── approved_time_fact.rs
│   └── labour_cost_outcome.rs
│
├── finance/
│   ├── mod.rs
│   ├── appraisal_reference.rs
│   └── funding_outcome.rs
│
├── risk/
│   ├── mod.rs
│   ├── exposure_reference.rs
│   └── assessment_outcome.rs
│
└── platform/
    ├── mod.rs
    ├── document_reference.rs
    ├── identity_reference.rs
    ├── workflow_reference.rs
    ├── security_evidence.rs
    ├── notification_request.rs
    └── event_contract.rs
```

These shall contain Projects-owned integration ports, facts and references.

They shall not contain copied implementations of the corresponding domains.

### PART LXI — RECONCILIATION

### 84\. Reconciliation directory

```text
src/reconciliation/
├── mod.rs
├── reconciliation_case.rs
├── project_to_contract.rs
├── project_to_budget.rs
├── project_to_costing_job.rs
├── project_to_procurement.rs
├── project_to_inventory.rs
├── project_to_assets.rs
├── timesheet_to_payroll.rs
├── progress_to_evidence.rs
├── milestone_to_acceptance.rs
├── project_to_invoice.rs
├── project_to_recognition.rs
├── project_to_financial_outcome.rs
├── programme_reconciliation.rs
├── portfolio_reconciliation.rs
├── discrepancy.rs
├── remediation_request.rs
└── reconciliation_result.rs
```

Reconciliation shall distinguish verified agreement, discrepancy, unavailable evidence and indeterminate outcomes.

Missing financial information shall never be reported as a zero balance.

### PART LXII — PERSISTENCE

### 85\. Persistence directory

```text
src/persistence/
├── mod.rs
├── project_repository.rs
├── programme_repository.rs
├── portfolio_repository.rs
├── work_package_repository.rs
├── activity_repository.rs
├── dependency_repository.rs
├── baseline_repository.rs
├── resource_assignment_repository.rs
├── progress_repository.rs
├── change_repository.rs
├── evidence_repository.rs
├── operation_repository.rs
├── transaction_contract.rs
└── historical_snapshot_contract.rs
```

Database adapters shall provide persistence mechanisms, migrations, transactions, indexing and recovery.

Projects shall specify business persistence invariants.

Required guarantees include:

* Atomic aggregate modifications.

* Durable operation identity.

* Revision-based concurrency control.

* Scope isolation.

* Historical baseline preservation.

* Recoverable integration requests.

* Reconstructable projections.

* Consistent snapshot queries.

No independent database engine shall be introduced.

### PART LXIII — QUERIES AND PROJECTIONS

### 86\. Queries directory

```text
src/queries/
├── mod.rs
├── query_context.rs
├── pagination.rs
├── filters.rs
├── sorting.rs
├── historical_query.rs
├── project_query.rs
├── work_breakdown_query.rs
├── activity_query.rs
├── schedule_query.rs
├── resource_query.rs
├── progress_query.rs
├── milestone_query.rs
├── issue_query.rs
├── change_query.rs
├── programme_query.rs
├── portfolio_query.rs
└── evidence_query.rs
```

### 87\. Projections directory

```text
src/projections/
├── mod.rs
├── project_register_view.rs
├── project_dashboard_view.rs
├── gantt_view.rs
├── dependency_network_view.rs
├── critical_path_view.rs
├── kanban_view.rs
├── resource_capacity_view.rs
├── milestone_view.rs
├── physical_progress_view.rs
├── budget_reference_view.rs
├── cost_reference_view.rs
├── earned_value_view.rs
├── forecast_view.rs
├── risk_reference_view.rs
├── programme_view.rs
├── portfolio_view.rs
└── projection_reconciliation.rs
```

Projections shall remain reconstructable and must not become independently editable financial records.

### PART LXIV — PROJECT EVENTS

### 88\. Events directory

```text
src/events/
├── mod.rs
├── event_contract.rs
├── project_proposed.rs
├── project_authorised.rs
├── project_registered.rs
├── scope_approved.rs
├── baseline_approved.rs
├── activity_created.rs
├── activity_started.rs
├── activity_completed.rs
├── resource_assigned.rs
├── resource_released.rs
├── progress_recorded.rs
├── timesheet_approved.rs
├── milestone_completed.rs
├── deliverable_accepted.rs
├── issue_reported.rs
├── change_requested.rs
├── change_approved.rs
├── project_suspended.rs
├── project_resumed.rs
├── commissioning_completed.rs
├── handover_completed.rs
├── project_closed.rs
└── benefit_measured.rs
```

Events shall identify their schema version, project revision, scope, originating operation and applicable evidence.

Repeated delivery shall not create repeated business or financial effects.

### PART LXV — OFFLINE-FIRST PROJECTS

### 89\. Offline directory

```text
src/offline/
├── mod.rs
├── offline_profile.rs
├── offline_capabilities.rs
├── local_project_reference.rs
├── local_work_package.rs
├── local_activity.rs
├── local_schedule_snapshot.rs
├── local_progress_record.rs
├── local_timesheet.rs
├── local_inspection_evidence.rs
├── local_document_reference.rs
├── cached_authority_reference.rs
├── deferred_verification.rs
├── deferred_submission.rs
├── freshness_requirements.rs
└── reconnect_reconciliation.rs
```

### 90\. Offline capability matrix

| Operation                             | Offline behaviour                              |
| ------------------------------------- | ---------------------------------------------- |
| View locally available projects       | Supported                                      |
| Create project drafts                 | Supported                                      |
| Prepare project plans                 | Supported                                      |
| Calculate local schedules             | Supported                                      |
| Record physical progress              | Supported                                      |
| Record timesheets                     | Supported                                      |
| Capture site photographs              | Supported                                      |
| Record inspections                    | Supported                                      |
| Request remote procurement            | Deferred                                       |
| Obtain remote financial authorisation | Deferred unless valid local authority exists   |
| Modify shared approved baselines      | Subject to authority and revision controls     |
| Synchronise project records           | When authorised connectivity becomes available |

A construction site, farm or remote community shall be able to continue authorised project administration without permanent internet connectivity.

### PART LXVI — DISTRIBUTED AND FEDERATED PROJECTS

### 91\. Synchronisation directory

```text
src/synchronisation/
├── mod.rs
├── operation_manifest.rs
├── revision_reference.rs
├── pending_operations.rs
├── dependency_order.rs
├── conflict_classification.rs
├── conflict_resolution.rs
├── duplicate_detection.rs
├── authority_revalidation.rs
├── acknowledgement.rs
├── reconciliation.rs
└── federation/
    ├── mod.rs
    ├── peer_reference.rs
    ├── shared_project_reference.rs
    ├── work_package_exchange.rs
    ├── milestone_exchange.rs
    ├── progress_exchange.rs
    ├── deliverable_exchange.rs
    ├── acceptance_exchange.rs
    └── evidence_verification.rs
```

### 92\. Federated project architecture

### Shared infrastructure project

Authorised shared milestones and deliverables

Project owner

Independent Book and financial records

Main contractor

Independent costs and operations

Subcontractor

Independent work packages

Funding institution

Authorised funding and progress evidence

Participants exchange authorised evidence without surrendering independent data ownership.

Projects shall not implement its own replication transport, distributed consensus or network protocol.

### PART LXVII — CONCURRENCY

### 93\. Concurrency directory

```text
src/concurrency/
├── mod.rs
├── aggregate_revision.rs
├── optimistic_concurrency.rs
├── idempotency_contract.rs
├── concurrent_planning.rs
├── concurrent_scheduling.rs
├── concurrent_assignment.rs
├── concurrent_progress.rs
├── concurrent_timesheet.rs
├── concurrent_baseline.rs
├── concurrent_change.rs
├── concurrent_closure.rs
├── conflict_detection.rs
└── reconciliation.rs
```

### 94\. Mandatory concurrency guarantees

| Scenario                                  | Required outcome                 |
| ----------------------------------------- | -------------------------------- |
| Two managers modify a plan                | Explicit revision reconciliation |
| Two projects reserve one machine          | Capacity conflict detected       |
| Progress submitted twice                  | One logical observation          |
| Schedule changes during calculation       | Stale result identified          |
| Baseline approval races with modification | Approval remains revision-bound  |
| Two users complete the same milestone     | Idempotent completion            |
| Timesheet submitted twice                 | No duplicate payroll effect      |
| Project closes during pending execution   | Controlled lifecycle decision    |
| Budget authority changes concurrently     | Applicable decision revalidated  |
| Financial acknowledgement is lost         | Recover existing outcome         |

Last-write-wins shall not resolve conflicts involving authoritative baselines, resource reservations, approved timesheets or financial consequences.

### PART LXVIII — RESILIENCE

### 95\. Resilience directory

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── dependency_failure.rs
├── interrupted_planning.rs
├── interrupted_scheduling.rs
├── interrupted_assignment.rs
├── interrupted_progress.rs
├── interrupted_change.rs
├── interrupted_handover.rs
├── indeterminate_outcome.rs
├── degraded_operation.rs
├── retry_contract.rs
├── compensation_request.rs
└── failure_isolation.rs
```

Failure in one project, programme, organisation or integration shall not unnecessarily disable unrelated projects.

Cross-authority operations shall use durable requests and verified outcomes rather than assume global atomicity.

### PART LXIX — RECOVERY

### 96\. Recovery directory

```text
src/recovery/
├── mod.rs
├── recovery_plan.rs
├── operation_recovery.rs
├── project_recovery.rs
├── schedule_recovery.rs
├── baseline_recovery.rs
├── resource_assignment_recovery.rs
├── progress_recovery.rs
├── timesheet_recovery.rs
├── integration_outcome_recovery.rs
├── projection_reconstruction.rs
├── evidence_reconstruction.rs
└── verification.rs
```

### 97\. Failure recovery requirements

| Failure                                 | Required response                       |
| --------------------------------------- | --------------------------------------- |
| Power loss during planning              | Recover durable revision                |
| Schedule computation interrupted        | Resume or safely recompute              |
| Network loss during progress submission | Resolve operation outcome               |
| Costing unavailable                     | Preserve pending cost integration       |
| Accounting unavailable                  | Preserve pending recognition assessment |
| Resource assignment conflict            | Prevent over-allocation                 |
| Corrupted projection                    | Reconstruct authoritative view          |
| Missing evidence                        | Identify incomplete verification        |
| Storage exhausted                       | Prevent unsafe writes                   |
| Synchronisation conflict                | Preserve relevant revisions             |

### PART LXX — SECURITY

### 98\. Security directory

```text
src/security/
├── mod.rs
├── threat_model.rs
├── operation_authority.rs
├── scope_validation.rs
├── project_access_reference.rs
├── baseline_integrity.rs
├── approval_integrity.rs
├── progress_integrity.rs
├── timesheet_integrity.rs
├── resource_assignment_integrity.rs
├── evidence_integrity.rs
├── replay_protection.rs
├── fraud_indicator_reference.rs
├── security_decision_reference.rs
└── verification.rs
```

### 99\. Project-specific threats

| Threat                           | Required protection                   |
| -------------------------------- | ------------------------------------- |
| False project progress           | Verified progress evidence            |
| Fraudulent timesheets            | Approval and reconciliation           |
| Hidden cost overruns             | Authoritative cost references         |
| Manipulated baseline             | Historical baseline preservation      |
| Unauthorised scope expansion     | Change approval                       |
| Forged completion certificate    | Evidence verification                 |
| Duplicate expenditure            | Idempotent financial integration      |
| Unauthorised resource assignment | Authority and capacity checks         |
| Cross-Book disclosure            | Scope isolation                       |
| Backdated completion             | Separate effective and recorded times |
| Concealed project delay          | Historical schedule comparison        |
| Fraudulent handover              | Verified acceptance and authority     |

Projects shall consume authoritative zero-trust security decisions.

It shall not implement another RBAC, ABAC or security policy engine.

### PART LXXI — PRIVACY

### 100\. Privacy directory

```text
src/privacy/
├── mod.rs
├── classification_reference.rs
├── workforce_privacy.rs
├── contractor_privacy.rs
├── commercial_confidentiality.rs
├── project_location_privacy.rs
├── document_access_reference.rs
├── disclosure_authority_reference.rs
├── retention_reference.rs
├── legal_hold_reference.rs
├── sovereignty_constraints.rs
└── diagnostics_redaction.rs
```

Sensitive project records may include workforce information, commercially confidential costs, infrastructure plans, site locations and contractual information.

Access to one project shall not grant unrestricted access to the entire organisation.

### PART LXXII — INTEROPERABILITY

### 101\. Interoperability directory

```text
src/interoperability/
├── mod.rs
├── import_contract.rs
├── export_contract.rs
├── external_identifier.rs
├── schema_mapping.rs
├── mapping_evidence.rs
├── compatibility.rs
│
├── scheduling/
│   ├── mod.rs
│   ├── project_xml_reference.rs
│   ├── primavera_exchange_reference.rs
│   ├── calendar_exchange_reference.rs
│   └── schedule_mapping.rs
│
├── construction/
│   ├── mod.rs
│   ├── ifc_reference.rs
│   ├── bim_reference.rs
│   ├── bcf_reference.rs
│   └── quantity_mapping.rs
│
├── tabular/
│   ├── mod.rs
│   ├── csv_mapping.rs
│   ├── spreadsheet_mapping.rs
│   └── tabular_validation.rs
│
└── external_systems/
    ├── mod.rs
    ├── erp_reference.rs
    ├── project_management_reference.rs
    ├── issue_tracking_reference.rs
    └── custom_mapping_reference.rs
```

### 102\. Candidate standards and formats

| Standard or format            | Application                             |
| ----------------------------- | --------------------------------------- |
| ISO 21500                     | Project management context and concepts |
| ISO 21502                     | Project management guidance             |
| ISO 21503                     | Programme management guidance           |
| ISO 21504                     | Portfolio management guidance           |
| ISO 21508                     | Earned value management                 |
| ISO 31000                     | Risk management guidance                |
| ISO 19650                     | Construction information management     |
| IFC                           | Building information exchange           |
| BCF                           | Building model collaboration            |
| Microsoft Project XML         | Schedule exchange                       |
| Primavera P6 exchange formats | Enterprise schedule exchange            |
| iCalendar                     | Applicable calendar exchange            |
| CSV, JSON, XML                | Structured exchange                     |
| XLSX and ODS                  | Tabular project exchange                |

Supported versions, licences, mappings and conformance requirements shall be verified before implementation.

Projects shall not introduce another general-purpose integration or file parsing engine.

### PART LXXIII — MIGRATION

### 103\. Migration directory

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_project_reference.rs
├── legacy_activity_mapping.rs
├── legacy_dependency_mapping.rs
├── legacy_schedule_mapping.rs
├── legacy_baseline_mapping.rs
├── legacy_resource_mapping.rs
├── legacy_cost_reference.rs
├── legacy_progress_mapping.rs
├── legacy_document_reference.rs
├── paper_project_reference.rs
├── extraction_reference.rs
├── duplicate_detection.rs
├── historical_preservation.rs
├── migration_validation.rs
└── reconciliation.rs
```

Vimbai shall support migration from paper project books, spreadsheets, construction records, existing project management software and enterprise systems.

Potential sources include Microsoft Project, Primavera P6, Jira, Asana, Trello, Monday.com and other platforms, subject to supported exchange mechanisms.

Multimodal and Integrations shall perform extraction and transport.

Projects shall validate imported project semantics.

Historical migration must not recreate existing financial postings.

### PART LXXIV — DIAGNOSTICS

### 104\. Diagnostics directory

```text
src/diagnostics/
├── mod.rs
├── project_health.rs
├── schedule_health.rs
├── dependency_health.rs
├── resource_health.rs
├── baseline_health.rs
├── progress_health.rs
├── financial_integration_health.rs
├── operation_trace.rs
├── reconciliation_trace.rs
├── error_codes.rs
├── metrics_contract.rs
└── redaction.rs
```

Diagnostics shall explain why a project operation cannot proceed, which dependencies are unavailable and which evidence remains incomplete.

### PART LXXV — SCALABILITY AND RESOURCE ADAPTATION

### 105\. Performance budget directory

```text
src/performance_budget/
├── mod.rs
├── resource_profile.rs
├── resource_budget.rs
├── bounded_graph_traversal.rs
├── incremental_scheduling.rs
├── incremental_progress_rollup.rs
├── large_project_processing.rs
├── large_programme_processing.rs
├── large_portfolio_processing.rs
├── batch_processing.rs
├── streaming_queries.rs
├── projection_reconstruction.rs
├── cache_contract.rs
└── performance_verification.rs
```

### 106\. Scalability requirements

| Dimension               | Required design                          |
| ----------------------- | ---------------------------------------- |
| Project count           | No arbitrary permanent business ceiling  |
| Activities              | Incremental and paginated processing     |
| Work breakdown          | Configurable depth and bounded traversal |
| Dependencies            | Efficient graph processing               |
| Resources               | Scalable capacity and assignment queries |
| Concurrent users        | Verified conflict handling               |
| Organisations           | Independent scope isolation              |
| Historical revisions    | Scalable durable storage                 |
| Mobile devices          | Selective loading                        |
| Low-memory devices      | Bounded processing                       |
| Limited power           | Interruptible, recoverable work          |
| Limited connectivity    | Incremental synchronisation              |
| Distributed deployments | Existing runtime infrastructure          |

Project scheduling shall support configurable computation budgets and cancellation.

Resource-constrained scheduling can be computationally expensive. The system must distinguish optimal, feasible, approximate, infeasible and interrupted results rather than claim every schedule is optimal.

### PART LXXVI — PROJECT INTELLIGENCE

### 107\. Intelligence integration

Projects shall expose structured information to Vimbai Intelligence.

| Capability                       | Purpose                                   |
| -------------------------------- | ----------------------------------------- |
| Delay detection                  | Identify threatened milestones            |
| Critical path monitoring         | Identify schedule-sensitive activities    |
| Resource conflict detection      | Identify competing assignments            |
| Cost overrun detection           | Identify adverse cost trends              |
| Budget exhaustion detection      | Identify financial control risks          |
| Procurement delay detection      | Identify threatened material availability |
| Progress inconsistency detection | Identify unsupported progress claims      |
| Dependency analysis              | Identify downstream effects               |
| Forecasting                      | Estimate possible completion outcomes     |
| Scenario comparison              | Compare alternative execution plans       |
| Quality exception detection      | Identify recurring defects                |
| Benefits monitoring              | Identify unrealised outcomes              |
| Lessons learned                  | Improve future planning                   |

Deterministic intelligence shall be preferred where sufficient.

Optional AI assistance shall remain advisory until appropriately reviewed and authorised.

Intelligence shall not silently modify baselines, approve expenditure or create financial postings.

### PART LXXVII — PROJECT MANAGEMENT USER EXPERIENCE

### 108\. Enterprise Projects workspace

### Projects

Illustrative organisation workspace

Active projects

### 48

Programmes

### 6

Approved budgets

### $28.4M

Projects requiring attention

### 7

### Project portfolio

Hospital construction

68%

On schedule

Solar power installation

42%

Delayed

Road rehabilitation

84%

On schedule

Water supply expansion

26%

At risk

School development

92%

On schedule

New project

Schedules

Work packages

Resources

Performance

Portfolios

Illustrative interface and hypothetical data.

### 109\. Individual project workspace

### My house construction

Illustrative personal project

### 45%

Verified physical completion

Approved budget

### $30,000

Recorded expenditure

### $12,400

### Work stages

Land preparation

Completed

Foundation

Completed

Brickwork

In progress

Roofing

Pending

Plumbing and electricity

Pending

Finishing

Pending

Record expense

Capture progress

Project schedule

Materials

Flutter shall own these presentation capabilities.

Projects shall expose authoritative commands, queries and outcomes.

### PART LXXVIII — PUBLIC RUST CONTRACTS

### 110\. Proposed `lib.rs`

```rust
#![forbid(unsafe_code)]

//! Universal project, programme and
//! portfolio management.
//!
//! Owns operational project administration,
//! work breakdown structures, scheduling,
//! resource requirements and progress.
//!
//! Financial recognition, costing,
//! budgeting and authoritative posting
//! remain with their existing authorities.

pub mod foundation;
pub mod context;
pub mod registry;
pub mod initiation;
pub mod planning;
pub mod work_breakdown;
pub mod activities;
pub mod dependencies;
pub mod scheduling;
pub mod baselines;
pub mod resources;
pub mod execution;
pub mod progress;
pub mod milestones;
pub mod deliverables;
pub mod changes;
pub mod performance;
pub mod programmes;
pub mod portfolios;
pub mod handover;
pub mod closure;
pub mod integration;
pub mod queries;
pub mod verification;

mod persistence;
mod concurrency;
mod recovery;
```

### 111\. Command interface

```rust
pub trait ProjectCommandHandler {
    fn execute(
        &self,
        context: &ProjectContext,
        command: ProjectCommand,
    ) -> Result<ProjectOutcome, ProjectError>;
}
```

### 112\. Scheduling interface

```rust
pub trait ProjectScheduler {
    fn calculate(
        &self,
        snapshot: &PlanningSnapshot,
        constraints: &SchedulingConstraints,
        budget: &ComputationBudget,
    ) -> Result<ScheduleResult, SchedulingError>;
}
```

The scheduling result shall identify its source revision, assumptions, feasibility, unresolved constraints and calculation status.

### 113\. Progress fact interface

```rust
pub struct ProjectProgressFact {
    pub operation_id: OperationId,
    pub project_id: ProjectId,
    pub project_revision: Revision,
    pub work_package_id: WorkPackageId,
    pub effective_date: BusinessDate,
    pub progress_measurement: ProgressMeasurement,
    pub evidence: EvidenceReference,
}
```

The progress fact shall not independently instruct Accounting to recognise a financial amount.

### 114\. Proposed Cargo manifest

```toml
[package]
name = "vimbai_service_projects"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

description = "Universal project, programme and portfolio management"

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
```

These interfaces and manifest are illustrative, not compiled implementations.

Additional dependencies shall be introduced only after verifying existing package names, capabilities, dependency rules and actual consumer requirements.

### PART LXXIX — CONFIGURATION

### 115\. Configuration directory

```text
configuration/
├── README.md
├── profiles/
│   ├── personal.json
│   ├── household.json
│   ├── community.json
│   ├── sole-trader.json
│   └── company.json
├── methodologies/
│   ├── predictive.json
│   ├── agile.json
│   ├── scrum.json
│   ├── kanban.json
│   └── hybrid.json
├── policies/
│   ├── initiation.json
│   ├── scheduling.json
│   ├── resources.json
│   ├── baselines.json
│   ├── progress.json
│   ├── changes.json
│   └── closure.json
├── industries/
│   ├── construction.json
│   ├── infrastructure.json
│   ├── technology.json
│   └── public-sector.json
└── reference-data/
    └── required-datasets.json
```

Configuration shall not permit bypassing financial integrity, security, authority or lifecycle invariants.

### PART LXXX — SCHEMAS

### 116\. Schemas directory

```text
schemas/
├── README.md
├── projects/
│   ├── project.schema.json
│   ├── charter.schema.json
│   └── scope.schema.json
├── planning/
│   ├── work-package.schema.json
│   ├── activity.schema.json
│   ├── dependency.schema.json
│   ├── schedule.schema.json
│   └── baseline.schema.json
├── resources/
│   ├── requirement.schema.json
│   ├── assignment.schema.json
│   └── timesheet.schema.json
├── execution/
│   ├── progress.schema.json
│   ├── milestone.schema.json
│   └── deliverable.schema.json
├── governance/
│   ├── change-request.schema.json
│   └── approval-reference.schema.json
├── portfolios/
│   ├── programme.schema.json
│   └── portfolio.schema.json
└── evidence/
    └── project-evidence.schema.json
```

Public API schemas shall reconcile with the existing repository-level `contracts/` infrastructure.

### PART LXXXI — TESTING

### 117\. Comprehensive testing structure

```text
tests/
├── unit/
│   ├── registry.rs
│   ├── work_breakdown.rs
│   ├── activities.rs
│   ├── dependencies.rs
│   ├── scheduling.rs
│   ├── baselines.rs
│   ├── resources.rs
│   ├── progress.rs
│   ├── earned_value.rs
│   └── closure.rs
├── scheduling/
│   ├── critical_path.rs
│   ├── critical_chain.rs
│   ├── calendar_constraints.rs
│   ├── dependency_cycles.rs
│   ├── resource_levelling.rs
│   ├── infeasible_schedule.rs
│   └── incremental_recalculation.rs
├── integration/
│   ├── costing_contract.rs
│   ├── budgeting_contract.rs
│   ├── accounting_contract.rs
│   ├── procurement_contract.rs
│   ├── contracts_contract.rs
│   ├── inventory_contract.rs
│   └── payroll_contract.rs
├── end_to_end/
│   ├── personal_project.rs
│   ├── construction_project.rs
│   ├── software_project.rs
│   ├── capital_project.rs
│   ├── donor_funded_project.rs
│   ├── government_programme.rs
│   └── federated_project.rs
├── concurrency/
│   ├── concurrent_planning.rs
│   ├── concurrent_assignment.rs
│   ├── concurrent_progress.rs
│   ├── baseline_approval_race.rs
│   └── closure_execution_race.rs
├── security/
│   ├── forged_progress.rs
│   ├── forged_timesheet.rs
│   ├── unauthorised_change.rs
│   └── cross_book_access.rs
├── offline/
│   ├── offline_planning.rs
│   ├── offline_progress.rs
│   ├── stale_authority.rs
│   └── reconnect_reconciliation.rs
├── resilience/
│   ├── interrupted_scheduling.rs
│   ├── interrupted_assignment.rs
│   ├── lost_acknowledgement.rs
│   └── recovery.rs
├── property/
│   ├── graph_invariants.rs
│   ├── schedule_invariants.rs
│   ├── resource_invariants.rs
│   ├── lifecycle_invariants.rs
│   └── idempotency_invariants.rs
└── regression/
    ├── no_duplicate_cost.rs
    ├── no_duplicate_posting.rs
    ├── no_silent_rebaseline.rs
    ├── no_resource_overallocation.rs
    └── no_cross_book_leakage.rs
```

Cross-domain integration tests shall be placed in the application or independent test infrastructure where required to preserve R5.

### 118\. Mandatory conformance scenarios

| Scenario                                  | Expected result                        |
| ----------------------------------------- | -------------------------------------- |
| Circular activity dependency              | Invalid executable schedule rejected   |
| Resource capacity exceeded                | Explicit conflict                      |
| Schedule computation interrupted          | Recoverable outcome                    |
| Approved baseline modified                | New controlled revision                |
| Duplicate progress observation            | One logical effect                     |
| Progress exceeds verified quantity        | Validation failure                     |
| Actual costs unavailable                  | Incomplete financial view              |
| Zero actual cost in CPI                   | Undefined ratio                        |
| Unapproved expenditure requested          | Applicable control enforced            |
| Timesheet replayed                        | No duplicate payroll effect            |
| Contract milestone disputed               | Disputed evidence preserved            |
| Project cancelled                         | Historical records retained            |
| Project closed with surviving obligations | Obligations preserved                  |
| Organisation becomes unavailable          | Unrelated scopes continue              |
| Offline progress recorded                 | Durable local record                   |
| Historical project imported               | No duplicate financial posting         |
| New industry profile introduced           | Shared project engine remains reusable |

### PART LXXXII — BENCHMARKING

### 119\. Benchmark directory

```text
benches/
├── project_registration.rs
├── work_breakdown_traversal.rs
├── dependency_graph.rs
├── critical_path.rs
├── resource_levelling.rs
├── incremental_scheduling.rs
├── progress_rollup.rs
├── large_project_query.rs
├── programme_aggregation.rs
├── portfolio_aggregation.rs
├── concurrent_assignments.rs
├── historical_queries.rs
├── projection_reconstruction.rs
└── constrained_device.rs
```

Benchmarks shall measure latency, throughput, memory, storage, energy consumption where measurable, concurrency, graph complexity and recovery performance.

No unmeasured performance claim shall be treated as a production guarantee.

### PART LXXXIII — DOCUMENTATION

### 120\. Documentation directory

```text
docs/
├── README.md
├── architecture/
│   ├── overview.md
│   ├── authority_model.md
│   ├── dependency_model.md
│   ├── domain_boundaries.md
│   └── lifecycle.md
├── initiation/
│   ├── proposals.md
│   ├── feasibility.md
│   └── business_case.md
├── planning/
│   ├── scope.md
│   ├── requirements.md
│   ├── work_breakdown.md
│   ├── dependencies.md
│   ├── scheduling.md
│   ├── estimation.md
│   └── baselines.md
├── resources/
│   ├── workforce.md
│   ├── equipment.md
│   ├── materials.md
│   ├── capacity.md
│   └── assignments.md
├── execution/
│   ├── activities.md
│   ├── progress.md
│   ├── milestones.md
│   ├── deliverables.md
│   └── quality.md
├── controls/
│   ├── governance.md
│   ├── risk.md
│   ├── issues.md
│   ├── changes.md
│   └── compliance.md
├── performance/
│   ├── earned_value.md
│   ├── forecasting.md
│   ├── scenarios.md
│   └── benefits.md
├── integration/
│   ├── accounting.md
│   ├── costing.md
│   ├── budgeting.md
│   ├── procurement.md
│   ├── contracts.md
│   ├── inventory.md
│   └── payroll.md
├── management/
│   ├── programmes.md
│   ├── portfolios.md
│   ├── methodologies.md
│   └── industry_profiles.md
├── operations/
│   ├── offline_operation.md
│   ├── federation.md
│   ├── concurrency.md
│   ├── resilience.md
│   ├── recovery.md
│   └── security.md
└── verification/
    ├── invariants.md
    ├── conformance.md
    ├── performance.md
    └── readiness.md
```

Every implemented source file shall document its purpose, authority, dependencies, inputs, outputs, invariants, failure semantics, security requirements and verification obligations.

### PART LXXXIV — PERMANENT ARCHITECTURAL INVARIANTS

### 121\. Authority invariants

| ID      | Mandatory requirement                            |
| ------- | ------------------------------------------------ |
| PRJ-001 | Projects owns operational project administration |
| PRJ-002 | Costing owns job cost records                    |
| PRJ-003 | Budgeting owns financial budget controls         |
| PRJ-004 | Accounting owns financial recognition            |
| PRJ-005 | Ledger Core remains the sole posting authority   |
| PRJ-006 | Contracts owns contractual administration        |
| PRJ-007 | Procurement owns acquisition administration      |
| PRJ-008 | Inventory owns stock movements                   |
| PRJ-009 | Assets owns asset administration                 |
| PRJ-010 | Payroll owns payroll calculations                |
| PRJ-011 | Risk owns authoritative risk assessment          |
| PRJ-012 | Runtime owns execution infrastructure            |
| PRJ-013 | Workflow owns workflow execution                 |
| PRJ-014 | Database adapters own persistence mechanisms     |
| PRJ-015 | Offline Sync owns replication                    |
| PRJ-016 | No prohibited sibling-domain imports             |

### 122\. Project invariants

| ID      | Mandatory requirement                                                 |
| ------- | --------------------------------------------------------------------- |
| PRJ-017 | Every project has stable identity                                     |
| PRJ-018 | Every operation has verified scope                                    |
| PRJ-019 | Approved baselines remain historically preserved                      |
| PRJ-020 | Material changes require controlled revisions                         |
| PRJ-021 | Executable dependency graphs remain valid                             |
| PRJ-022 | Resource assignments respect available capacity                       |
| PRJ-023 | Physical and financial progress remain distinct                       |
| PRJ-024 | Forecasts remain distinct from actuals                                |
| PRJ-025 | Progress observations retain evidence                                 |
| PRJ-026 | Undefined performance ratios remain undefined                         |
| PRJ-027 | Milestone completion does not automatically establish revenue         |
| PRJ-028 | Project expenditure does not automatically qualify for capitalisation |
| PRJ-029 | Project closure preserves historical consequences                     |
| PRJ-030 | Portfolio aggregation prevents double-counting                        |
| PRJ-031 | Unapproved scenarios cannot modify actual records                     |
| PRJ-032 | Historical project reconstruction remains reproducible                |
| PRJ-033 | Project profiles remain extensible                                    |
| PRJ-034 | Methodologies reuse authoritative project entities                    |

### 123\. Security and resilience invariants

| ID      | Mandatory requirement                                 |
| ------- | ----------------------------------------------------- |
| PRJ-035 | Safe Rust implementation                              |
| PRJ-036 | Exact shared monetary representation                  |
| PRJ-037 | No unauthorised cross-Book access                     |
| PRJ-038 | No fabricated approval evidence                       |
| PRJ-039 | No fabricated progress verification                   |
| PRJ-040 | No duplicate financial effects                        |
| PRJ-041 | Idempotent business operations                        |
| PRJ-042 | No silent concurrent overwrites                       |
| PRJ-043 | Indeterminate outcomes require reconciliation         |
| PRJ-044 | Offline operations respect applicable authority       |
| PRJ-045 | Failure isolation remains scope-aware                 |
| PRJ-046 | Resource consumption remains bounded                  |
| PRJ-047 | No arbitrary permanent business capacity ceilings     |
| PRJ-048 | Historical evidence remains recoverable               |
| PRJ-049 | Missing financial evidence is not interpreted as zero |
| PRJ-050 | Independent verification is mandatory                 |
| PRJ-051 | No placeholder implementation counts as readiness     |
| PRJ-052 | No unsupported claim of schedule optimality           |

### PART LXXXV — IMPLEMENTATION ROADMAP

### 124\. Ordered implementation programme

| Stage | Required work                                   |
| ----- | ----------------------------------------------- |
| 1     | Complete repository governance inspection       |
| 2     | Audit existing project-related source files     |
| 3     | Reconcile Costing boundaries                    |
| 4     | Reconcile Budgeting boundaries                  |
| 5     | Reconcile Accounting boundaries                 |
| 6     | Reconcile Contracts and Procurement designs     |
| 7     | Approve authority matrix                        |
| 8     | Establish workspace crate                       |
| 9     | Implement foundation                            |
| 10    | Implement verified execution context            |
| 11    | Implement project registry                      |
| 12    | Implement policies and profiles                 |
| 13    | Implement project initiation                    |
| 14    | Implement feasibility coordination              |
| 15    | Implement business cases                        |
| 16    | Implement governance                            |
| 17    | Implement stakeholders                          |
| 18    | Implement scope                                 |
| 19    | Implement requirements                          |
| 20    | Implement planning                              |
| 21    | Implement work breakdown structures             |
| 22    | Implement activities                            |
| 23    | Implement dependency graphs                     |
| 24    | Implement deterministic scheduling              |
| 25    | Implement critical path analysis                |
| 26    | Implement resource-constrained scheduling       |
| 27    | Implement baselines                             |
| 28    | Implement estimation                            |
| 29    | Implement resource requirements                 |
| 30    | Implement workforce integration                 |
| 31    | Implement equipment integration                 |
| 32    | Implement material requirements                 |
| 33    | Implement capacity administration               |
| 34    | Implement assignments                           |
| 35    | Implement timesheets                            |
| 36    | Integrate funding                               |
| 37    | Integrate Budgeting                             |
| 38    | Integrate Costing                               |
| 39    | Integrate Procurement                           |
| 40    | Integrate Contracts                             |
| 41    | Implement project execution                     |
| 42    | Implement physical progress                     |
| 43    | Implement milestones                            |
| 44    | Implement deliverables                          |
| 45    | Implement quality administration                |
| 46    | Integrate Risk                                  |
| 47    | Implement issues                                |
| 48    | Implement change controls                       |
| 49    | Implement performance measurement               |
| 50    | Implement earned value                          |
| 51    | Implement forecasting                           |
| 52    | Implement scenarios                             |
| 53    | Integrate sustainability and compliance         |
| 54    | Implement communication and collaboration       |
| 55    | Implement methodology profiles                  |
| 56    | Implement industry profiles                     |
| 57    | Implement programmes                            |
| 58    | Implement portfolios                            |
| 59    | Implement commissioning                         |
| 60    | Implement handover                              |
| 61    | Implement benefits administration               |
| 62    | Implement closure                               |
| 63    | Integrate Accounting                            |
| 64    | Implement reconciliation                        |
| 65    | Integrate persistence                           |
| 66    | Implement queries and projections               |
| 67    | Integrate Events                                |
| 68    | Implement offline operation                     |
| 69    | Implement synchronisation and federation        |
| 70    | Implement concurrency and recovery              |
| 71    | Implement interoperability and migration        |
| 72    | Execute security verification                   |
| 73    | Execute independent conformance tests           |
| 74    | Execute performance benchmarks                  |
| 75    | Complete documentation and readiness assessment |

The first implementation priority shall be one complete, verified vertical slice:

Project creation → Planning → Budget authorisation → Execution → Progress → Cost integration → Financial recognition → Handover → Closure.

Advanced methodologies and industry profiles shall reuse this foundation.

### PART LXXXVI — D4 DESIGN READINESS

### 125\. Proposed acceptance gates

Projects design acceptance checklist

### 0 / 40

### 0%

Repository governance reconciled

Existing project-related implementations audited

Authority matrix approved

Costing boundaries reconciled

Budgeting boundaries reconciled

Accounting boundaries reconciled

Ledger Core independence established

Dependency rules satisfied

Project registry specified

Project lifecycle specified

Scope and requirements specified

Work breakdown structures specified

Activity semantics specified

Dependency graph invariants specified

Scheduling algorithms specified

Resource constraints specified

Baseline semantics specified

Estimation requirements specified

Resource assignments specified

Timesheet integration specified

Procurement integration specified

Contract integration specified

Physical progress semantics specified

Milestone and deliverable semantics specified

Change controls specified

Earned value semantics specified

Forecasting requirements specified

Programme management specified

Portfolio management specified

Financial integration specified

Commissioning and handover specified

Closure requirements specified

Evidence preservation specified

Persistence contracts specified

Offline and federation boundaries specified

Concurrency and recovery specified

Security and privacy specified

Independent verification requirements specified

Independent design review completed

Formal D4 assessment completed

Reset checklist

These are proposed acceptance gates, not an independently certified D4 result.

### PART LXXXVII — COMPLETE PROJECT ECOSYSTEM

### 126\. Vimbai project architecture

### Portfolio management

Strategic objectives and initiative selection

### Programme management

Coordinated projects and shared benefits

### Project management

Scope · Schedule · Resources · Execution

Work packages

Activities

Milestones

Deliverables

Resources

Progress

### Specialist business authorities

Costing · Budgeting · Contracts · Procurement · Inventory · Assets · Payroll

### Accounting

Financial recognition and measurement

### Ledger Core

One authoritative financial recording engine

### Reporting · Analytics · Intelligence

Continuous operational and financial visibility

### PART LXXXVIII — REPOSITORY VERIFICATION STATUS

### 127\. Completed inspection and outstanding work

| Inspection                                           | Status                             |
| ---------------------------------------------------- | ---------------------------------- |
| Actual repository access                             | Successful                         |
| Current commit pinned                                | Verified                           |
| Complete domains inventory                           | Verified — 331 entries             |
| Projects directory absence                           | Verified                           |
| Contracts design existence                           | Verified                           |
| Procurement design existence                         | Verified                           |
| Sales design existence                               | Verified                           |
| Job costing implementation                           | Opening 3,500 characters inspected |
| Accounting progress implementation                   | Opening 3,500 characters inspected |
| Appropriation control implementation                 | Opening 3,500 characters inspected |
| Investment monitoring implementation                 | Opening 3,500 characters inspected |
| Automation task implementation                       | Opening 3,500 characters inspected |
| Contracts design                                     | Opening section inspected          |
| Procurement design                                   | Opening section inspected          |
| Dependency rules                                     | Opening 3,500 characters inspected |
| Complete sibling-crate design reconciliation         | Pending                            |
| Complete repository-wide project functionality audit | Pending                            |
| Compilation and testing                              | Not executed                       |
| Repository modifications                             | None                               |
| Formal D4 assessment                                 | Not established                    |

### 128\. Principal implementation blockers

The following must be resolved before claiming comprehensive implementation readiness:

* Existing job costing retrieval contains a fixed limit of 500 records before company filtering.

* Existing appropriation control permits inherited behaviours that require reconciliation before strict project budget enforcement.

* Existing financial investment portfolios must remain distinguishable from operational project portfolios.

* Existing automation tasks must remain distinguishable from project activities.

* Contracts, Procurement and Sales currently have design documents but no Rust implementations in their respective domain directories.

* The complete existing design documents and project-related consumers require further inspection.

* Scheduling algorithms, resource reservation semantics and financial integration contracts require implementation and independent verification.

The proposed package name, directory decomposition, methodology profiles and scheduling architecture are design decisions I have made based on the inspected repository and Vimbai's established objectives. They are not claims that these components already exist.

### PART LXXXIX — PERMANENT ARCHITECTURAL MANDATE

### 129\. Final specification

The `domains/projects/` crate shall become Vimbai's universal project, programme and portfolio management authority.

It shall support the complete operational lifecycle of projects, from conception and feasibility through planning, scheduling, resource administration, execution, monitoring, commissioning, handover and closure.

It shall support individuals, households, communities, sole traders, companies, governments and international organisations.

It shall operate across supported industries, jurisdictions, currencies, languages, methodologies, hardware environments and connectivity conditions.

It shall be:

* Offline-first and sovereign.

* Modular and extensible.

* Deterministic and independently verifiable.

* Concurrent and distributed.

* Secure and resilient.

* Resource-aware and recoverable.

* Continuously integrated with authoritative financial processing.

Adding another industry, project methodology, Book type or organisational structure shall ordinarily require extending applicable profiles and integration contracts rather than rewriting the entire project management engine.

Projects determines what work must be done and what work has been accomplished. Contracts determines what has been agreed. Costing determines the applicable costs. Budgeting controls financial authorisation. Accounting determines financial recognition. Ledger Core preserves authoritative financial truth.

One universal project management infrastructure.

One authoritative financial engine.

No duplication. No competing ledger. No arbitrary permanent business capacity ceilings.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned owner-design narrative (not implementation evidence): [PROJECTS-DESIGN.md](PROJECTS-DESIGN.md) line 425. The owner-local tree identifies the canonical project master, which distinguishes project baseline descriptors from observed work evidence; archive coverage statements describe historical planned-path counts, not completed runtime.

Required invariant: A descriptive baseline revision must remain separate from an observation of work completion. A revised planned milestone description leaves the earlier edition readable and cannot by itself produce delivery acceptance or financial recognition.

Proposed acceptance (NotRun): Create synthetic project P-01 with planned milestone M-01 revision 1 label Draft and revision 2 label Review, and no observed work record. Expect both historical editions and current label Review, with observed completion absent and no delivery or accounting effect.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns project plans, work progression and milestone acceptance.

#### Does not own

This file does not own independent authority for funding, stock, payment, or publishing.

#### Invariants

Revision 52 source observation at 2187ba166dcc (blob 124bac087f352b55e0ef970a98bd515609122ac0): Dedicated Projects directory is design-only.

Proposed readiness behavior: Pin project revision and delivery evidence separately from job operational close, expense and release.

Revision 33 source observation at 2187ba166dcc (blob 124bac087f352b55e0ef970a98bd515609122ac0): The pinned Projects directory contains a design, not a Rust implementation. Reporting calculations do not implement a project lifecycle.
Proposed protected behavior: Version scope, baseline, funded capacity, work packages and milestones. Separate planned progress, performed work, independent customer acceptance and approved accounting measurement. No milestone automatically recognizes revenue, requests a payment or changes a supplier balance.

#### Integration

```text
approved project and contract evidence
   ↓
scoped commercial or accounting authority
   ↓
authorized project and financial consumers
```

#### Scalability

No semantic limit is imposed on eligible obligations, work packages or exact amounts. Bound work using explicit scope budgets.

#### Determinism

Freeze source versions and deterministic evidence ordering before any effect.

#### Resource safety

Use Safe Rust and bounded native concurrency. Restore projections without deleting durable owner evidence.

#### Errors

Distinguish invalid, stale, incomplete, conflicting and unknown outcomes.

#### Serialization

Carry stable scope, exact units/amounts and immutable source/cut revisions. Separate physical, contractual and financial receipts.

Bind immutable project/work package revision, accepted evidence references, quantity units and owner scope; accounting and billing receipts remain separate.

#### Testing

Proposed acceptance IDs OP01, OP05, OP08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PRJ01, PRJ02, PRJ03, PRJ04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---


## Revision 33: work evidence to recognized project revenue

1. Freeze scope, project baseline, signed contract edition, stable obligation
   IDs and exact eligible consideration. Keep each obligation and milestone
   identity stable across display reorder; a later change order receives a
   version with effective period and separate approval. Legacy list indices are
   compatibility locators only.
2. Bind eligible allocation weights and rounding policy to the exact contract
   edition. The total allocation must equal the exact eligible amount. Round at
   the declared boundary and allocate remaining minor units deterministically;
   missing weights or an unexplained residual are unresolved. An explicit
   zero requested recognition is not a command to recognize the balance.
3. Record performed work, independent acceptance and approved measure of
   progress by distinct owner receipts. No projected cost ratio or milestone
   display alone qualifies earned value. Verify accepted evidence and prior
   recognized amount at one cut, and derive incremental recognition. If
   previously posted recognition exceeds the revised justified amount, process
   a distinct authorized correction rather than silently changing history.
4. At the durable commit compare current Book scope, obligation revision,
   approved method and open period fence. Bind stable operation identity and
   exact semantic fingerprint to the committed financial treatment. Capability
   failure stops protected execution; missing contract projection after a
   journal does not authorize a duplicate. Retry returns original evidence or
   remains Unknown until the owner can resolve it.
5. Track invoiced, collected, earned, eligible WIP and realized cost independently.
   Keep unbilled or disputed amounts visible without assuming any one position
   proves another. Freeze each project financial statement cut and do not
   infer complete coverage from arithmetic balance. Renew disclosure authority
   separately for release. Native Projects and Contracts remain proposed until
   owner operations are implemented and qualified.


### Revision 79: Qualified milestones, job-cost reconciliation and project closeout

**Status:** planned, PC79 acceptance cases NotRun. This design does not claim that the Projects crate exists at the pinned baseline.

1. Define one compatibility-safe read-only evidence model first: project and Book identity, original operation, approved baseline, immutable requirement, deliverable/version/lot, expected quantity and currency, normalized evidence cut, qualified completed portion, authority and evidence status. Preserve old aliases and evidence history. Require owner-issued identities and exact links in migration; matching counts, quantities and totals are insufficient. Historical reconstruction reads old revisions without unlocking old writes.
2. Separate planned work, physical completion, contract acceptance, budget commitment, actual cost, invoice issue, posted amount and verified settlement. Project completion never becomes customer acceptance. Contracts supplies accepted quantities; Costing owns job charges; Budgeting owns capacity; Invoicing owns issuance; Accounting and Ledger own recognition and posting. At ten completed and seven accepted, retain three outstanding or rejected and rework under new version/lot; never reset the seven.
3. Use one expected-revision durability boundary for approved native commitments and project-local application; the receipt and original operation are saved with the effect. No new side effect on unknown reply. For cross-owner effects use durable intents and owner-receipt reconciliation, without treating outbox delivery as posting. If the backend cannot prove safe commit, return unsupported before qualified writes. For legacy cost-update interruption, reconcile charge identities and rebuild project view once, preserving originals, rather than issuing a second charge.
4. Earned value inputs are aligned by cut, scope and currency. Use shared exact calculations with named rounding at display. Planned 100, earned 80, actual 90 yields -20 schedule and -10 cost variance; a verified zero denominator differs from an unobserved actual. Preserve every published measure and basal plan when rebaselining. Close only after reconciled scope, delivery, procurement, outstanding obligations, ledger evidence and an authorized disposition of surviving duties. Reports hide underlying attachments and counterparties unless separately authorized.


## Revision 112: Project planning and verified execution

Added 211 co-located module companions covering eleven named project delivery families. At this revision, Projects has its master design but no Cargo manifest or Rust source. [workflow.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/workflow/src/workflow.rs) already owns generic workflow instance and task operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) owns job cost records and profitability; [revenue_recognition.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/revenue_recognition.rs) already handles accounting measurement and recognition. Reuse these owning ports rather than duplicate them.

Implement in order: scoped identity and authorized commands; initiation and immutable revision lifecycle; WBS and dependency graph; deterministic schedule and progress; release/acceptance; then cross-domain changes. Verify prior capability preservation first and keep 100% recorded progress distinct from accepted work and recognized revenue. See [PRJ112 acceptance](PROJECTS-DELIVERY-ACCEPTANCE-112.md).


## Revision 113: Project controls, resources and handover

Added 229 co-located module companions across seventeen planned families. [appropriation_control.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/budgeting/src/appropriation_control.rs) owns its appropriation operations; [job_costing.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/costing/src/job_costing.rs) writes its cost entry before updating the job summary, so an observed entry does not alone prove a reconciled job total. [fixed_assets_register.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/assets/src/fixed_assets_register.rs) exposes separately identified asset operations; a Project delivery label is not a transfer of asset custody or title.

Implementation order: scope and authority evidence; capacity and owner-qualified budget/contract references; reservations, receipt, time and inspection; accepted commissioning and controlled handover; verified close. Keep draft requirements, approved reservations, accepted delivery and financial effects distinct. Use [PRJ113 acceptance](PROJECTS-CONTROLS-ACCEPTANCE-113.md) before enabling qualified flows.
#### Ownership

This section owns the Projects Rev114 implementation companion map for persistence, queries, projections, events, offline work, sync and federation, concurrency, resilience, recovery, authority references, privacy, interoperability, migration and diagnostics.

#### Does not own

Projects does not own transport guarantees, security policy, financial reporting meaning, source custody or ledger posting.

#### Invariants

Baseline repository `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` is unchanged; 236 planned Rust paths gain companion designs only. All prior sections and companions remain intact.

#### Integration

```text
Projects planned module inventory
   ↓
Projects execution implementation companions
   ↓
Projects implementers
```

#### Scalability

No semantic limit is imposed on Projects throughput. Deployments enforce explicit admission budgets without dropping durable work.

#### Determinism

Persist original operation identity; publication and recovery are justified by matching authoritative source cuts.

#### Resource safety

Keep provisional local changes and restricted provenance within authorized scopes. Use safe Rust for new implementation.

#### Errors

Never promote an uncertain or merely transported request to an applied project operation.

#### Serialization

Version new contracts independently and preserve prior representations.

#### Testing

See [PROJECTS-EXECUTION-ACCEPTANCE-114.md](PROJECTS-EXECUTION-ACCEPTANCE-114.md) for ten draft cases. No Projects acceptance case was executed.

#### Ownership

This section owns the Rev115 Projects file-by-file extension for performance, earned value, forecasts, scenarios, sustainability, safety, compliance, collaboration, communication, methodologies, industries, programmes, portfolios, evidence, integrations and reconciliation.

#### Does not own

Projects cannot approve external obligations or produce accounting, stock or authority evidence by inference.

#### Invariants

Preserve existing sections, source and prior companion files. Baseline: `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`. Added 324 planned Rust-path companions without creating source.

#### Integration

```text
Projects repository module inventory and adjacent owner behavior
   ↓
Projects revision 115 readiness contracts
   ↓
Projects implementation and acceptance reviewers
```

#### Scalability

No semantic limit is imposed on eligible linked projects or measurement records. Use bounded pages or work segments with reproducible continuation.

#### Determinism

Report matched sources at frozen editions and prevent duplicate contribution via overlapping membership.

#### Resource safety

Use safe Rust, preserve evidence classification, and isolate simulation from authoritative effect.

#### Errors

Indeterminate evidence, a missing operand or conflicting scope cannot become a qualified result.

#### Serialization

Version calculation method, input presence and exact provenance while preserving historical meanings.

#### Testing

Refer to [PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md](PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md) for the proposed scenarios. Adjacent tests verify the baseline, not these unimplemented modules.

#### Ownership

This section owns the Rev116 Projects planned-path crosswalk, completing checked Rust coverage and adding local configuration and schema companions.

#### Does not own

This file does not own runtime implementation, authority decisions, financial semantics, or public route registration.

#### Invariants

At pin `2187ba166dcc30a77bdfd54f24547caff9a3f0cb`, each of the 1,312 Rust paths found in the master’s Projects source/test/benchmark trees now has a source file or companion. The revision adds 198 Rust-path companions and 41 JSON-path companions. No implementation is asserted. Earlier designs and their quoted original repository text are preserved.

#### Integration

```text
Projects planned paths and owning API contracts
   ↓
Projects Rev116 readiness handoff
   ↓
Projects implementers
```

#### Scalability

No semantic limit is imposed on Projects records. Limit admitted per-operation work by configuration and expose resumable partial states.

#### Determinism

Use stable scoped identity, explicit revision ordering and owner-verified evidence at a consistent source cut.

#### Resource safety

Use safe Rust for implementation and restrict scope, data and authority before materialization.

#### Errors

Unknown decisions, invalid configuration or incompatible schema versions cannot imply approval or success.

#### Serialization

Configuration and schema companions remain Markdown; activate no JSON, code or public contract from this archive.

#### Testing

See [PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md](PROJECTS-FOUNDATIONS-AND-CUTOVER-ACCEPTANCE-116.md) for 11 unrun conformance cases. Coverage is a planned path check, not production or runtime acceptance.
