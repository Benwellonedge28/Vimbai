**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI WORKFLOW

### Comprehensive domain architecture and engineering design specification

| Specification            | Definition                                                                    |
| ------------------------ | ----------------------------------------------------------------------------- |
| Target directory         | rust/crates/domains/workflow/                                                 |
| Existing package         | vimbai_service_workflow                                                       |
| Proposed design document | WORKFLOW-DESIGN.md                                                            |
| Target readiness         | D4 — implementation readiness                                                 |
| Implementation language  | Safe Rust                                                                     |
| Architecture             | Offline-first, distributed, federated, sovereign and resilient                |
| Primary responsibility   | Business process definition, execution, coordination and lifecycle management |
| Financial authority      | Ledger Core                                                                   |
| Execution infrastructure | Runtime                                                                       |
| Security authority       | Security and Access Control                                                   |
| Intended scale           | Individual offline Books through multinational organisations and governments  |
| Extensibility            | Declarative, versioned, capability-driven workflows                           |

### PART I — ACTUAL REPOSITORY INSPECTION

### 1\. Verified repository structure

I accessed the actual Vimbai repository through the Repository Manager.

Verified commit:

`09aa27e603fde01f3b5aaa535387659d6826ce2e`

[View the verified Workflow crate](https://github.com/Benwellonedge28/Vimbai/tree/09aa27e603fde01f3b5aaa535387659d6826ce2e/rust/crates/domains/workflow)

The existing structure is:

```text
rust/crates/domains/workflow/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── orchestration.rs
    └── workflow.rs
```

Existing Rust source

### 41,564 bytes

workflow.rs

25,186 bytes

orchestration.rs

15,775 bytes

lib.rs

603 bytes

### 2\. Existing package manifest

The actual manifest declares:

```toml
[package]
name = "vimbai_service_workflow"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Workflow service: the definitions a step runs through and the instances that walk them."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The package name and existing workspace conventions shall be preserved.

### 3\. Existing responsibilities

| File             | Actual responsibility                                                                           |
| ---------------- | ----------------------------------------------------------------------------------------------- |
| workflow.rs      | Workflow definitions, instances, human tasks, assignments, approvals, rejections and routing    |
| orchestration.rs | Ordered multi-step workflow simulation, retry metadata, cancellation and simulated compensation |
| lib.rs           | Public exports and architectural boundaries                                                     |

The crate already contains three persistent record kinds:

```rust
RecordKind::new(
    "WorkflowDefinition",
    "OWNS_WORKFLOW_DEFINITION"
);

RecordKind::new(
    "WorkflowInstance",
    "OWNS_WORKFLOW_INSTANCE"
);

RecordKind::new(
    "OrchestratedWorkflow",
    "OWNS_ORCHESTRATED_WORKFLOW"
);
```

### 4\. Most significant repository discovery

Vimbai's existing distributed workflow orchestration does not actually execute the services it describes.

The existing `run_orchestration()` function walks through the configured steps and marks them completed without invoking the named services.

Its response explicitly includes:

```json
{
  "status": "completed",
  "requests_sent": 0
}
```

Similarly, `compensate_orchestration()` changes recorded step statuses without executing the corresponding compensation operations.

The source documentation openly acknowledges this limitation.

Consequently, the existing implementation is a workflow recording and simulation foundation, not yet a fully operational distributed business process engine.

### 5\. Verified weaknesses requiring correction

| Existing behaviour                                                      | Required production behaviour                                |
| ----------------------------------------------------------------------- | ------------------------------------------------------------ |
| Orchestration marks steps completed without executing them              | Require authoritative execution receipts                     |
| Compensation changes statuses without performing compensations          | Execute authorised compensation commands and verify outcomes |
| First listed step becomes the entry point                               | Explicit validated entry-point definition                    |
| Definitions can be modified in place                                    | Immutable published versions                                 |
| Running instances read the current definition                           | Pin each instance to its original definition version         |
| Empty rejection route falls through to normal next steps                | Explicit rejection semantics                                 |
| Missing transition targets are silently skipped                         | Reject invalid workflow graphs                               |
| Arbitrary action strings become task statuses                           | Typed and validated transitions                              |
| Caller supplies completed_by_user_id                                    | Obtain actor identity from authenticated context             |
| Caller supplies operational timestamps                                  | Authoritative clock evidence                                 |
| Task assignment is stored but not enforced within completion function   | Require authoritative assignment and permission checks       |
| Instance status and tasks can be directly overwritten                   | Controlled state-machine transitions                         |
| Instances and definitions can be deleted                                | Governed archival and retention                              |
| Completed workflows can be relabelled cancelled                         | Preserve completed execution history                         |
| Failed or cancelled instances can become completed when no tasks remain | Enforce terminal-state invariants                            |
| Retry count defaults to three                                           | Versioned configurable retry policies                        |
| Retry metadata exists without actual retry execution                    | Runtime-backed durable retries                               |
| Orchestrations limited to 500 records                                   | Indexed, complete pagination                                 |
| Definitions limited to 1,000 records                                    | Indexed, complete pagination                                 |
| Whole task arrays are rewritten                                         | Concurrency-safe granular transitions                        |
| Service URLs are supplied in workflow payloads                          | Trusted capability registry and authorised dispatch          |
| No explicit parallel join semantics                                     | Deterministic fork-and-join processing                       |
| No demonstrated atomic transition and dispatch contract                 | Durable transactional coordination                           |

These findings concern the inspected crate itself. They do not establish that every upstream API or security layer lacks additional protections.

### PART II — CROSS-CRATE RECONCILIATION

### 6\. Existing Automation and Workflow overlap

At the same verified commit, I inspected the public library interfaces of the neighbouring Automation, Application, Events, Integrations and Notifications crates.

The following existing components are particularly important:

```text
rust/crates/
├── application/
│   ├── automation-hands/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       └── standard.rs
│   └── src/
│       ├── lib.rs
│       └── realtime.rs
│
├── domains/
│   ├── automation/
│   │   ├── AUTOMATION-DESIGN.md
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── automations.rs
│   │       ├── defaults.rs
│   │       ├── engine.rs
│   │       ├── execution.rs
│   │       ├── handler.rs
│   │       ├── task.rs
│   │       ├── types.rs
│   │       └── tests.rs
│   │
│   └── workflow/
│       └── src/
│           ├── lib.rs
│           ├── orchestration.rs
│           └── workflow.rs
│
└── platform/
    ├── events/
    ├── notifications/
    ├── integrations/
    ├── intelligence/
    ├── access-control/
    ├── identity/
    └── offline-sync/
```

The existing Automation crate already exposes:

```rust
Engine
EngineError
Metrics
Trigger
TaskExecution
ActionRequest
NoActions
StepHandler
TaskDefinition
TaskRequest
TaskStatus
TaskType
```

The existing `application/automation-hands/` crate actually implements business actions, including:

```rust
pub const ACTIONS: [&str; 2] = [
    "post_depreciation",
    "close_period"
];
```

Unlike the existing Workflow orchestration simulation, Automation Hands contains implementations that invoke actual domain operations.

This existing infrastructure must be reused and expanded appropriately.

### 7\. Workflow versus Automation

| Responsibility                  | Workflow              | Automation                      |
| ------------------------------- | --------------------- | ------------------------------- |
| Business process definitions    | Owns                  | Consumes                        |
| Human approval processes        | Owns                  | Can trigger                     |
| Process state machines          | Owns                  | Consumes                        |
| Conditional business routing    | Owns                  | Consumes                        |
| Parallel business processes     | Owns                  | Can initiate                    |
| Business process compensation   | Owns coordination     | Can initiate                    |
| Recurring automation rules      | Consumes              | Owns                            |
| Automatic trigger configuration | Consumes              | Owns                            |
| Scheduled automation            | Consumes              | Owns policy                     |
| Automated action execution      | Coordinates           | Uses shared execution contracts |
| Process deadlines               | Owns business meaning | Can trigger escalation          |
| Technical scheduling            | Runtime               | Runtime                         |
| Actual financial operations     | Relevant domain       | Relevant domain                 |

Automation determines when work should happen automatically. Workflow determines how a business process progresses. Application handlers perform the actual business operations. Runtime provides the execution infrastructure.

Neither Automation nor Workflow should develop an independent implementation of every financial operation.

### 8\. Authoritative ownership boundaries

| Component       | Authoritative responsibility                                        |
| --------------- | ------------------------------------------------------------------- |
| Workflow        | Business process progression and coordination                       |
| Automation      | Automated rules and triggers                                        |
| Application     | Cross-domain action implementation                                  |
| Runtime         | Workers, scheduling, execution, resource management and supervision |
| Ledger Core     | Committed financial truth                                           |
| Ledger Services | Ledger operation interfaces                                         |
| Accounting      | Accounting recognition and journals                                 |
| Security        | Security decisions and policy                                       |
| Access Control  | RBAC and ABAC                                                       |
| Identity        | Authenticated actor evidence                                        |
| Books           | Book lifecycle and capabilities                                     |
| Tenancy         | Organisation and tenant isolation                                   |
| Events          | Event publication and delivery                                      |
| Notifications   | Notification delivery and preferences                               |
| Documents       | Document generation and management                                  |
| Intelligence    | Explainable recommendations                                         |
| Compliance      | Regulatory requirements                                             |
| Audit           | Independent assurance                                               |
| Risk            | Risk assessment                                                     |
| Database        | Persistence and transaction isolation                               |
| Offline Sync    | Replication and synchronisation                                     |
| Monetization    | Commercial feature entitlements                                     |

Runtime is included as a target architectural boundary, not as a newly verified existing standalone crate.

### PART III — FUNDAMENTAL PURPOSE

### 9\. Universal business process infrastructure

Vimbai Workflow shall become a durable, configurable and independently verifiable business process engine capable of coordinating financial and non-financial activities throughout Vimbai.

It must support:

* Individual and household activities.

* Community administration.

* Procurement and expenditure approval.

* Accounting and financial operations.

* Employee onboarding and payroll coordination.

* Asset acquisition and disposal.

* Inventory and manufacturing processes.

* Tax preparation and filing.

* Audit and compliance remediation.

* Corporate governance.

* Government administrative processes.

* International and inter-organisational collaboration.

* Custom processes defined by authorised users.

Adding a new Book, business domain, action, organisation or workflow type must not require rewriting the workflow engine.

### 10\. End-to-end architecture

User action

Automation

Domain event

### Vimbai Workflow

Definitions · Instances · Decisions · Tasks · Approvals · Coordination

Human tasksAuthorised participants

Service tasksApplication action handlers

Authoritative domain operations

Accounting, Assets, Payroll, Taxation, Inventory and other domains

Execution evidence

Committed receipts, failures, pending outcomes and reconciliation

Durable workflow transition

Advance, wait, retry, escalate, compensate or terminate

Workflow shall coordinate operations without becoming the authoritative owner of their financial or economic results.

### PART IV — ROOT DIRECTORY

### 11\. Proposed expanded crate

```text
rust/crates/domains/workflow/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── WORKFLOW-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── definitions/
├── templates/
├── profiles/
├── policies/
├── capabilities/
├── fixtures/
├── locales/
├── docs/
│
├── src/
├── tests/
├── benches/
└── examples/
```

All subsequent directory structures represent proposed expansions of the existing crate.

### PART V — FOUNDATION

### 12\. Canonical workflow foundations

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── workflow_context.rs
│   ├── organisation_context.rs
│   ├── book_context.rs
│   ├── participant_context.rs
│   ├── execution_context.rs
│   ├── workflow_scope.rs
│   ├── version.rs
│   ├── provenance.rs
│   ├── correlation.rs
│   ├── causation.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── definition.rs
│   ├── instance.rs
│   ├── process.rs
│   ├── node.rs
│   ├── transition.rs
│   ├── token.rs
│   ├── task.rs
│   ├── participant.rs
│   ├── assignment.rs
│   ├── decision.rs
│   ├── execution.rs
│   ├── attempt.rs
│   ├── receipt.rs
│   ├── obligation.rs
│   └── status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── action_provider.rs
    ├── capability_provider.rs
    ├── participant_provider.rs
    ├── authorisation_provider.rs
    ├── event_provider.rs
    ├── clock_provider.rs
    ├── runtime_provider.rs
    ├── notification_provider.rs
    ├── policy_provider.rs
    └── operation_outcome.rs
```

Canonical types must be defined once and reused across the entire crate.

Workflow identifiers must distinguish definitions, definition versions, instances, tasks, node activations, attempts and business operations.

### PART VI — WORKFLOW DEFINITIONS

### 13\. Expansion of existing `workflow.rs`

```text
src/definitions/
├── mod.rs
├── definition.rs
├── definition_registry.rs
├── definition_identity.rs
├── definition_metadata.rs
├── definition_schema.rs
│
├── construction/
│   ├── mod.rs
│   ├── definition_builder.rs
│   ├── node_builder.rs
│   ├── transition_builder.rs
│   ├── participant_builder.rs
│   └── configuration_builder.rs
│
├── validation/
│   ├── mod.rs
│   ├── schema_validation.rs
│   ├── graph_validation.rs
│   ├── entry_point_validation.rs
│   ├── exit_point_validation.rs
│   ├── transition_validation.rs
│   ├── capability_validation.rs
│   ├── participant_validation.rs
│   ├── policy_validation.rs
│   └── validation_report.rs
│
├── versioning/
│   ├── mod.rs
│   ├── definition_version.rs
│   ├── immutable_revision.rs
│   ├── version_comparison.rs
│   ├── compatibility_check.rs
│   └── version_history.rs
│
└── lifecycle/
    ├── mod.rs
    ├── draft.rs
    ├── review.rs
    ├── approval.rs
    ├── publication.rs
    ├── activation.rs
    ├── suspension.rs
    ├── deprecation.rs
    ├── retirement.rs
    └── archival.rs
```

Published workflow definitions shall be immutable.

Changing a published definition creates a new version. Existing instances continue using their pinned version unless an explicitly authorised and validated migration occurs.

### PART VII — PROCESS GRAPH

### 14\. Workflow graph representation

```text
src/graph/
├── mod.rs
├── process_graph.rs
├── node_registry.rs
├── edge_registry.rs
├── graph_identity.rs
│
├── analysis/
│   ├── mod.rs
│   ├── reachability.rs
│   ├── unreachable_nodes.rs
│   ├── dead_end_detection.rs
│   ├── cycle_analysis.rs
│   ├── dependency_analysis.rs
│   ├── termination_analysis.rs
│   └── deadlock_analysis.rs
│
├── compilation/
│   ├── mod.rs
│   ├── graph_compiler.rs
│   ├── execution_plan.rs
│   ├── transition_index.rs
│   ├── dependency_index.rs
│   └── compilation_receipt.rs
│
└── verification/
    ├── mod.rs
    ├── structural_invariants.rs
    ├── routing_invariants.rs
    ├── synchronisation_invariants.rs
    └── graph_verification.rs
```

Workflow graphs must support intentional loops without permitting uncontrolled infinite execution.

General termination cannot always be proven statically. Runtime execution budgets, loop policies and explicit waiting states shall provide additional protection.

### PART VIII — WORKFLOW NODES

### 15\. Extensible node types

```text
src/nodes/
├── mod.rs
├── node_definition.rs
├── node_type.rs
├── node_registry.rs
├── node_configuration.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── start_node.rs
│   ├── end_node.rs
│   ├── terminate_node.rs
│   └── suspend_node.rs
│
├── tasks/
│   ├── mod.rs
│   ├── human_task.rs
│   ├── manual_task.rs
│   ├── service_task.rs
│   ├── approval_task.rs
│   ├── review_task.rs
│   ├── verification_task.rs
│   └── notification_task.rs
│
├── control/
│   ├── mod.rs
│   ├── decision_node.rs
│   ├── conditional_node.rs
│   ├── fork_node.rs
│   ├── join_node.rs
│   ├── merge_node.rs
│   ├── loop_node.rs
│   └── boundary_node.rs
│
├── waiting/
│   ├── mod.rs
│   ├── timer_node.rs
│   ├── event_wait_node.rs
│   ├── message_wait_node.rs
│   ├── signal_wait_node.rs
│   └── external_confirmation_node.rs
│
└── composite/
    ├── mod.rs
    ├── subprocess_node.rs
    ├── reusable_process_node.rs
    ├── multi_instance_node.rs
    └── compensation_node.rs
```

Node types shall describe workflow semantics, not implement unrelated domain operations.

For example, a tax filing node invokes an authorised Taxation capability rather than implementing tax filing internally.

### PART IX — TRANSITIONS AND ROUTING

### 16\. Deterministic process routing

```text
src/transitions/
├── mod.rs
├── transition.rs
├── transition_identity.rs
├── transition_context.rs
├── transition_result.rs
│
├── conditions/
│   ├── mod.rs
│   ├── condition.rs
│   ├── condition_expression.rs
│   ├── condition_evaluation.rs
│   ├── condition_validation.rs
│   └── unknown_condition.rs
│
├── routing/
│   ├── mod.rs
│   ├── unconditional_route.rs
│   ├── conditional_route.rs
│   ├── approval_route.rs
│   ├── rejection_route.rs
│   ├── failure_route.rs
│   ├── timeout_route.rs
│   ├── cancellation_route.rs
│   └── default_route.rs
│
└── execution/
    ├── mod.rs
    ├── transition_guard.rs
    ├── transition_selection.rs
    ├── transition_application.rs
    ├── transition_receipt.rs
    └── transition_history.rs
```

Rejection shall never silently become approval or normal progression.

An absent rejection route must result in an explicitly configured outcome, such as rejection termination, manual intervention or a validated fallback.

### PART X — GATEWAYS

### 17\. Parallel and conditional execution

```text
src/gateways/
├── mod.rs
├── gateway_definition.rs
├── gateway_context.rs
│
├── exclusive/
│   ├── mod.rs
│   ├── exclusive_split.rs
│   ├── exclusive_merge.rs
│   └── route_selection.rs
│
├── parallel/
│   ├── mod.rs
│   ├── parallel_split.rs
│   ├── parallel_join.rs
│   ├── branch_tracking.rs
│   └── synchronisation_guard.rs
│
├── inclusive/
│   ├── mod.rs
│   ├── inclusive_split.rs
│   ├── inclusive_join.rs
│   └── activated_branch_tracking.rs
│
├── event_based/
│   ├── mod.rs
│   ├── event_gateway.rs
│   ├── competing_event.rs
│   └── event_resolution.rs
│
└── complex/
    ├── mod.rs
    ├── quorum_gateway.rs
    ├── threshold_gateway.rs
    ├── custom_join_policy.rs
    └── gateway_validation.rs
```

Parallel gateway: both required verification branches must reach their expected outcomes before the approval task becomes available.

A parallel join must not execute twice because two branches finish concurrently.

### PART XI — WORKFLOW INSTANCES

### 18\. Durable instance management

```text
src/instances/
├── mod.rs
├── instance.rs
├── instance_registry.rs
├── instance_identity.rs
├── instance_version.rs
├── definition_version_binding.rs
│
├── creation/
│   ├── mod.rs
│   ├── instance_request.rs
│   ├── instance_initialisation.rs
│   ├── initial_context.rs
│   ├── entry_point_resolution.rs
│   └── instance_receipt.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── start.rs
│   ├── activate.rs
│   ├── wait.rs
│   ├── suspend.rs
│   ├── resume.rs
│   ├── complete.rs
│   ├── fail.rs
│   ├── cancel.rs
│   ├── terminate.rs
│   └── archive.rs
│
└── history/
    ├── mod.rs
    ├── instance_revision.rs
    ├── instance_timeline.rs
    ├── instance_checkpoint.rs
    ├── instance_snapshot.rs
    └── instance_history.rs
```

The existing arbitrary `update_instance()` operation must be replaced in authoritative paths by validated commands.

### PART XII — STATE MACHINE

### 19\. Canonical workflow lifecycle

```text
src/state/
├── mod.rs
├── workflow_state.rs
├── task_state.rs
├── execution_state.rs
├── compensation_state.rs
├── state_transition.rs
├── transition_table.rs
├── terminal_state.rs
├── state_guard.rs
├── state_invariant.rs
├── state_reconciliation.rs
└── state_verification.rs
```

Simplified lifecycle. Failure, cancellation, compensation and uncertain external outcomes require additional guarded transitions.

The production state model shall distinguish:

| State                  | Meaning                                         |
| ---------------------- | ----------------------------------------------- |
| Created                | Instance durably registered                     |
| Running                | Process has active executable work              |
| Waiting                | Awaiting a required task, event or confirmation |
| Suspended              | Execution intentionally paused                  |
| Completing             | Final obligations are being verified            |
| Completed              | Required process outcomes confirmed             |
| Rejected               | Business rejection outcome reached              |
| Failed                 | Process cannot continue under current policy    |
| Cancellation requested | Cancellation is being coordinated               |
| Cancelled              | Cancellation requirements satisfied             |
| Compensating           | Authorised compensating operations underway     |
| Partially compensated  | Some effects remain                             |
| Compensated            | Required compensation outcomes confirmed        |
| Indeterminate          | External outcome cannot yet be established      |
| Terminated             | Execution forcibly ended with evidence          |

Archival should be a separate retention lifecycle rather than overwriting the execution outcome.

### PART XIII — PROCESS TOKENS

### 20\. Execution position tracking

```text
src/tokens/
├── mod.rs
├── process_token.rs
├── token_identity.rs
├── token_registry.rs
├── token_scope.rs
├── token_activation.rs
├── token_consumption.rs
├── token_fork.rs
├── token_merge.rs
├── token_waiting.rs
├── token_cancellation.rs
├── token_reconciliation.rs
└── token_invariants.rs
```

Tokens represent active execution positions within a process graph.

They replace the ambiguous existing `current_step_ids` representation, which actually stores task identifiers.

A token shall not be consumed twice.

### PART XIV — TASK MANAGEMENT

### 21\. Human and service task lifecycle

```text
src/tasks/
├── mod.rs
├── task.rs
├── task_registry.rs
├── task_identity.rs
├── task_definition.rs
├── task_instance.rs
├── task_activation.rs
│
├── human/
│   ├── mod.rs
│   ├── human_task.rs
│   ├── task_instructions.rs
│   ├── required_input.rs
│   ├── task_submission.rs
│   ├── task_review.rs
│   └── human_task_receipt.rs
│
├── service/
│   ├── mod.rs
│   ├── service_task.rs
│   ├── capability_binding.rs
│   ├── action_request.rs
│   ├── action_result.rs
│   └── execution_receipt.rs
│
└── lifecycle/
    ├── mod.rs
    ├── create.rs
    ├── offer.rs
    ├── claim.rs
    ├── assign.rs
    ├── start.rs
    ├── submit.rs
    ├── approve.rs
    ├── reject.rs
    ├── complete.rs
    ├── return_for_revision.rs
    ├── release.rs
    ├── reassign.rs
    ├── suspend.rs
    ├── expire.rs
    └── cancel.rs
```

Task completion shall require a valid action, authenticated actor, applicable permissions, current task version and required evidence.

### PART XV — PARTICIPANTS AND ASSIGNMENTS

### 22\. Dynamic participant resolution

```text
src/participants/
├── mod.rs
├── participant.rs
├── participant_reference.rs
├── participant_type.rs
├── participant_resolution.rs
│
├── bindings/
│   ├── mod.rs
│   ├── identity_binding.rs
│   ├── role_binding.rs
│   ├── attribute_binding.rs
│   ├── organisation_binding.rs
│   ├── department_binding.rs
│   ├── membership_binding.rs
│   └── external_participant_binding.rs
│
└── eligibility/
    ├── mod.rs
    ├── participant_eligibility.rs
    ├── availability_binding.rs
    ├── authority_binding.rs
    └── eligibility_evidence.rs

src/assignments/
├── mod.rs
├── assignment.rs
├── assignment_registry.rs
├── assignment_policy.rs
├── individual_assignment.rs
├── role_assignment.rs
├── group_assignment.rs
├── dynamic_assignment.rs
├── candidate_assignment.rs
├── task_claim.rs
├── reassignment.rs
├── workload_binding.rs
├── assignment_history.rs
└── assignment_verification.rs
```

Workflow owns the assignment of a task.

Access Control determines whether the assigned participant is authorised to perform it.

Assignment alone must never grant financial or administrative permissions.

### PART XVI — APPROVALS

### 23\. Universal approval processes

```text
src/approvals/
├── mod.rs
├── approval_request.rs
├── approval_context.rs
├── approval_requirement.rs
├── approval_decision.rs
├── approval_receipt.rs
│
├── models/
│   ├── mod.rs
│   ├── single_approval.rs
│   ├── sequential_approval.rs
│   ├── parallel_approval.rs
│   ├── unanimous_approval.rs
│   ├── majority_approval.rs
│   ├── supermajority_approval.rs
│   ├── weighted_approval.rs
│   ├── quorum_approval.rs
│   └── conditional_approval.rs
│
├── controls/
│   ├── mod.rs
│   ├── maker_checker_binding.rs
│   ├── segregation_of_duties_binding.rs
│   ├── approval_authority_binding.rs
│   ├── monetary_threshold_binding.rs
│   ├── conflict_of_interest_binding.rs
│   ├── independent_review_binding.rs
│   └── approval_expiry.rs
│
└── lifecycle/
    ├── mod.rs
    ├── request.rs
    ├── review.rs
    ├── approve.rs
    ├── reject.rs
    ├── abstain.rs
    ├── withdraw.rs
    ├── invalidate.rs
    └── finalise.rs
```

Workflow may coordinate an approval required by Security, but it must not duplicate the Security crate's approval policies or override its final authorisation decision.

### 24\. Configurable approval example

### Approval workflow demonstration

Illustrative three-participant approval policyRequired approvals

Any one participant

Majority — two participants

Unanimous approval

Finance manager

Department manager

Authorised director

1 of 3 approvals recorded

Awaiting approvals

Actual execution additionally requires authoritative identity, eligibility, segregation of duties and security verification.

Approval thresholds must be configurable, not fixed to these illustrative values.

### PART XVII — DELEGATION

### 25\. Temporary task responsibility

```text
src/delegation/
├── mod.rs
├── delegation_request.rs
├── delegation_reference.rs
├── delegation_scope.rs
├── delegation_period.rs
├── delegated_assignment.rs
├── authority_binding.rs
├── delegation_acceptance.rs
├── delegation_expiry.rs
├── delegation_revocation.rs
├── delegation_history.rs
└── delegation_verification.rs
```

Workflow delegates task responsibility only within authority established by Security and Access Control.

It shall not create independent security delegation credentials.

### PART XVIII — DECISIONS

### 26\. Business process decision tables

```text
src/decisions/
├── mod.rs
├── decision_definition.rs
├── decision_context.rs
├── decision_result.rs
├── decision_registry.rs
│
├── tables/
│   ├── mod.rs
│   ├── decision_table.rs
│   ├── decision_rule.rs
│   ├── decision_input.rs
│   ├── decision_output.rs
│   ├── hit_policy.rs
│   └── decision_table_validation.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── condition_binding.rs
│   ├── decision_evaluation.rs
│   ├── conflicting_decisions.rs
│   ├── incomplete_information.rs
│   └── decision_explanation.rs
│
└── evidence/
    ├── mod.rs
    ├── decision_provenance.rs
    ├── decision_trace.rs
    └── decision_receipt.rs
```

Business decisions determine process routing.

They must not become an alternative accounting rules engine, tax engine, risk engine or authorisation engine.

### PART XIX — WORKFLOW CONTEXT

### 27\. Typed process variables

```text
src/context/
├── mod.rs
├── workflow_context.rs
├── context_schema.rs
├── context_version.rs
│
├── variables/
│   ├── mod.rs
│   ├── variable_definition.rs
│   ├── variable_value.rs
│   ├── variable_scope.rs
│   ├── variable_binding.rs
│   ├── variable_validation.rs
│   └── variable_history.rs
│
├── mappings/
│   ├── mod.rs
│   ├── input_mapping.rs
│   ├── output_mapping.rs
│   ├── task_mapping.rs
│   ├── subprocess_mapping.rs
│   └── mapping_validation.rs
│
└── protection/
    ├── mod.rs
    ├── sensitive_variable.rs
    ├── variable_access_binding.rs
    ├── redaction_binding.rs
    ├── secret_reference.rs
    └── context_retention_binding.rs
```

Financial variables shall use authoritative shared monetary types.

Workflow context must not store mutable copies of authoritative ledger balances as financial truth.

Sensitive information and credentials should be referenced rather than embedded unnecessarily in workflow histories.

### PART XX — BUSINESS FORMS

### 28\. Human task input contracts

```text
src/forms/
├── mod.rs
├── form_definition.rs
├── form_reference.rs
├── form_schema.rs
├── field_definition.rs
├── field_requirement.rs
├── conditional_field.rs
├── input_validation.rs
├── submission.rs
├── submission_revision.rs
├── attachment_binding.rs
├── document_binding.rs
└── submission_receipt.rs
```

Workflow owns the required input contract for a task.

The user interface owns rendering. Documents owns generated documents. Multimodal owns OCR and extraction.

### PART XXI — CAPABILITY REGISTRY

### 29\. Trusted business action discovery

```text
src/capabilities/
├── mod.rs
├── capability_reference.rs
├── capability_descriptor.rs
├── capability_contract.rs
├── capability_version.rs
│
├── discovery/
│   ├── mod.rs
│   ├── capability_discovery.rs
│   ├── capability_filter.rs
│   ├── book_capability_binding.rs
│   └── entitlement_binding.rs
│
├── validation/
│   ├── mod.rs
│   ├── capability_validation.rs
│   ├── input_contract_validation.rs
│   ├── output_contract_validation.rs
│   ├── permission_requirement_binding.rs
│   └── compatibility_validation.rs
│
└── binding/
    ├── mod.rs
    ├── application_handler_binding.rs
    ├── automation_handler_binding.rs
    ├── external_adapter_binding.rs
    └── capability_resolution.rs
```

The existing `service_url`, `endpoint` and `compensation_url` fields must not be treated as unrestricted executable destinations.

Instead, workflows reference trusted, versioned capabilities.

Illustrative capability identifiers:

```text
accounting.journal.post
accounting.journal.reverse
assets.depreciation.post
inventory.receipt.confirm
payroll.run.prepare
taxation.return.prepare
documents.invoice.generate
audit.finding.review
```

These are proposed capability identifiers, not claims that the corresponding registry entries currently exist.

The existing Automation Hands infrastructure should participate in the shared application action catalogue rather than being duplicated inside Workflow.

### PART XXII — EXECUTION

### 30\. Genuine workflow execution

```text
src/execution/
├── mod.rs
├── execution_request.rs
├── execution_context.rs
├── execution_plan.rs
├── execution_identity.rs
├── execution_result.rs
│
├── dispatch/
│   ├── mod.rs
│   ├── dispatch_request.rs
│   ├── dispatch_authorisation.rs
│   ├── capability_dispatch.rs
│   ├── dispatch_receipt.rs
│   └── runtime_binding.rs
│
├── attempts/
│   ├── mod.rs
│   ├── execution_attempt.rs
│   ├── attempt_identity.rs
│   ├── attempt_history.rs
│   ├── attempt_outcome.rs
│   └── attempt_reconciliation.rs
│
├── results/
│   ├── mod.rs
│   ├── successful_execution.rs
│   ├── rejected_execution.rs
│   ├── failed_execution.rs
│   ├── pending_execution.rs
│   ├── uncertain_execution.rs
│   └── execution_evidence.rs
│
└── completion/
    ├── mod.rs
    ├── receipt_validation.rs
    ├── output_validation.rs
    ├── completion_guard.rs
    ├── transition_binding.rs
    └── completion_receipt.rs
```

### 31\. Execution outcome contract

A proposed typed outcome could take the following form:

```rust
pub enum ActionOutcome<Receipt, Failure, Reference> {
    Succeeded(Receipt),
    AlreadyApplied(Receipt),
    Rejected(Failure),
    Failed(Failure),
    Pending(Reference),
    Indeterminate(Reference),
}
```

This is a conceptual contract, not existing repository code.

An action that returns an HTTP success response is not necessarily a successfully completed business operation.

Workflow must validate the authoritative result required by the capability contract.

### PART XXIII — ORCHESTRATION

### 32\. Expansion of existing `orchestration.rs`

```text
src/orchestration/
├── mod.rs
├── orchestration_definition.rs
├── orchestration_instance.rs
├── orchestration_context.rs
├── orchestration_plan.rs
│
├── sequential/
│   ├── mod.rs
│   ├── sequential_execution.rs
│   ├── dependency_resolution.rs
│   └── sequential_completion.rs
│
├── parallel/
│   ├── mod.rs
│   ├── parallel_execution.rs
│   ├── branch_coordination.rs
│   ├── branch_failure.rs
│   └── parallel_completion.rs
│
├── conditional/
│   ├── mod.rs
│   ├── conditional_execution.rs
│   ├── route_binding.rs
│   └── conditional_completion.rs
│
└── distributed/
    ├── mod.rs
    ├── distributed_process.rs
    ├── remote_action_binding.rs
    ├── participant_coordination.rs
    ├── distributed_receipt.rs
    └── distributed_reconciliation.rs
```

Human workflows and service orchestration shall share one canonical process graph and instance lifecycle.

They must not remain two incompatible workflow engines.

### PART XXIV — SAGA COORDINATION

### 33\. Long-running business transactions

```text
src/sagas/
├── mod.rs
├── saga_definition.rs
├── saga_instance.rs
├── saga_context.rs
├── saga_participant.rs
│
├── planning/
│   ├── mod.rs
│   ├── saga_execution_plan.rs
│   ├── participant_dependency.rs
│   ├── compensation_plan.rs
│   └── irreversible_boundary.rs
│
├── coordination/
│   ├── mod.rs
│   ├── participant_dispatch.rs
│   ├── participant_confirmation.rs
│   ├── participant_failure.rs
│   ├── saga_progress.rs
│   └── saga_completion.rs
│
└── recovery/
    ├── mod.rs
    ├── incomplete_saga.rs
    ├── uncertain_participant.rs
    ├── saga_reconciliation.rs
    └── saga_recovery_receipt.rs
```

A saga coordinates independently committed operations.

It does not replace the atomic transaction guarantees of Ledger Core or the database.

Distributed workflows must not promise global ACID atomicity where participating systems cannot provide it.

### PART XXV — COMPENSATION

### 34\. Actual compensating operations

```text
src/compensation/
├── mod.rs
├── compensation_definition.rs
├── compensation_request.rs
├── compensation_context.rs
├── compensation_identity.rs
│
├── planning/
│   ├── mod.rs
│   ├── compensation_dependency.rs
│   ├── compensation_order.rs
│   ├── compensatable_effect.rs
│   ├── irreversible_effect.rs
│   └── compensation_plan.rs
│
├── execution/
│   ├── mod.rs
│   ├── compensation_authorisation.rs
│   ├── compensation_dispatch.rs
│   ├── compensation_receipt.rs
│   ├── compensation_failure.rs
│   └── uncertain_compensation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── compensation_verification.rs
    ├── partial_compensation.rs
    ├── residual_effect.rs
    ├── manual_remediation.rs
    └── compensation_completion.rs
```

### Compensation example

Inventory reservationConfirmed

Accounting commitmentConfirmed

Supplier confirmationFailed

Authorised compensation sequence

Reverse accounting commitmentAccounting and Ledger Core

Release inventory reservationInventory capability

Workflow becomes compensated only after the required compensating operations are confirmed.

Financial compensation must use authorised reversal or adjustment operations.

Workflow shall never delete committed journal entries to simulate rollback.

### PART XXVI — SUBPROCESSES

### 35\. Reusable and nested workflows

```text
src/subprocesses/
├── mod.rs
├── subprocess_definition.rs
├── subprocess_instance.rs
├── parent_process_reference.rs
├── child_process_reference.rs
├── embedded_subprocess.rs
├── reusable_subprocess.rs
├── event_subprocess.rs
├── multi_instance_subprocess.rs
├── input_mapping.rs
├── output_mapping.rs
├── child_completion.rs
├── child_failure.rs
├── cancellation_propagation.rs
├── compensation_propagation.rs
└── recursion_policy.rs
```

A procurement process may invoke supplier verification, expenditure approval, inventory receipt and accounting subprocesses.

Subprocesses must remain independently versioned and traceable.

Recursive invocation must be controlled by explicit resource and recursion policies.

### PART XXVII — TRIGGERS

### 36\. Workflow initiation contracts

```text
src/triggers/
├── mod.rs
├── trigger_definition.rs
├── trigger_context.rs
├── trigger_identity.rs
├── trigger_result.rs
│
├── manual/
│   ├── mod.rs
│   ├── user_initiation.rs
│   ├── authorised_initiation.rs
│   └── manual_start_receipt.rs
│
├── events/
│   ├── mod.rs
│   ├── domain_event_binding.rs
│   ├── event_filter.rs
│   ├── event_correlation.rs
│   └── event_trigger_receipt.rs
│
└── automation/
    ├── mod.rs
    ├── automation_trigger_binding.rs
    ├── scheduled_trigger_binding.rs
    ├── recurring_trigger_binding.rs
    └── trigger_deduplication.rs
```

Recurring schedules and automation rule ownership remain in Automation.

Workflow receives validated initiation requests.

### PART XXVIII — EVENTS AND SIGNALS

### 37\. Event-driven process coordination

```text
src/signals/
├── mod.rs
├── workflow_signal.rs
├── signal_identity.rs
├── signal_subscription.rs
├── signal_correlation.rs
├── signal_delivery_binding.rs
├── signal_consumption.rs
├── signal_deduplication.rs
├── competing_signal_resolution.rs
├── late_signal.rs
└── signal_receipt.rs

src/messages/
├── mod.rs
├── workflow_message.rs
├── message_correlation.rs
├── message_waiting.rs
├── message_binding.rs
├── message_consumption.rs
├── duplicate_message.rs
└── message_receipt.rs
```

The existing `platform/events/` crate owns event delivery, subscriptions, broker integration and real-time distribution.

Workflow owns how an accepted event changes a process instance.

### PART XXIX — DEADLINES AND TIMERS

### 38\. Business time management

```text
src/time/
├── mod.rs
├── workflow_time_context.rs
├── clock_binding.rs
├── business_calendar_binding.rs
├── timezone_binding.rs
│
├── deadlines/
│   ├── mod.rs
│   ├── workflow_deadline.rs
│   ├── task_deadline.rs
│   ├── approval_deadline.rs
│   ├── deadline_calculation.rs
│   ├── deadline_extension.rs
│   └── deadline_expiry.rs
│
├── timers/
│   ├── mod.rs
│   ├── timer_requirement.rs
│   ├── timer_identity.rs
│   ├── timer_registration_binding.rs
│   ├── timer_expiry_binding.rs
│   ├── timer_cancellation.rs
│   └── timer_reconciliation.rs
│
└── service_levels/
    ├── mod.rs
    ├── service_level_definition.rs
    ├── response_target.rs
    ├── completion_target.rs
    ├── breach_detection.rs
    └── service_level_evidence.rs
```

Workflow determines the business meaning of a deadline.

Runtime and Automation provide timer execution and scheduling.

Timers must survive application restarts and power interruptions.

### PART XXX — ESCALATIONS

### 39\. Delayed and blocked processes

```text
src/escalations/
├── mod.rs
├── escalation_definition.rs
├── escalation_policy.rs
├── escalation_context.rs
├── escalation_level.rs
├── overdue_task_escalation.rs
├── unavailable_participant_escalation.rs
├── failed_action_escalation.rs
├── uncertain_outcome_escalation.rs
├── compliance_escalation.rs
├── reassignment_binding.rs
├── notification_binding.rs
├── escalation_resolution.rs
└── escalation_history.rs
```

Escalation must not automatically grant additional permissions or bypass approval requirements.

### PART XXXI — RETRIES

### 40\. Durable retry policies

```text
src/retries/
├── mod.rs
├── retry_policy.rs
├── retry_context.rs
├── retry_eligibility.rs
├── retry_attempt.rs
├── failure_classification.rs
├── backoff_policy_binding.rs
├── retry_budget_binding.rs
├── retry_schedule_binding.rs
├── retry_exhaustion.rs
├── manual_retry.rs
├── uncertain_outcome_guard.rs
└── retry_receipt.rs
```

Retry policies must distinguish:

| Failure                      | Required treatment                |
| ---------------------------- | --------------------------------- |
| Temporary service outage     | Retry under applicable policy     |
| Invalid business input       | Correction required               |
| Permission denied            | No automatic bypass               |
| Duplicate operation          | Reconcile existing outcome        |
| Unknown external result      | Verify before retrying            |
| Permanent business rejection | Follow rejection or failure route |
| Resource exhaustion          | Runtime-managed backpressure      |
| Exhausted retry policy       | Escalation or manual intervention |

The existing hardcoded default of three retries must become configurable policy.

Retries shall not repeat a financial operation that has already committed.

### PART XXXII — EXCEPTIONS

### 41\. Business exception handling

```text
src/exceptions/
├── mod.rs
├── workflow_exception.rs
├── exception_identity.rs
├── exception_classification.rs
├── exception_context.rs
├── business_exception.rs
├── technical_failure_binding.rs
├── validation_exception.rs
├── security_exception_binding.rs
├── external_outcome_exception.rs
├── exception_route.rs
├── exception_review.rs
├── exception_resolution.rs
└── exception_history.rs
```

Expected business rejections shall not be confused with infrastructure failures.

### PART XXXIII — CANCELLATION AND SUSPENSION

### 42\. Controlled interruption

```text
src/cancellation/
├── mod.rs
├── cancellation_request.rs
├── cancellation_policy.rs
├── cancellation_authorisation.rs
├── active_task_cancellation.rs
├── pending_dispatch_cancellation.rs
├── child_process_cancellation.rs
├── committed_effect_assessment.rs
├── compensation_binding.rs
├── cancellation_completion.rs
└── cancellation_receipt.rs

src/suspension/
├── mod.rs
├── suspension_request.rs
├── suspension_reason.rs
├── suspension_scope.rs
├── suspension_authorisation.rs
├── in_flight_action_binding.rs
├── resumption_request.rs
├── resumption_validation.rs
└── suspension_history.rs
```

Cancelling a workflow does not automatically cancel an already committed financial operation.

Suspending a workflow cannot guarantee that an external action already in progress will stop.

### PART XXXIV — CASE MANAGEMENT

### 43\. Adaptive business processes

Not every business process follows a predictable sequence.

Audits, disputes, investigations, compliance remediation and complex organisational activities may require discretionary tasks.

```text
src/cases/
├── mod.rs
├── case_definition.rs
├── case_instance.rs
├── case_context.rs
├── case_registry.rs
│
├── activities/
│   ├── mod.rs
│   ├── mandatory_activity.rs
│   ├── discretionary_activity.rs
│   ├── conditional_activity.rs
│   └── activity_authorisation.rs
│
├── milestones/
│   ├── mod.rs
│   ├── milestone_definition.rs
│   ├── milestone_requirement.rs
│   ├── milestone_achievement.rs
│   └── milestone_evidence.rs
│
└── lifecycle/
    ├── mod.rs
    ├── case_opening.rs
    ├── case_review.rs
    ├── case_progress.rs
    ├── case_resolution.rs
    └── case_closure.rs
```

Workflow owns generic case progression.

Audit, Risk, Compliance and other domains retain ownership of their substantive case findings and decisions.

### PART XXXV — ADAPTIVE WORKFLOWS

### 44\. Controlled process adaptation

```text
src/adaptation/
├── mod.rs
├── adaptation_request.rs
├── adaptation_policy.rs
├── adaptation_context.rs
├── conditional_task_insertion.rs
├── optional_task_activation.rs
├── participant_substitution.rs
├── route_adaptation.rs
├── process_constraint.rs
├── adaptation_authorisation.rs
├── adaptation_validation.rs
├── adaptation_receipt.rs
└── adaptation_history.rs
```

Adaptation must occur within validated process constraints.

It shall not allow an ordinary participant to remove mandatory controls or financial approvals.

### PART XXXVI — INTELLIGENT WORKFLOWS

### 45\. Integration with Vimbai Intelligence

```text
src/intelligence/
├── mod.rs
├── intelligence_context.rs
├── recommendation_binding.rs
├── process_suggestion.rs
├── task_prioritisation_binding.rs
├── bottleneck_signal.rs
├── anomaly_signal.rs
├── routing_recommendation.rs
├── participant_recommendation.rs
├── process_improvement_suggestion.rs
├── recommendation_explanation.rs
├── human_confirmation.rs
└── recommendation_evidence.rs
```

Vimbai should support intelligent workflow behaviour without requiring generative AI.

Examples include deterministic rules, process history, dependency analysis, workload information and explainable recommendations.

Intelligence owns the recommendation algorithms. Workflow owns whether an authorised recommendation changes a process.

No AI recommendation may independently authorise a financial transaction.

### PART XXXVII — WORKFLOW TEMPLATES

### 46\. Reusable process templates

```text
src/templates/
├── mod.rs
├── template_definition.rs
├── template_registry.rs
├── template_version.rs
├── template_parameter.rs
├── template_validation.rs
├── template_instantiation.rs
├── template_customisation.rs
├── template_upgrade.rs
└── template_provenance.rs
```

### 47\. Proposed template catalogue

```text
workflow/templates/
├── personal/
│   ├── expense_review/
│   ├── financial_goal_review/
│   └── document_organisation/
│
├── household/
│   ├── shared_expense_approval/
│   ├── household_purchase/
│   └── household_budget_review/
│
├── community/
│   ├── membership_application/
│   ├── contribution_review/
│   ├── community_expenditure/
│   └── project_approval/
│
├── accounting/
│   ├── journal_approval/
│   ├── journal_correction/
│   ├── account_reconciliation/
│   └── period_close/
│
├── procurement/
│   ├── purchase_requisition/
│   ├── supplier_onboarding/
│   ├── quotation_review/
│   ├── purchase_order/
│   ├── goods_receipt/
│   └── invoice_matching/
│
├── sales/
│   ├── quotation_approval/
│   ├── customer_onboarding/
│   ├── sales_order/
│   ├── credit_note/
│   └── receivable_followup/
│
├── assets/
│   ├── asset_acquisition/
│   ├── asset_transfer/
│   ├── asset_verification/
│   └── asset_disposal/
│
├── inventory/
│   ├── stock_receipt/
│   ├── stock_transfer/
│   ├── stock_adjustment/
│   └── stock_count/
│
├── payroll/
│   ├── employee_onboarding/
│   ├── payroll_preparation/
│   ├── payroll_approval/
│   └── termination_review/
│
├── taxation/
│   ├── tax_return_preparation/
│   ├── tax_return_approval/
│   ├── tax_filing/
│   └── tax_dispute/
│
├── audit/
│   ├── audit_planning/
│   ├── evidence_review/
│   ├── finding_review/
│   └── remediation/
│
├── compliance/
│   ├── obligation_review/
│   ├── regulatory_submission/
│   └── remediation/
│
├── governance/
│   ├── board_resolution/
│   ├── policy_approval/
│   ├── constitutional_amendment/
│   └── committee_review/
│
├── government/
│   ├── public_procurement/
│   ├── expenditure_authorisation/
│   ├── grant_administration/
│   └── public_service_application/
│
├── international/
│   ├── cross_border_procurement/
│   ├── multi_organisation_approval/
│   └── federated_review/
│
└── custom/
```

These shall be declarative templates referencing authoritative domain capabilities.

They must not contain separate Rust implementations of Accounting, Payroll, Taxation or other domains.

### PART XXXVIII — BOOK PROFILES

### 48\. Workflow for every Book type

```text
workflow/profiles/
├── profile.schema.json
├── personal/
│   └── default.json
├── household/
│   └── default.json
├── community/
│   └── default.json
├── sole_trader/
│   └── default.json
├── partnership/
│   └── default.json
├── company/
│   └── default.json
├── cooperative/
│   └── default.json
├── nonprofit/
│   └── default.json
├── trust/
│   └── default.json
├── foundation/
│   └── default.json
├── government/
│   └── default.json
├── international/
│   └── default.json
└── custom/
```

| Book          | Example workflow capabilities                      |
| ------------- | -------------------------------------------------- |
| Personal      | Personal tasks, reminders and reviews              |
| Household     | Shared responsibilities and expenditure approvals  |
| Community     | Membership, contributions and collective decisions |
| Sole trader   | Purchases, expenses and customer activities        |
| Company       | Multi-department business processes                |
| Cooperative   | Member participation and collective approvals      |
| Non-profit    | Grant administration and expenditure controls      |
| Trust         | Trustee review and authorised decisions            |
| Government    | Public administration and statutory processes      |
| International | Federated multi-organisation coordination          |

Adding a new Book type should require a capability profile, not modifications throughout the workflow engine.

Commercial feature access remains the responsibility of Monetization.

### PART XXXIX — FINANCIAL WORKFLOWS

### 49\. Ledger integration

```text
src/financial/
├── mod.rs
├── financial_workflow_context.rs
│
├── accounting/
│   ├── mod.rs
│   ├── accounting_action_binding.rs
│   ├── journal_approval_binding.rs
│   ├── accounting_receipt_binding.rs
│   └── accounting_reversal_binding.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_operation_reference.rs
│   ├── ledger_commit_binding.rs
│   ├── ledger_commit_receipt.rs
│   ├── ledger_reversal_receipt.rs
│   ├── uncertain_commit.rs
│   └── ledger_reconciliation_binding.rs
│
└── controls/
    ├── mod.rs
    ├── monetary_threshold_binding.rs
    ├── financial_authorisation_binding.rs
    ├── budget_availability_binding.rs
    ├── financial_period_binding.rs
    └── financial_control_evidence.rs
```

Workflow must not independently:

* Create arbitrary debit and credit entries.

* Modify account balances.

* Calculate depreciation.

* Determine taxation.

* Process payroll calculations.

* Recognise revenue.

* Transfer users' money.

* Close financial periods without the authorised Accounting operation.

### 50\. Continuous financial processing

Transaction enteredEconomic facts captured

Required controls evaluatedSecurity, approval and applicable domain checks

Authorised accounting operationAccounting prepares the financial treatment

Ledger commitmentLedger Core confirms durable financial records

Workflow completionRequired authoritative receipts verified

Immediate financial visibilityStatements and reports reflect committed records

Vimbai users must be able to obtain financial statements at any time.

Workflow shall not introduce unnecessary month-end dependencies or mandatory human approvals for every ordinary transaction.

Transactions requiring no additional approval should proceed directly through the authorised financial workflow.

### PART XL — SECURITY

### 51\. Zero-trust workflow integration

```text
src/security/
├── mod.rs
├── security_context_binding.rs
├── authenticated_actor_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── definition_authorisation.rs
│   ├── publication_authorisation.rs
│   ├── initiation_authorisation.rs
│   ├── task_authorisation.rs
│   ├── approval_authorisation.rs
│   ├── dispatch_authorisation.rs
│   ├── compensation_authorisation.rs
│   └── cancellation_authorisation.rs
│
├── controls/
│   ├── mod.rs
│   ├── rbac_binding.rs
│   ├── abac_binding.rs
│   ├── segregation_of_duties_binding.rs
│   ├── step_up_requirement_binding.rs
│   ├── delegated_authority_binding.rs
│   └── revocation_binding.rs
│
└── protection/
    ├── mod.rs
    ├── capability_allowlist_binding.rs
    ├── secret_reference_binding.rs
    ├── payload_validation.rs
    ├── expression_sandbox_binding.rs
    ├── sensitive_data_binding.rs
    └── security_evidence.rs
```

Workflow definitions are untrusted configuration until validated and authorised.

The engine must prevent arbitrary network requests, credential disclosure, unrestricted code execution, cross-Book data access and unauthorised business actions.

Security decisions must be revalidated at execution time where applicable, not merely when the workflow was originally created.

### PART XLI — PRIVACY

### 52\. Confidential workflow information

```text
src/privacy/
├── mod.rs
├── workflow_data_classification.rs
├── participant_privacy.rs
├── task_visibility.rs
├── context_visibility.rs
├── comment_visibility.rs
├── attachment_visibility.rs
├── disclosure_binding.rs
├── data_minimisation.rs
├── redaction_binding.rs
├── retention_binding.rs
├── legal_hold_binding.rs
└── privacy_evidence.rs
```

A participant should see only the information necessary to perform their authorised task.

Workflow history must not become an uncontrolled collection of personal and confidential financial information.

### PART XLII — CONCURRENCY

### 53\. Concurrent process execution

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── instance_revision_guard.rs
├── task_claim_guard.rs
├── task_completion_guard.rs
├── token_consumption_guard.rs
├── branch_completion_guard.rs
├── join_activation_guard.rs
├── approval_recording_guard.rs
├── dispatch_identity_guard.rs
├── compensation_identity_guard.rs
├── cancellation_guard.rs
├── migration_guard.rs
├── fencing_binding.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

| Concurrent operation                  | Required guarantee                    |
| ------------------------------------- | ------------------------------------- |
| Two users claim one exclusive task    | Only one authoritative claim          |
| Same task completed twice             | No duplicate transition               |
| Two parallel branches finish together | Join activates once                   |
| Two workers dispatch the same action  | No duplicate logical business effect  |
| Workflow suspended during execution   | Defined in-flight outcome             |
| Definition revised during execution   | Existing instance remains pinned      |
| Compensation initiated twice          | Idempotent compensation               |
| Approval revoked during dispatch      | Applicable security policy enforced   |
| Offline participants disagree         | Explicit authoritative reconciliation |

Workflow shall consume database concurrency and Runtime fencing capabilities rather than implement independent locking infrastructure.

### PART XLIII — DURABLE COORDINATION

### 54\. Atomic transitions and dispatch

```text
src/durability/
├── mod.rs
├── durable_transition.rs
├── transition_commit_binding.rs
├── dispatch_intent.rs
├── outbox_binding.rs
├── inbox_binding.rs
├── operation_receipt_binding.rs
├── checkpoint_binding.rs
├── durable_wait.rs
├── replay_binding.rs
├── projection_rebuild.rs
└── durability_verification.rs
```

A durable workflow transition should atomically record its state change and any required dispatch intent where the persistence boundary permits.

External dispatch happens through the authorised execution infrastructure.

If a crash occurs after an external action commits but before Workflow receives its result, the operation must be reconciled using its stable operation identity.

The target is effectively-once logical business effects, not an unsupported claim that every distributed message is delivered exactly once.

### PART XLIV — OFFLINE-FIRST WORKFLOWS

### 55\. Local workflow execution

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_definition_registry.rs
├── local_instance.rs
├── local_task_execution.rs
├── local_action_binding.rs
├── cached_authority_binding.rs
├── offline_approval.rs
├── provisional_transition.rs
├── deferred_external_action.rs
├── offline_deadline_binding.rs
├── synchronisation_binding.rs
├── conflict_detection.rs
├── offline_reconciliation.rs
└── offline_verification.rs
```

| Operation                                    | Offline capability                            |
| -------------------------------------------- | --------------------------------------------- |
| Create local workflow definitions            | Supported                                     |
| Start authorised local workflows             | Supported                                     |
| Complete local human tasks                   | Supported                                     |
| Execute available local domain actions       | Supported                                     |
| Record local approvals                       | Subject to valid offline authority            |
| View workflow history                        | Supported                                     |
| Execute remote service actions               | Deferred                                      |
| Obtain external authority confirmation       | Requires connectivity or imported evidence    |
| Resolve globally conflicting exclusive tasks | Requires applicable authority or coordination |

Offline workflow execution must not manufacture external confirmations.

Local approvals and process transitions may be provisional when authoritative coordination is unavailable.

### PART XLV — DISTRIBUTED WORKFLOWS

### 56\. Multi-node process coordination

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
├── instance_authority.rs
├── execution_partition.rs
├── participant_partition.rs
│
├── coordination/
│   ├── mod.rs
│   ├── ownership_binding.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   ├── remote_dispatch_binding.rs
│   ├── remote_receipt_binding.rs
│   └── authority_transfer.rs
│
├── partitions/
│   ├── mod.rs
│   ├── partition_context.rs
│   ├── permitted_local_progress.rs
│   ├── blocked_transition.rs
│   ├── conflicting_transition.rs
│   └── partition_reconciliation.rs
│
└── consistency/
    ├── mod.rs
    ├── instance_consistency.rs
    ├── distributed_task_consistency.rs
    ├── distributed_join_consistency.rs
    ├── distributed_receipt_consistency.rs
    └── consistency_verification.rs
```

Distributed execution must support multiple machines without allowing competing workers to advance the same exclusive process transition incorrectly.

Networking, consensus, worker placement and distributed scheduling remain infrastructure responsibilities.

### PART XLVI — FEDERATION

### 57\. Independent organisations

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── federated_process.rs
├── federated_participant.rs
├── organisation_authority.rs
│
├── agreements/
│   ├── mod.rs
│   ├── participation_agreement.rs
│   ├── capability_agreement.rs
│   ├── disclosure_agreement.rs
│   └── trust_binding.rs
│
├── exchange/
│   ├── mod.rs
│   ├── process_request.rs
│   ├── participant_request.rs
│   ├── participant_response.rs
│   ├── federated_receipt.rs
│   └── evidence_exchange.rs
│
└── reconciliation/
    ├── mod.rs
    ├── conflicting_outcome.rs
    ├── incomplete_participation.rs
    ├── federated_dispute.rs
    └── federated_reconciliation.rs
```

A supplier, customer, government agency and company may participate in a shared business process while retaining their own independent Vimbai installations.

No central Vimbai database shall be mandatory for such coordination.

Each organisation must disclose only authorised process information.

### PART XLVII — RESILIENCE AND RECOVERY

### 58\. Failure recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
│
├── interrupted/
│   ├── mod.rs
│   ├── interrupted_instance.rs
│   ├── interrupted_task.rs
│   ├── interrupted_transition.rs
│   ├── interrupted_dispatch.rs
│   ├── interrupted_compensation.rs
│   └── interrupted_migration.rs
│
├── reconciliation/
│   ├── mod.rs
│   ├── missing_receipt.rs
│   ├── uncertain_action.rs
│   ├── orphaned_task.rs
│   ├── orphaned_token.rs
│   ├── inconsistent_join.rs
│   ├── incomplete_subprocess.rs
│   └── recovery_reconciliation.rs
│
└── verification/
    ├── mod.rs
    ├── recovery_validation.rs
    ├── state_reconstruction.rs
    ├── receipt_verification.rs
    └── recovery_receipt.rs
```

| Failure                             | Required behaviour                      |
| ----------------------------------- | --------------------------------------- |
| Power loss                          | Recover durable process state           |
| Worker crash                        | Resume or reconcile unfinished work     |
| Database outage                     | No false successful transition          |
| External service outage             | Wait, retry or escalate                 |
| Lost execution response             | Reconcile before repeating              |
| Duplicate event                     | Deduplicate                             |
| Missing workflow definition version | Block and recover                       |
| Invalid workflow graph              | Prevent activation                      |
| Failed compensation                 | Preserve residual effects               |
| Organisation failure                | Isolate affected organisation           |
| Resource exhaustion                 | Apply controlled backpressure           |
| Network partition                   | Preserve authoritative state boundaries |

### PART XLVIII — SIMULATION

### 59\. Safe workflow testing

```text
src/simulation/
├── mod.rs
├── simulation_request.rs
├── simulation_context.rs
├── simulation_instance.rs
├── simulated_participant.rs
├── simulated_action.rs
├── simulated_event.rs
├── simulated_clock_binding.rs
├── failure_scenario.rs
├── route_simulation.rs
├── compensation_simulation.rs
├── simulation_trace.rs
└── simulation_report.rs
```

The existing orchestration behaviour belongs conceptually within this simulation subsystem.

Simulation must be explicitly labelled and isolated from authoritative execution.

A simulated workflow shall never:

* Post real financial transactions.

* Submit real tax returns.

* Send actual payment instructions.

* Change real inventory quantities.

* Generate authoritative business completion receipts.

### PART XLIX — PROCESS ANALYTICS

### 60\. Workflow-specific operational facts

```text
src/metrics/
├── mod.rs
├── workflow_metrics.rs
├── task_duration.rs
├── waiting_duration.rs
├── execution_duration.rs
├── completion_count.rs
├── failure_count.rs
├── rejection_count.rs
├── retry_count.rs
├── compensation_count.rs
├── deadline_breach.rs
├── queue_age_binding.rs
└── metrics_provider.rs

src/process_analysis/
├── mod.rs
├── process_trace.rs
├── transition_frequency.rs
├── process_variant.rs
├── bottleneck_evidence.rs
├── rework_evidence.rs
├── process_conformance_facts.rs
├── analytics_binding.rs
└── intelligence_binding.rs
```

Workflow exposes process-specific facts.

Analytics and Intelligence own general statistical analysis, process-mining algorithms and predictive recommendations.

### PART L — QUERIES AND WORK INBOX

### 61\. Workflow query contracts

```text
src/queries/
├── mod.rs
├── definition_lookup.rs
├── instance_lookup.rs
├── task_lookup.rs
├── participant_task_query.rs
├── pending_task_query.rs
├── overdue_task_query.rs
├── failed_instance_query.rs
├── process_history_query.rs
├── correlation_query.rs
├── organisation_query.rs
├── book_query.rs
├── pagination_binding.rs
└── authorised_projection.rs

src/views/
├── mod.rs
├── workflow_summary.rs
├── instance_progress.rs
├── task_inbox.rs
├── approval_inbox.rs
├── process_timeline.rs
├── active_branch_view.rs
├── blocked_process_view.rs
├── exception_view.rs
├── compensation_view.rs
└── reporting_provider.rs
```

### 62\. Illustrative Vimbai Workflow interface

### Workflows

Active

### 24

Awaiting you

### 5

Overdue

### 2

Your work inbox

Purchase requisition

Procurement · Approval required

Journal review

Accounting · Review required

New supplier onboarding

Identity · Verification pending

Tax return preparation

Taxation · Awaiting documents

Illustrative interface using authorised workflow projections.

The UI should expose relevant workflows within the current Book, avoiding overwhelming users with unrelated organisational processes.

### PART LI — WORKFLOW DESIGNER

### 63\. Visual and declarative authoring contracts

```text
src/designer/
├── mod.rs
├── designer_definition.rs
├── designer_capability_catalogue.rs
├── node_catalogue.rs
├── transition_configuration.rs
├── participant_configuration.rs
├── condition_configuration.rs
├── form_configuration.rs
├── validation_feedback.rs
├── definition_preview.rs
├── publication_request.rs
└── designer_projection.rs
```

The crate supplies semantic authoring contracts. The graphical editor belongs to the frontend.

An illustrative workflow designer:

Purchase approval

Draft definition

Human task

Service task

Decision

Parallel

Timer

Subprocess

Conceptual visual editor. Definitions must pass graph, capability and security validation before publication.

### PART LII — NOTIFICATION INTEGRATION

### 64\. Process communication requirements

```text
src/notifications/
├── mod.rs
├── notification_requirement.rs
├── task_assignment_notice.rs
├── approval_request_notice.rs
├── deadline_notice.rs
├── escalation_notice.rs
├── process_completion_notice.rs
├── process_failure_notice.rs
├── compensation_notice.rs
├── recipient_binding.rs
├── template_reference.rs
└── notification_provider_binding.rs
```

Workflow determines why a notification is required.

The existing `platform/notifications/` crate owns recipient inboxes, templates, preferences and applicable delivery integration.

### PART LIII — DOMAIN EVENTS

### 65\. Workflow event contracts

```text
src/events/
├── mod.rs
├── workflow_event.rs
├── definition_created.rs
├── definition_published.rs
├── definition_retired.rs
├── instance_started.rs
├── instance_suspended.rs
├── instance_resumed.rs
├── task_created.rs
├── task_assigned.rs
├── task_claimed.rs
├── task_completed.rs
├── task_rejected.rs
├── approval_recorded.rs
├── transition_applied.rs
├── action_dispatched.rs
├── action_confirmed.rs
├── action_failed.rs
├── retry_requested.rs
├── deadline_breached.rs
├── escalation_requested.rs
├── compensation_started.rs
├── compensation_confirmed.rs
├── instance_completed.rs
├── instance_failed.rs
├── instance_cancelled.rs
└── publication_binding.rs
```

Events must describe genuine transitions.

`action_dispatched` and `action_confirmed` must remain separate events.

### PART LIV — AUDIT EVIDENCE

### 66\. Independently verifiable workflow history

```text
src/evidence/
├── mod.rs
├── workflow_evidence.rs
├── definition_evidence.rs
├── participant_evidence.rs
├── assignment_evidence.rs
├── authorisation_evidence.rs
├── approval_evidence.rs
├── decision_evidence.rs
├── transition_evidence.rs
├── execution_evidence.rs
├── compensation_evidence.rs
├── cancellation_evidence.rs
├── migration_evidence.rs
└── evidence_manifest.rs

src/verification/
├── mod.rs
├── verification_context.rs
├── definition_version_verification.rs
├── transition_reproduction.rs
├── process_trace_verification.rs
├── task_receipt_verification.rs
├── action_receipt_verification.rs
├── approval_verification.rs
├── compensation_verification.rs
├── ledger_receipt_verification.rs
└── verification_receipt.rs
```

Workflow owns evidence of its own operations.

Audit owns independent assurance. Security owns cryptographic primitives and evidence-integrity infrastructure.

Historical workflow execution must remain traceable without requiring permanent retention of unnecessary sensitive payloads.

### PART LV — RESOURCE MANAGEMENT

### 67\. Scalability contracts

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── instance_execution_workload.rs
├── task_processing_workload.rs
├── batch_initiation_workload.rs
├── parallel_execution_workload.rs
├── reconciliation_workload.rs
├── compensation_workload.rs
├── migration_workload.rs
├── simulation_workload.rs
├── streaming_contract.rs
├── cancellation_contract.rs
├── checkpoint_contract.rs
├── resource_requirements.rs
└── runtime_binding.rs
```

Workflow must scale from a single offline mobile device to distributed organisations operating millions of active processes.

Personal deviceLocal workflows with limited memory and electricity

Household and communityShared responsibilities and collective approvals

Small businessPurchasing, expenses and routine business processes

EnterpriseConcurrent departmental and organisational workflows

GovernmentComplex statutory and public administration processes

Federated global infrastructureIndependent organisations coordinating across jurisdictions

No arbitrary hardcoded population limit shall determine correctness.

However, configurable resource budgets, queue capacities, execution limits, deadlines and backpressure are necessary to prevent resource exhaustion.

The existing 500- and 1,000-record list restrictions must be replaced with complete indexed pagination.

### PART LVI — WORKFLOW POLICIES

### 68\. Versioned configuration

```text
src/policies/
├── mod.rs
├── workflow_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── execution/
│   ├── mod.rs
│   ├── execution_policy.rs
│   ├── retry_policy.rs
│   ├── timeout_policy.rs
│   ├── cancellation_policy.rs
│   └── compensation_policy.rs
│
├── participation/
│   ├── mod.rs
│   ├── assignment_policy.rs
│   ├── approval_policy.rs
│   ├── delegation_policy.rs
│   └── escalation_policy.rs
│
└── governance/
    ├── mod.rs
    ├── publication_policy.rs
    ├── adaptation_policy.rs
    ├── migration_policy.rs
    ├── retention_policy_binding.rs
    └── security_policy_binding.rs
```

Workflow policies shall govern process behaviour without duplicating Security or Access Control policies.

### PART LVII — GOVERNANCE

### 69\. Workflow governance

```text
src/governance/
├── mod.rs
├── governance_context.rs
├── definition_ownership.rs
├── definition_stewardship.rs
├── change_request.rs
├── change_impact.rs
├── independent_review_binding.rs
├── publication_approval.rs
├── emergency_change.rs
├── definition_revocation.rs
├── governance_history.rs
└── governance_evidence.rs
```

A participant must not be able to modify an approval workflow to approve their own otherwise prohibited transaction.

Material process changes require applicable organisational governance and security authorisation.

### PART LVIII — INTEROPERABILITY

### 70\. Standards and external process definitions

```text
src/interoperability/
├── mod.rs
├── interchange_context.rs
├── interchange_manifest.rs
│
├── bpmn/
│   ├── mod.rs
│   ├── bpmn_import_binding.rs
│   ├── bpmn_export_binding.rs
│   ├── bpmn_mapping.rs
│   ├── supported_elements.rs
│   └── bpmn_validation.rs
│
├── dmn/
│   ├── mod.rs
│   ├── decision_import_binding.rs
│   ├── decision_export_binding.rs
│   └── decision_mapping.rs
│
├── cmmn/
│   ├── mod.rs
│   ├── case_import_binding.rs
│   ├── case_export_binding.rs
│   └── case_mapping.rs
│
└── external/
    ├── mod.rs
    ├── external_process_reference.rs
    ├── external_capability_mapping.rs
    ├── external_state_mapping.rs
    └── interoperability_validation.rs
```

| Standard    | Intended application                     |
| ----------- | ---------------------------------------- |
| BPMN 2.0    | Business process modelling               |
| DMN         | Decision modelling                       |
| CMMN        | Adaptive case management                 |
| Wf-XML      | Applicable workflow interoperability     |
| CloudEvents | Event interchange binding                |
| JSON Schema | Machine-readable contracts               |
| OpenAPI     | Application capability interfaces        |
| ISO 9001    | Applicable process governance evidence   |
| ISO 27001   | Applicable information security controls |

These are target interoperability frameworks. Full standards compliance must be independently verified before being claimed.

### PART LIX — IMPORT AND EXPORT

### 71\. Portable workflows

```text
src/import/
├── mod.rs
├── import_request.rs
├── definition_import.rs
├── template_import.rs
├── capability_mapping.rs
├── participant_mapping.rs
├── import_validation.rs
├── import_preview.rs
├── import_conflict.rs
└── import_receipt.rs

src/export/
├── mod.rs
├── export_request.rs
├── definition_export.rs
├── template_export.rs
├── history_export.rs
├── evidence_export.rs
├── disclosure_binding.rs
├── portable_manifest.rs
└── export_receipt.rs
```

Workflow definitions and authorised histories should be portable between compatible Vimbai installations.

Encryption, whole-Book packaging and encrypted Book collections belong to the Books and Security infrastructure.

Workflow shall provide its own serialisable domain records without creating another encrypted Book file format.

### PART LX — VERSION MIGRATION

### 72\. Running process migration

```text
src/version_migration/
├── mod.rs
├── migration_request.rs
├── source_definition_version.rs
├── target_definition_version.rs
├── node_mapping.rs
├── transition_mapping.rs
├── variable_mapping.rs
├── active_task_mapping.rs
├── active_token_mapping.rs
├── completed_effect_preservation.rs
├── migration_compatibility.rs
├── migration_authorisation.rs
├── migration_execution.rs
├── migration_verification.rs
└── migration_receipt.rs
```

A running workflow must never be silently switched to a newer definition.

Migration must preserve already completed business effects, active obligations, approval evidence and process history.

### PART LXI — LEGACY MIGRATION

### 73\. Existing source migration

| Existing source  | Proposed destination                                         |
| ---------------- | ------------------------------------------------------------ |
| workflow.rs      | Definitions, instances, tasks, transitions and compatibility |
| orchestration.rs | Orchestration, execution, sagas, compensation and simulation |
| lib.rs           | Stable exports and crate boundaries                          |

### 74\. Existing public function migration

| Existing function          | Target responsibility                            |
| -------------------------- | ------------------------------------------------ |
| create_definition()        | Definition creation                              |
| definitions()              | Definition queries                               |
| definition_of()            | Version-aware definition lookup                  |
| update_definition()        | New definition revision                          |
| delete_definition()        | Governed retirement or draft deletion            |
| start_instance()           | Authorised instance initiation                   |
| create_instance()          | Validated instance creation or restricted import |
| instance_of()              | Authorised instance query                        |
| update_instance()          | Controlled state transition commands             |
| delete_instance()          | Governed archival                                |
| complete_task()            | Authorised task transition                       |
| create_orchestration()     | Canonical process definition and instance        |
| orchestrations()           | Process queries                                  |
| orchestration()            | Process lookup                                   |
| run_orchestration()        | Genuine execution coordination                   |
| compensate_orchestration() | Authorised compensation                          |
| cancel_orchestration()     | Controlled cancellation                          |

### 75\. Persistent record migration

```text
src/migration/
├── mod.rs
├── legacy_definition.rs
├── legacy_definition_version.rs
├── legacy_instance.rs
├── legacy_task.rs
├── legacy_assignment.rs
├── legacy_transition.rs
├── legacy_current_step_ids.rs
├── legacy_orchestration.rs
├── legacy_service_url.rs
├── legacy_compensation_url.rs
├── legacy_retry_metadata.rs
├── legacy_simulated_completion.rs
├── legacy_simulated_compensation.rs
├── legacy_cancellation.rs
├── legacy_actor_reference.rs
├── legacy_timestamp.rs
├── legacy_context.rs
├── legacy_history_preservation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

The three existing record kinds must be migrated without losing historical information.

Particular care is required for historical orchestrations marked completed or compensated despite `requests_sent: 0`.

Such records must be classified as historical simulated outcomes unless independent evidence establishes actual execution.

Migration must not automatically rerun them.

### PART LXII — COMPATIBILITY

### 76\. Existing API preservation

```text
src/compatibility/
├── mod.rs
├── legacy_workflow_exports.rs
├── legacy_orchestration_exports.rs
├── legacy_definition_commands.rs
├── legacy_instance_commands.rs
├── legacy_task_commands.rs
├── legacy_orchestration_commands.rs
├── legacy_responses.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

Existing consumers must be reconciled before removing public functions.

Compatibility must preserve legitimate historical contracts without retaining insecure or misleading behaviour as authoritative production functionality.

### PART LXIII — MACHINE-READABLE CONTRACTS

### 77\. Contract directory

```text
workflow/contracts/
├── workflow-definition.schema.json
├── definition-version.schema.json
├── process-graph.schema.json
├── node.schema.json
├── transition.schema.json
├── gateway.schema.json
├── process-token.schema.json
├── workflow-instance.schema.json
├── task-definition.schema.json
├── task-instance.schema.json
├── participant.schema.json
├── assignment.schema.json
├── approval-request.schema.json
├── approval-decision.schema.json
├── delegation-reference.schema.json
├── decision-table.schema.json
├── workflow-context.schema.json
├── variable.schema.json
├── form.schema.json
├── capability-reference.schema.json
├── action-request.schema.json
├── action-outcome.schema.json
├── execution-receipt.schema.json
├── execution-attempt.schema.json
├── saga-definition.schema.json
├── compensation-request.schema.json
├── compensation-receipt.schema.json
├── subprocess.schema.json
├── trigger.schema.json
├── workflow-signal.schema.json
├── timer-requirement.schema.json
├── escalation.schema.json
├── retry-policy.schema.json
├── workflow-exception.schema.json
├── cancellation-request.schema.json
├── case-definition.schema.json
├── case-instance.schema.json
├── milestone.schema.json
├── workflow-template.schema.json
├── workflow-profile.schema.json
├── workflow-policy.schema.json
├── workflow-event.schema.json
├── workflow-evidence.schema.json
├── migration-request.schema.json
└── operation-outcome.schema.json
```

Every machine-readable contract shall establish versioning, ownership, scope, validation, invariants, authorisation requirements, compatibility and failure semantics.

### PART LXIV — DECLARATIVE WORKFLOW EXAMPLE

### 78\. Illustrative purchase approval definition

The following is a proposed workflow representation, not the existing repository schema.

```json
{
  "schema_version": "1",
  "definition_id": "purchase-approval",
  "definition_version": "1",
  "name": "Purchase Approval",
  "entry_point": "submit-request",
  "nodes": [
    {
      "id": "submit-request",
      "type": "human_task",
      "assignment": {
        "type": "initiator"
      },
      "next": "manager-review"
    },
    {
      "id": "manager-review",
      "type": "approval_task",
      "assignment": {
        "type": "role_reference",
        "reference": "purchase-approver"
      },
      "routes": {
        "approved": "budget-verification",
        "rejected": "request-revision"
      }
    },
    {
      "id": "budget-verification",
      "type": "service_task",
      "capability": {
        "reference": "budgeting.availability.verify",
        "contract_version": "1"
      },
      "routes": {
        "succeeded": "create-purchase-order",
        "rejected": "request-revision",
        "indeterminate": "manual-review"
      }
    },
    {
      "id": "create-purchase-order",
      "type": "service_task",
      "capability": {
        "reference": "procurement.order.create",
        "contract_version": "1"
      },
      "routes": {
        "succeeded": "completed",
        "failed": "manual-review",
        "indeterminate": "manual-review"
      }
    },
    {
      "id": "request-revision",
      "type": "human_task",
      "assignment": {
        "type": "initiator"
      },
      "next": "manager-review"
    },
    {
      "id": "manual-review",
      "type": "human_task",
      "assignment": {
        "type": "role_reference",
        "reference": "process-reviewer"
      },
      "routes": {
        "retry_authorised": "budget-verification",
        "cancel": "cancelled"
      }
    },
    {
      "id": "completed",
      "type": "end",
      "outcome": "completed"
    },
    {
      "id": "cancelled",
      "type": "end",
      "outcome": "cancelled"
    }
  ]
}
```

The capability identifiers and role references must be resolved against actual authorised registries before activation.

A production definition must also declare input schemas, required evidence, retry and reconciliation policies, security requirements and execution budgets. An uncertain purchase-order result must be reconciled before any retry can repeat the order-creation operation.

### PART LXV — TESTING

### 79\. Comprehensive test structure

```text
workflow/tests/
├── conformance/
├── integration/
├── definitions/
├── graph/
├── nodes/
├── transitions/
├── gateways/
├── instances/
├── state/
├── tokens/
├── tasks/
├── participants/
├── assignments/
├── approvals/
├── delegation/
├── decisions/
├── context/
├── forms/
├── capabilities/
├── execution/
├── orchestration/
├── sagas/
├── compensation/
├── subprocesses/
├── triggers/
├── signals/
├── messages/
├── time/
├── escalations/
├── retries/
├── exceptions/
├── cancellation/
├── suspension/
├── cases/
├── adaptation/
├── intelligence/
├── templates/
├── financial/
├── security/
├── privacy/
├── concurrency/
├── durability/
├── offline/
├── distributed/
├── federation/
├── recovery/
├── simulation/
├── metrics/
├── queries/
├── events/
├── evidence/
├── verification/
├── workloads/
├── governance/
├── interoperability/
├── import/
├── export/
├── version_migration/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fault_injection/
└── scale/
```

### 80\. Benchmarks

```text
workflow/benches/
├── graph_compilation.rs
├── definition_validation.rs
├── instance_creation.rs
├── transition_execution.rs
├── task_claim.rs
├── task_completion.rs
├── parallel_branch_execution.rs
├── parallel_join.rs
├── approval_evaluation.rs
├── decision_evaluation.rs
├── event_correlation.rs
├── durable_dispatch.rs
├── concurrent_instances.rs
├── compensation_execution.rs
├── workflow_history_query.rs
├── instance_reconstruction.rs
├── distributed_coordination.rs
└── workflow_migration.rs
```

### 81\. Mandatory acceptance criteria

| Scenario                                | Required result                     |
| --------------------------------------- | ----------------------------------- |
| Invalid transition target               | Definition rejected                 |
| Duplicate node identifier               | Definition rejected                 |
| Unreachable mandatory node              | Validation failure                  |
| Missing entry point                     | Definition rejected                 |
| Uncontrolled recursive process          | Rejected or resource-controlled     |
| Inactive definition                     | New initiation prevented            |
| Definition updated during execution     | Original version preserved          |
| Unauthorised task completion            | Prevented                           |
| Caller impersonates another participant | Prevented                           |
| Rejection without a valid route         | Explicit rejection outcome          |
| Duplicate task completion               | No duplicate transition             |
| Concurrent parallel join                | Single authoritative activation     |
| Unregistered service capability         | Dispatch prevented                  |
| Untrusted service URL                   | No arbitrary execution              |
| Service returns invalid receipt         | Completion prevented                |
| Service commits before response is lost | Reconcile without duplicate effect  |
| Workflow crashes after dispatch intent  | Recover pending dispatch            |
| Compensation fails                      | Residual effects preserved          |
| Irreversible action                     | No fabricated rollback              |
| Completed process cancelled             | Original completion preserved       |
| Offline conflicting approval            | Authoritative reconciliation        |
| Cross-Book access                       | Prevented                           |
| Revoked permission                      | Applicable execution blocked        |
| More than 1,000 definitions             | No silent truncation                |
| Simulated execution                     | No real business effects            |
| Historical simulated completion         | Not represented as actual execution |
| Ledger posting failure                  | No false financial completion       |
| Unsafe Rust                             | Prohibited                          |

### PART LXVI — FUNDAMENTAL GUARANTEES

### 82\. Engineering characteristics

| Guarantee            | Workflow interpretation                                            |
| -------------------- | ------------------------------------------------------------------ |
| Atomicity            | Related state transitions commit consistently                      |
| Consistency          | Process invariants remain valid                                    |
| Isolation            | Organisations and concurrent operations remain protected           |
| Durability           | Committed workflow state survives failure                          |
| Immutability         | Published definitions and material history remain traceable        |
| Determinism          | Identical recorded inputs and versions reproduce process decisions |
| Idempotency          | Repeated requests do not duplicate logical effects                 |
| Traceability         | Every material transition has evidence                             |
| Recoverability       | Interrupted processes resume or reconcile safely                   |
| Explainability       | Routing and approval decisions can be explained                    |
| Extensibility        | New capabilities do not require engine rewrites                    |
| Sovereignty          | Independent installations retain process authority                 |
| Confidentiality      | Process information remains protected                              |
| Resilience           | Local failures do not unnecessarily stop unrelated processes       |
| Temporal correctness | Deadlines and historical versions remain meaningful                |
| Financial integrity  | Workflow cannot bypass authoritative financial controls            |

External actions themselves may be nondeterministic. Their authoritative results must be recorded as evidence so subsequent workflow decisions can be reproduced.

### PART LXVII — DOCUMENTATION

### 83\. Documentation directory

```text
workflow/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── automation-integration.md
│   ├── application-integration.md
│   ├── runtime-integration.md
│   ├── process-graph.md
│   ├── workflow-state-machine.md
│   ├── process-token-model.md
│   ├── task-lifecycle.md
│   ├── approval-model.md
│   ├── capability-registry.md
│   ├── execution-model.md
│   ├── durable-coordination.md
│   ├── saga-coordination.md
│   ├── compensation-model.md
│   ├── financial-integration.md
│   ├── security-model.md
│   ├── offline-workflows.md
│   ├── distributed-workflows.md
│   ├── federated-workflows.md
│   └── recovery-model.md
│
├── subsystems/
├── files/
├── contracts/
├── templates/
├── profiles/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 84\. Independent per-file design requirements

Every implementation file shall have an independent design contract containing:

```text
PURPOSE
STATUS
SCOPE
RESPONSIBILITIES
NON_RESPONSIBILITIES
DEPENDENCIES
PUBLIC_CONTRACT
INPUTS
OUTPUTS
STATE_MODEL
STATE_TRANSITIONS
WORKFLOW_INVARIANTS
FINANCIAL_INVARIANTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
TEMPORAL_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
COMPENSATION_REQUIREMENTS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

Empty modules, fabricated receipts and simulated business effects shall not satisfy implementation acceptance.

### PART LXVIII — CONSOLIDATED TARGET STRUCTURE

### 85\. Complete proposed Workflow crate

```text
rust/crates/domains/workflow/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── WORKFLOW-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── definitions/
├── templates/
├── profiles/
├── policies/
├── capabilities/
├── fixtures/
├── locales/
├── docs/
│
├── src/
│   ├── lib.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── model/
│   ├── contracts/
│   ├── definitions/
│   ├── graph/
│   ├── nodes/
│   ├── transitions/
│   ├── gateways/
│   ├── instances/
│   ├── state/
│   ├── tokens/
│   ├── tasks/
│   ├── participants/
│   ├── assignments/
│   ├── approvals/
│   ├── delegation/
│   ├── decisions/
│   ├── context/
│   ├── forms/
│   ├── capabilities/
│   ├── execution/
│   ├── orchestration/
│   ├── sagas/
│   ├── compensation/
│   ├── subprocesses/
│   ├── triggers/
│   ├── signals/
│   ├── messages/
│   ├── time/
│   ├── escalations/
│   ├── retries/
│   ├── exceptions/
│   ├── cancellation/
│   ├── suspension/
│   ├── cases/
│   ├── adaptation/
│   ├── intelligence/
│   ├── templates/
│   ├── financial/
│   ├── security/
│   ├── privacy/
│   ├── concurrency/
│   ├── durability/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── recovery/
│   ├── simulation/
│   ├── metrics/
│   ├── process_analysis/
│   ├── queries/
│   ├── views/
│   ├── designer/
│   ├── notifications/
│   ├── events/
│   ├── evidence/
│   ├── verification/
│   ├── workloads/
│   ├── policies/
│   ├── governance/
│   ├── interoperability/
│   ├── import/
│   ├── export/
│   ├── version_migration/
│   ├── migration/
│   └── compatibility/
│
├── tests/
├── benches/
└── examples/
```

These directories describe logical responsibilities. Shared canonical types and transition semantics must not be independently reimplemented in every subsystem.

### PART LXIX — IMPLEMENTATION ROADMAP

### 86\. Dependency-first development

* Repository reconciliation — Complete inspection of Workflow, Automation, Automation Hands, API consumers, persistence contracts and repository governance.

* Unify existing engines — Establish one canonical process model for human workflows and distributed orchestration.

* Correct historical defects — Remove arbitrary state changes, unsafe rejection routing and misleading execution statuses.

* Canonical contracts — Introduce typed definitions, instances, tasks, actions and receipts.

* Graph and state engine — Implement validated routing, tokens, gateways and lifecycle invariants.

* Definition versioning — Pin instances to immutable published versions.

* Human tasks and approvals — Integrate authoritative identity, assignment and permission verification.

* Shared action catalogue — Reconcile existing Automation Hands with trusted application capabilities.

* Actual execution — Replace simulated production execution with genuine authorised operations.

* Durability and concurrency — Implement atomic transitions, durable dispatch intents and idempotent completion.

* Saga and compensation — Coordinate long-running processes and actual compensating operations.

* Events and timers — Integrate existing platform Events, Automation and Runtime responsibilities.

* Financial workflows — Verify end-to-end Accounting and Ledger Core integration.

* Offline and distributed execution — Establish authority, synchronisation and conflict guarantees.

* Templates and authoring — Introduce reusable process definitions and visual designer contracts.

* Federation and interoperability — Enable independent organisations and portable definitions.

* Migration and compatibility — Preserve historical records and existing consumers.

* Production assurance — Complete independent file contracts, conformance tests, benchmarks and D4 readiness assessment.

### PART LXX — ULTIMATE CAPABILITIES

### 87\. Target Workflow capabilities

Universal business workflows

Human workflows

Service orchestration

Declarative definitions

Immutable versions

Process graphs

State machines

Conditional routing

Parallel execution

Fork and join

Process tokens

Human tasks

Service tasks

Dynamic assignments

Role-based assignments

Sequential approvals

Parallel approvals

Quorum approvals

Weighted approvals

Delegation

Decision tables

Business forms

Trusted capabilities

Actual execution

Durable execution

Saga coordination

Real compensation

Nested subprocesses

Event-driven workflows

Automation integration

Business deadlines

Escalations

Durable retries

Exception handling

Cancellation

Suspension

Adaptive case management

Intelligent recommendations

Reusable templates

Every Book type

Financial workflows

Ledger receipt verification

Zero-trust integration

Confidentiality

Concurrent execution

Idempotency

Offline-first

Distributed execution

Federation

Self-hosting

Sovereignty

Failure recovery

Process simulation

Process analytics

Workflow inbox

Visual designer contracts

Independent verification

BPMN interoperability

Portable definitions

Version migration

Resource adaptation

Safe Rust

These are target capabilities, not claims about existing implementation.

### PART LXXI — FINAL ARCHITECTURAL POSITION

### 88\. Workflow within Vimbai

AutomationWhen work begins automatically

IntelligenceRecommendations and reasoning

### Workflow

How business processes progress

Application action handlers

Perform authorised domain operations

Accounting

Taxation

Assets

Inventory

Payroll

Other domains

Ledger CoreAuthoritative committed financial truth

Cross-cutting infrastructure

Runtime

Security

Access Control

Database

Events

Offline Sync

### 89\. Definitive ownership

| Question                                    | Authoritative owner                           |
| ------------------------------------------- | --------------------------------------------- |
| When should automated work begin?           | Automation                                    |
| Which process step follows?                 | Workflow                                      |
| Who is assigned the task?                   | Workflow                                      |
| Is the participant authorised?              | Security and Access Control                   |
| Has the required approval process finished? | Workflow with authoritative approval evidence |
| Which worker executes the operation?        | Runtime                                       |
| What business operation is performed?       | Application and relevant domain               |
| How is a transaction accounted for?         | Accounting                                    |
| Was a financial transaction committed?      | Ledger Core                                   |
| How are financial entries reversed?         | Ledger Core through authorised services       |
| Which compensation is required?             | Workflow coordinates the relevant domain      |
| How are events delivered?                   | Events                                        |
| How are participants notified?              | Notifications                                 |
| How are records synchronised?               | Offline Sync                                  |
| Who independently verifies the process?     | Audit                                         |

### PART LXXII — FINAL REPOSITORY ASSESSMENT

### 90\. Verification status

| Requirement                                | Status                                                              |
| ------------------------------------------ | ------------------------------------------------------------------- |
| Existing Workflow directory                | Verified                                                            |
| Existing package manifest                  | Inspected                                                           |
| Existing lib.rs                            | Inspected                                                           |
| Existing orchestration.rs                  | Fully inspected                                                     |
| Existing workflow.rs                       | Production functions inspected; remaining tests partially inspected |
| Existing Automation public interface       | Inspected                                                           |
| Existing Automation Hands                  | Partially inspected                                                 |
| Existing Events public interface           | Inspected                                                           |
| Existing Notifications public interface    | Inspected                                                           |
| Simulated orchestration                    | Confirmed                                                           |
| Simulated compensation                     | Confirmed                                                           |
| Existing cross-crate execution overlap     | Identified                                                          |
| Comprehensive target architecture          | Specified                                                           |
| Complete cross-crate design reconciliation | Outstanding                                                         |
| Independent per-file contracts             | Outstanding                                                         |
| Implementation                             | Not performed                                                       |
| Compilation and testing                    | Not performed                                                       |
| D4 readiness freeze                        | Outstanding                                                         |

### 91\. Final recommendation

Retain and strengthen the existing `vimbai_service_workflow` crate.

The most important architectural change is to unify the existing human workflow implementation and distributed orchestration implementation into one durable, versioned, capability-driven business process engine.

The existing Automation Hands implementation provides a useful foundation for genuine business action execution. It should be reconciled into shared application execution contracts rather than duplicated within Workflow.

I inspected the actual repository at commit `09aa27e603fde01f3b5aaa535387659d6826ce2e`. Retrieval limits prevented inspection of the final portion of `workflow.rs`, principally its remaining tests. I also have not exhaustively inspected the neighbouring design documents, API consumers, database transaction contracts or repository-wide governance instructions.

Therefore, this document specifies the comprehensive target architecture, but it is not yet a frozen D4 implementation specification. No repository files have been modified or tests executed.

The ultimate objective is that Vimbai Workflow becomes the universal business process coordination layer of Vimbai — capable of coordinating anything from a household purchase approval to a multinational, multi-organisation financial process — without duplicating Automation, Runtime, Security, Accounting or Ledger Core.

Workflow coordinates the work. The authoritative domains perform the work. Ledger Core preserves financial truth.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 059 implementation handoff reconciliation.** Approval applies to an exact evidence snapshot; neither approval nor task completion proves handover. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** An approval is an immutable fact scoped to action, exact revision and amount; only the responsible owner can admit the effect. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Tie approvals and disputed-source reassignments to exact document versions, original source and capacity. Elapsed time or provider reversal does not implicitly authorize reallocating. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Authorize partial fulfillment, expiry, amendments and cancellation as exact scoped actions. No cancellation of a committed issue through hold release. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Bind dispatch, exceptional reroute and reverse custody to exact intent, expected revision and independent authorization. Cancellation affects undispatched reserves, not earlier qualified movements. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Require independent recount and approval where the versioned count profile specifies it; bind adjustment approval to exact current scope and revision. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Bind purchase authorization and exception disposition to exact source digest and revision. An amendment is not approval to reprice historical receipts. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Bind approvals to exact Book, source generation, target device binding and artifact/delta scope. Cancellation after durable fencing does not revive the predecessor. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Bind month signoff or allowed review-with-exceptions to the exact scope, source vector and exception digest. A later revision cannot borrow signoff. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Bind approvals to the frozen close digest, exact action and current reviewer scope. A changed count/cut requires separate qualification; work assignment, acknowledgment and cancellation are distinct from owner outcomes. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns workflow definitions, review and compensation.

# Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

# Invariants

Observed pinned source `rust/crates/domains/workflow/src/lib.rs:12` (`mod orchestration;`): Workflow crate root has a distinct named orchestration source boundary.

Revision 72 source evidence: Pinned source rust/crates/domains/workflow/WORKFLOW-DESIGN.md (blob e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3): The master distinguishes durable local state, external action ownership and simulated orchestration; Workflow already has compiled legacy and protected journal components.

Required behavior: Qualify protected transitions independently of legacy simulated summaries. Preserve immutable source revisions across run, compensation and recovery.

Revision 40 source observation at 2187ba166dcc (blob e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3): Workflow exposes compatibility instance progression and record-only orchestration.
Proposed protected behavior: Keep declared intent and independently completed effect distinct. Apply explicit policy for absent rejection routes and compensate only confirmed effects.

Reconciliation rule: Master design preserves existing orchestration descriptors separately from proposed owner-local workflow modules; a workflow record cannot establish externally verified business effects.

# Integration

```text
authorized scheduled execution and event delivery
   ↓
scoped execution, evidence and delivery
   ↓
authorized Book, service and domain consumers
```

# Scalability

No semantic limit is imposed on eligible scopes, occurrences or event records. Use explicit memory and work budgets.

# Determinism

Freeze effective and recorded cuts, units, source versions and stable ordering.

# Resource safety

Use bounded native Safe Rust concurrency and no external waits under write locks.

# Errors

Distinguish unknown effect, stale revision, conflicting operation key, incomplete evidence and refusal.

# Serialization

Versioned scoped identifiers and revisions; encode operation identity, attempt identity and proof type separately. Preserve missing and unknown states without materializing protected payloads in logs.

# Testing

File-specific proposed acceptance (NotRun): Synthetic workflow record W and planned evidence adapter E coexist; inventory indicates W as source-backed, E planned and acceptance NotRun.

Proposed acceptance IDs RQ07, RQ08, RQ10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable. WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority. WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing. WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.


---

[Original pinned companion retained verbatim above.]

### Revision 72: Business execution evidence

Pinned source rust/crates/domains/workflow/WORKFLOW-DESIGN.md (blob e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3): The master distinguishes durable local state, external action ownership and simulated orchestration; Workflow already has compiled legacy and protected journal components.

Proposed: Qualify protected transitions independently of legacy simulated summaries. Preserve immutable source revisions across run, compensation and recovery.

Acceptance: WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable. WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority. WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing. WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.

### Revision 72: Qualified business transitions and recovery

Bind each instance to the immutable compiled definition and each business action to `(tenant, book, instance_id, definition_revision, occurrence_id, step_instance_id, action_version, logical_operation_id, request_digest)`. Record the exact expected instance revision and participant/token/branch relationships. Retain legacy envelope behavior, but the old orchestration route marks steps completed without calling any declared service; its `requests_sent: 0` must not feed authoritative completion projections.

Require distinct eligible approvals over the command digest, operation key, current authority revision and validity. A previously approved command cannot cover materially changed content. For protected operations return explicit Pending or OutcomeUnknown until the qualified domain owner confirms exact effect. Preserve scoped participant evidence, separate security authorization from approval counts, and publish each verified join transition once.

On transport loss after commitment, query the original owner and reconcile by original key rather than using a fresh dispatch. Only independently confirmed compensations count as reversed; retained irreversible effects and incomplete remediation stay visible. Never delete posted journal evidence to simulate a rollback. Restore requires exact active definition, branch/token and approval relationships, qualified fence and valid authority. No live business actions were undertaken in validating this design.

## Rev163: Workflow file-level implementation readiness

The pinned map contains 1,182 Rust paths. This overlay adds the remaining 1,066 colocated contracts and preserves original source and design content. [Acceptance and compatibility](WORKFLOW-ACCEPTANCE-163.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
