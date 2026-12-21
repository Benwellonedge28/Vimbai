Worked for 1m 57s

### VIMBAI — Universal Automation and Workflow Orchestration Infrastructure

### AUTOMATION-DESIGN.md

| Property                | Specification                                                          |
| ----------------------- | ---------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                                 |
| Target directory        | rust/crates/domains/automation/                                        |
| Architecture layer      | Domain                                                                 |
| Implementation language | Safe Rust                                                              |
| Target design readiness | D4                                                                     |
| Deployment              | Offline-first, self-hosted, cloud, distributed and federated           |
| Design strategy         | Expand and strengthen the existing crate                               |
| Scope                   | Rules, triggers, workflows, scheduled actions and controlled execution |

### 1\. Actual repository inspection

I accessed the actual Vimbai repository through the Repository Manager and pinned the inspection to commit:

```text
1dab628c57291b0ded14b7dccd9f222caa9bb4c5
```

[View the existing Automation crate](https://github.com/Benwellonedge28/Vimbai/tree/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/automation?utm_source=chatgpt.com).

### 1.1 Existing directory structure

The repository currently contains:

```text
rust/crates/domains/automation/
├── Cargo.toml
└── src/
    ├── automations.rs
    ├── defaults.rs
    ├── engine.rs
    ├── execution.rs
    ├── handler.rs
    ├── lib.rs
    ├── task.rs
    ├── tests.rs
    └── types.rs
```

Unlike a completely new crate, Automation already contains substantial Rust implementation.

There is no `AUTOMATION-DESIGN.md` in this directory at the inspected commit.

The architecture shall therefore expand the existing implementation rather than introduce a separate V2 Automation engine.

### 1.2 Existing Cargo package

The actual `Cargo.toml` declares:

```toml
[package]
name = "vimbai_automation"
version = "0.1.0"
edition = "2021"
description = "Scheduler state machine for Vimbai automation tasks, safe Rust only"
license = "MIT"

[dependencies]
indexmap = "2.7.1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
```

The existing package name `vimbai_automation` shall be preserved.

### 1.3 Existing responsibilities

| Existing file  | Verified responsibility                                      |
| -------------- | ------------------------------------------------------------ |
| lib.rs         | Public interfaces and Safe Rust enforcement                  |
| automations.rs | Persistent Book-scoped rules, workflow execution and history |
| engine.rs      | Caller-owned scheduler state machine                         |
| defaults.rs    | Seven predefined automation tasks                            |
| execution.rs   | Task execution records and status transitions                |
| handler.rs     | Action dispatch through the StepHandler interface            |
| task.rs        | Scheduled task definitions and request parsing               |
| types.rs       | Twenty-five task types and six execution states              |
| tests.rs       | Scheduler behaviour and legacy compatibility tests           |

All nine Rust source files have been read at the pinned commit.

### 1.4 Existing automation architecture

There are currently two related execution models inside the crate.

| Model                     | Implementation                                 |
| ------------------------- | ---------------------------------------------- |
| Scheduled task engine     | Engine, TaskDefinition, TaskExecution          |
| Persistent rule execution | AutomationRule, WorkflowExecution, StepHandler |

The scheduled task engine maintains caller-owned in-memory state.

The rule execution system stores rules and execution records through `vimbai_store`, scoped to the applicable Book.

These models shall converge into one authoritative automation execution architecture while preserving necessary compatibility.

### 2\. Verified existing weaknesses

### 2.1 Scheduler engine

[Actual engine.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/automation/src/engine.rs?utm_source=chatgpt.com)

| Existing behaviour                                    | Required correction                                 |
| ----------------------------------------------------- | --------------------------------------------------- |
| Tasks and executions maintained in memory             | Durable execution state                             |
| Manual trigger creates two execution records          | One logical run with separately identified attempts |
| Pending execution stub never completes                | Governed execution lifecycle                        |
| Trigger does not check whether the task is enabled    | Mandatory activation validation                     |
| Running executions indexed by task ID                 | Independently identifiable concurrent runs          |
| Repeated trigger can replace the running record       | Atomic admission and concurrency enforcement        |
| Creating a task with an existing ID replaces it       | Explicit duplicate rejection or idempotent creation |
| Cancellation can record an empty completion timestamp | Validated temporal information                      |
| Execution history sorted using timestamp strings      | Canonical temporal ordering                         |
| Success rate includes abandoned pending stubs         | Correct execution metrics                           |
| Entire histories collected and sorted in memory       | Indexed, paginated and streaming retrieval          |

The existing scheduler is a useful state machine, but it is not yet a durable distributed scheduling engine.

### 2.2 Persistent automation rules

[Actual automations.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/automation/src/automations.rs?utm_source=chatgpt.com)

| Existing behaviour                                                 | Required correction                          |
| ------------------------------------------------------------------ | -------------------------------------------- |
| Four fixed trigger types                                           | Extensible validated trigger registry        |
| Rule condition stored but not evaluated by execute_automation      | Authoritative condition evaluation           |
| Rules enabled by default                                           | Explicit activation and applicable approval  |
| Workflow steps executed in supplied order                          | Validated dependency graph                   |
| Dependencies checked during execution                              | Validate complete workflow before activation |
| Invalid dependency entries can be silently discarded               | Strict schema validation                     |
| Duplicate step identities not rejected                             | Unique canonical step identities             |
| Side effects occur before execution record creation                | Durable execution intent before dispatch     |
| Generated run ID differs from the subsequently generated record ID | One stable run identity                      |
| Start time captured after executing steps                          | Record actual execution timing               |
| Completion time equals start time                                  | Accurate execution duration                  |
| Rule and execution retrieval limited to 500                        | Complete paginated retrieval                 |
| Toggle performs a read followed by update                          | Revision-checked atomic state transition     |
| Deletion converts any storage error into deleted: false            | Distinguish absence from operational failure |
| Handler results stored without an explicit redaction contract      | Protected result and evidence handling       |

The generated run identity discrepancy is especially important.

The current implementation can generate one ID for `walk_steps`, then generate another ID when persisting the execution record. This undermines the relationship between financial action references and their recorded workflow execution.

### 2.3 Action handler

[Actual handler.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/automation/src/handler.rs?utm_source=chatgpt.com)

The existing `StepHandler` is an important architectural foundation.

```rust
pub trait StepHandler {
    fn act(
        &self,
        request: &ActionRequest<'_>
    ) -> Result<Value, String>;
}
```

It correctly recognises that Automation must delegate financial operations to their authoritative owners.

For example, depreciation posting belongs to the applicable asset and accounting infrastructure, not Automation.

However, the current interface requires expansion.

| Existing behaviour                                      | Required correction                               |
| ------------------------------------------------------- | ------------------------------------------------- |
| Action identified by an arbitrary string                | Registered, versioned action capability           |
| Parameters represented by unrestricted JSON             | Validated action input contract                   |
| Errors represented by strings                           | Typed failure classification                      |
| Success represented by arbitrary JSON                   | Authoritative execution receipt                   |
| Reference constructed by concatenating run and step IDs | Canonical, collision-resistant operation identity |
| Missing settings become empty strings                   | Explicit missing-input handling                   |
| No explicit security context in request                 | Verified execution authority                      |
| No explicit reconciliation interface                    | Recoverable uncertain outcomes                    |

The existing `NoActions` handler correctly refuses unsupported operations. This fail-closed behaviour shall be preserved.

### 2.4 Task definitions

[Actual task.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/automation/src/task.rs?utm_source=chatgpt.com)

The current task definitions include schedules, endpoints, payloads, timeouts, retries and concurrency settings.

However:

* `run_immediately` and `max_concurrent` are documented as settings that were not used.

* Retry delay defaults to 60 seconds.

* Retry count defaults to three.

* Timeout defaults to 300 seconds.

* Concurrency defaults to one.

* Retry count conversion from `u64` to `u32` uses an unchecked cast.

* Missing names, schedules and endpoints can become empty strings.

* Schedule strings are not validated by the inspected task parser.

* Service endpoints are represented as unrestricted strings.

Configurable defaults are acceptable. Unenforced configuration and silent invalid input are not.

### 2.5 Existing default automations

[Actual defaults.rs](https://github.com/Benwellonedge28/Vimbai/blob/1dab628c57291b0ded14b7dccd9f222caa9bb4c5/rust/crates/domains/automation/src/defaults.rs?utm_source=chatgpt.com)

| Existing automation          | Existing schedule |
| ---------------------------- | ----------------- |
| Daily account reconciliation | 0 2 * * *         |
| Trial balance generation     | 0 1 * * *         |
| Fraud scan                   | 0 3 * * *         |
| Budget variance check        | 0 9 * * *         |
| Cash flow forecast update    | 0 6 * * *         |
| Dashboard refresh            | */15 * * * *      |
| Month-end close              | 0 0 28-31 * *     |

The month-end expression can trigger on multiple days between the 28th and 31st. It does not inherently identify the final day of the applicable financial period.

Furthermore, trial balances, financial statements and dashboards must not depend on these scheduled tasks to become current.

Vimbai's continuous accounting architecture requires financial information to become available following authoritative transaction processing, without waiting for scheduled period closing.

### 2.6 Existing tests

The current tests intentionally preserve several legacy behaviours, including:

* Two records for one manual execution.

* Permanently pending execution stubs.

* A successful execution producing a 50% success rate because of its abandoned stub.

* Exactly seven predefined tasks.

* Exactly twenty-five recognised task types.

These tests are useful historical compatibility evidence, but incorrect behaviours must not become permanent correctness requirements.

### 3\. Purpose of the Automation crate

Vimbai Automation shall become the authoritative domain for defining, validating, activating, scheduling, coordinating, executing, monitoring and recovering automated business workflows.

It shall allow individuals, households, communities, companies, governments and international organisations to automate applicable activities without requiring developers to rewrite the underlying financial infrastructure.

Automation shall support:

* User-defined rules and workflows.

* Scheduled and recurring operations.

* Event-driven execution.

* Conditional execution.

* Multi-stage business processes.

* Human approval workflows.

* Financial operation orchestration.

* Long-running workflows.

* Independent and parallel execution.

* Exception handling and escalation.

* Durable execution and recovery.

* Offline automation.

* Distributed and federated workflows.

* Continuous accounting integration.

* Deterministic automation without compulsory AI.

* Integration with Vimbai Intelligence.

Automation shall determine when an operation should happen, under what conditions, in what order and with whose authority. The authoritative domain shall determine how the operation is performed.

### 4\. Fundamental architectural principles

| Principle                 | Requirement                                                      |
| ------------------------- | ---------------------------------------------------------------- |
| Universal                 | Support every applicable Vimbai Book and economic sector         |
| Extensible                | New actions, triggers and workflows without rewriting the engine |
| Deterministic             | Reproduce decisions using recorded inputs and versions           |
| Durable                   | Preserve execution state across interruptions                    |
| Idempotent                | Prevent duplicate economic effects                               |
| Secure                    | Integrate with authoritative zero-trust controls                 |
| Explainable               | Explain why an automation ran or refused to run                  |
| Offline-first             | Execute supported local workflows without connectivity           |
| Sovereign                 | Operate independently of central Vimbai infrastructure           |
| Resilient                 | Isolate failures between workflows and organisations             |
| Concurrent                | Support safe parallel execution                                  |
| Resource-aware            | Adapt execution to available hardware                            |
| Historically reproducible | Preserve workflow versions and execution evidence                |
| Modular                   | Avoid duplicating other crates                                   |
| Configurable              | Avoid arbitrary hardcoded limits                                 |
| Safe                      | Enforce Safe Rust                                                |
| Human-governed            | Respect approval and professional authority requirements         |

### 5\. Automation coverage

Automation shall support an extensible catalogue of business processes.

| Automation family   | Examples                                              |
| ------------------- | ----------------------------------------------------- |
| Accounting          | Accruals, recurring journals, reconciliation          |
| Financial reporting | Statement generation and scheduled distribution       |
| Personal finance    | Bill reminders, recurring expense recording           |
| Household           | Shared expenses and contribution reminders            |
| Community           | Membership contributions and programme workflows      |
| Budgeting           | Variance monitoring and budget review requests        |
| Treasury            | Cash position monitoring and covenant reminders       |
| Investment          | Maturity monitoring and portfolio review              |
| Assets              | Depreciation and impairment review requests           |
| Liabilities         | Repayment schedules and obligation monitoring         |
| Inventory           | Reorder requests and stock reconciliation             |
| Procurement         | Requisition and purchase approval                     |
| Sales               | Invoice generation and receivable follow-up           |
| Payroll             | Payroll preparation and approval                      |
| Taxation            | Filing reminders and tax calculation requests         |
| Insurance           | Policy renewal and claims workflows                   |
| Pensions            | Contribution and benefit administration workflows     |
| Actuarial           | Scheduled model execution and assumption review       |
| Audit               | Continuous audit procedure requests                   |
| Compliance          | Requirement monitoring and reassessment               |
| Security            | Access review and incident-response requests          |
| Multimodal          | Document ingestion and OCR workflows                  |
| Intelligence        | Rule-based recommendations and investigation requests |
| Government          | Appropriation, expenditure and programme workflows    |
| Environmental       | Environmental measurement and reporting workflows     |
| Contracts           | Obligation, renewal and covenant monitoring           |
| System operations   | Backup, recovery and synchronisation requests         |
| Custom              | Organisation-defined approved workflows               |

Automation shall not become the authoritative implementation of any of these specialist activities.

### 6\. Comprehensive proposed directory structure

All structures below are proposed expansions of the verified existing crate.

### 6.1 Crate root

```text
rust/crates/domains/automation/
├── Cargo.toml
├── README.md
├── AUTOMATION-DESIGN.md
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

### 6.2 Main source structure

```text
src/
├── lib.rs
├── error.rs
├── types/
├── foundation/
├── context/
├── configuration/
├── capabilities/
├── registry/
├── automations/
├── defaults/
├── task/
├── engine/
├── workflow/
├── triggers/
├── scheduling/
├── conditions/
├── expressions/
├── rules/
├── variables/
├── parameters/
├── actions/
├── handler/
├── dependencies/
├── branching/
├── iteration/
├── parallelism/
├── execution/
├── state_machine/
├── orchestration/
├── approvals/
├── human_tasks/
├── delegation/
├── priorities/
├── queues/
├── workers/
├── leases/
├── concurrency/
├── idempotency/
├── transactions/
├── compensation/
├── retries/
├── timeouts/
├── cancellation/
├── recovery/
├── reconciliation/
├── exceptions/
├── escalation/
├── notifications/
├── templates/
├── simulation/
├── validation/
├── versioning/
├── lifecycle/
├── monitoring/
├── metrics/
├── history/
├── evidence/
├── audit_integration/
├── accounting_integration/
├── ledger_integration/
├── intelligence_integration/
├── analytics_integration/
├── reporting_integration/
├── domain_integration/
├── economic_events/
├── security_integration/
├── privacy/
├── entitlements/
├── persistence/
├── resources/
├── offline/
├── synchronisation/
├── distributed/
├── federation/
├── interoperability/
├── migration/
├── compatibility/
└── diagnostics/
```

The existing `automations.rs`, `defaults.rs`, `engine.rs`, `execution.rs`, `handler.rs`, `task.rs` and `types.rs` shall evolve into corresponding structured modules.

### 7\. Foundation and shared types

```text
src/foundation/
├── mod.rs
├── identifiers.rs
├── references.rs
├── invariants.rs
├── revision.rs
├── version.rs
├── timestamps.rs
├── duration.rs
├── result.rs
└── extensions.rs

src/types/
├── mod.rs
├── automation_id.rs
├── workflow_id.rs
├── workflow_version_id.rs
├── task_id.rs
├── trigger_id.rs
├── occurrence_id.rs
├── run_id.rs
├── step_id.rs
├── step_instance_id.rs
├── attempt_id.rs
├── action_id.rs
├── approval_id.rs
├── execution_status.rs
├── failure_class.rs
├── execution_mode.rs
├── execution_scope.rs
└── legacy.rs
```

Identifiers shall use Vimbai's canonical identity infrastructure.

The distinction between a workflow, a scheduled occurrence, a logical run, a step instance and an execution attempt is mandatory.

For example:

```text
Workflow: Monthly depreciation
    Version: 7
    Occurrence: November 2026
    Run: R-001
        Step: Calculate depreciation
            Attempt: 1
        Step: Request posting
            Attempt: 1
            Attempt: 2
```

A retry shall not automatically create a new logical financial operation.

### 8\. Automation context

```text
src/context/
├── mod.rs
├── automation_context.rs
├── book_context.rs
├── organisation_context.rs
├── execution_context.rs
├── actor_context.rs
├── authority_context.rs
├── temporal_context.rs
├── jurisdiction_context.rs
├── device_context.rs
├── resource_context.rs
├── correlation_context.rs
├── causation_context.rs
└── confidentiality_context.rs
```

Every automation operation shall establish its applicable Book, organisation, execution identity, workflow version, authority and temporal context.

A workflow created in one Book shall not automatically gain access to another Book.

### 9\. Configuration and capabilities

```text
src/configuration/
├── mod.rs
├── automation_configuration.rs
├── organisation_configuration.rs
├── book_configuration.rs
├── execution_configuration.rs
├── scheduling_configuration.rs
├── retry_configuration.rs
├── concurrency_configuration.rs
├── retention_configuration.rs
├── resource_configuration.rs
├── configuration_validation.rs
└── configuration_revision.rs

src/capabilities/
├── mod.rs
├── capability.rs
├── capability_descriptor.rs
├── capability_registry.rs
├── capability_requirements.rs
├── capability_availability.rs
├── capability_version.rs
├── capability_negotiation.rs
└── unsupported_capability.rs
```

Configuration shall be validated, versioned and scoped.

No fixed number of workflows, actions, task types, organisations or steps shall become an architectural ceiling.

Resource limits shall be configurable and enforceable.

### 10\. Automation registry

```text
src/registry/
├── mod.rs
├── automation_registry.rs
├── workflow_registry.rs
├── action_registry.rs
├── trigger_registry.rs
├── condition_registry.rs
├── template_registry.rs
├── policy_registry.rs
├── registry_snapshot.rs
├── registry_version.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── registration.rs
│   ├── activation.rs
│   ├── deprecation.rs
│   ├── retirement.rs
│   └── compatibility.rs
│
└── extensions/
    ├── mod.rs
    ├── organisation_extension.rs
    ├── book_extension.rs
    ├── industry_extension.rs
    └── custom_capability.rs
```

The existing twenty-five `TaskType` variants shall become initial registered capabilities.

Unknown or unavailable actions shall continue to be rejected.

Extensibility must not mean permitting arbitrary unauthorised execution.

### 11\. Automation definitions

The existing `automations.rs` shall be expanded.

```text
src/automations/
├── mod.rs
├── automation.rs
├── automation_definition.rs
├── automation_request.rs
├── automation_metadata.rs
├── automation_owner.rs
├── automation_scope.rs
├── automation_policy.rs
├── automation_revision.rs
├── automation_status.rs
├── automation_activation.rs
├── automation_deactivation.rs
├── automation_query.rs
├── automation_history.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_rule.rs
    ├── legacy_rule_request.rs
    ├── legacy_rule_response.rs
    └── compatibility_adapter.rs
```

An automation definition shall identify:

| Field              | Responsibility                     |
| ------------------ | ---------------------------------- |
| Identity           | Permanent automation identity      |
| Owner              | Applicable Book or organisation    |
| Version            | Immutable executable definition    |
| Trigger            | Conditions that initiate execution |
| Workflow           | Operations to coordinate           |
| Authority          | Permitted execution scope          |
| Activation status  | Whether new runs may begin         |
| Concurrency policy | Permitted simultaneous execution   |
| Retry policy       | Recovery from eligible failures    |
| Approval policy    | Required human authorisation       |
| Resource budget    | Applicable execution constraints   |
| Evidence policy    | Required execution records         |

### 12\. Task definitions

```text
src/task/
├── mod.rs
├── task_definition.rs
├── task_request.rs
├── task_type.rs
├── task_descriptor.rs
├── task_instance.rs
├── task_parameters.rs
├── task_requirements.rs
├── task_policy.rs
├── task_revision.rs
├── task_validation.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_task_definition.rs
    ├── legacy_task_request.rs
    └── compatibility_adapter.rs
```

Tasks shall represent executable units of work within an automation.

Scheduled standalone tasks shall use the same execution infrastructure as multi-step workflows.

There shall not be two independent execution engines for the same responsibility.

### 13\. Workflow architecture

```text
src/workflow/
├── mod.rs
├── workflow.rs
├── workflow_definition.rs
├── workflow_builder.rs
├── workflow_version.rs
├── workflow_graph.rs
├── workflow_node.rs
├── workflow_edge.rs
├── workflow_input.rs
├── workflow_output.rs
├── workflow_policy.rs
│
├── steps/
│   ├── mod.rs
│   ├── action_step.rs
│   ├── condition_step.rs
│   ├── approval_step.rs
│   ├── wait_step.rs
│   ├── notification_step.rs
│   ├── parallel_step.rs
│   ├── iteration_step.rs
│   ├── subworkflow_step.rs
│   └── completion_step.rs
│
├── composition/
│   ├── mod.rs
│   ├── subworkflow.rs
│   ├── reusable_workflow.rs
│   ├── workflow_reference.rs
│   ├── input_mapping.rs
│   └── output_mapping.rs
│
└── compilation/
    ├── mod.rs
    ├── workflow_compiler.rs
    ├── execution_plan.rs
    ├── graph_validation.rs
    ├── dependency_resolution.rs
    ├── capability_resolution.rs
    └── compiled_workflow.rs
```

Workflows shall support sequential execution, conditional branches, parallel steps, bounded iteration, reusable subworkflows and human approvals.

### 13.1 Illustrative workflow

Supplier invoice received

Request OCR and document extraction

Multimodal infrastructure

Validate invoice and evaluate approval requirements

Approval required

Wait for authorised reviewer

Policy permits

Proceed within delegated authority

Request authorised accounting operation

Accounting and Ledger infrastructure

Verify committed result

Record execution evidence and notify

Automation coordinates this process. It does not implement OCR, invoice accounting, ledger posting or notification delivery.

### 14\. Universal triggers

```text
src/triggers/
├── mod.rs
├── trigger.rs
├── trigger_definition.rs
├── trigger_registry.rs
├── trigger_context.rs
├── trigger_occurrence.rs
├── trigger_validation.rs
├── trigger_deduplication.rs
│
├── temporal/
│   ├── mod.rs
│   ├── scheduled_trigger.rs
│   ├── recurring_trigger.rs
│   ├── interval_trigger.rs
│   ├── deadline_trigger.rs
│   ├── calendar_trigger.rs
│   └── business_day_trigger.rs
│
├── event/
│   ├── mod.rs
│   ├── economic_event_trigger.rs
│   ├── accounting_event_trigger.rs
│   ├── operational_event_trigger.rs
│   ├── security_event_trigger.rs
│   ├── audit_event_trigger.rs
│   └── custom_event_trigger.rs
│
├── conditional/
│   ├── mod.rs
│   ├── threshold_trigger.rs
│   ├── state_change_trigger.rs
│   ├── condition_change_trigger.rs
│   ├── absence_trigger.rs
│   └── exception_trigger.rs
│
├── external/
│   ├── mod.rs
│   ├── webhook_trigger.rs
│   ├── external_event_reference.rs
│   ├── document_received_trigger.rs
│   └── integration_trigger.rs
│
└── manual/
    ├── mod.rs
    ├── manual_trigger.rs
    ├── authorised_trigger.rs
    └── trigger_request.rs
```

Examples include:

| Trigger                                  | Automation response                 |
| ---------------------------------------- | ----------------------------------- |
| Invoice becomes overdue                  | Request reminder delivery           |
| Transaction committed                    | Initiate applicable monitoring      |
| Inventory falls below approved threshold | Create replenishment request        |
| Bond approaches maturity                 | Notify responsible user             |
| Contract expires                         | Request contract review             |
| Audit finding becomes overdue            | Escalate remediation                |
| New document received                    | Request OCR processing              |
| Accounting estimate changes              | Request appropriate reassessment    |
| User manually requests execution         | Validate authority and initiate run |

### 15\. Scheduling

```text
src/scheduling/
├── mod.rs
├── schedule.rs
├── schedule_definition.rs
├── schedule_registry.rs
├── schedule_occurrence.rs
├── schedule_cursor.rs
├── due_work.rs
├── next_occurrence.rs
├── schedule_validation.rs
│
├── recurrence/
│   ├── mod.rs
│   ├── recurrence_reference.rs
│   ├── cron_compatibility.rs
│   ├── fixed_interval.rs
│   ├── calendar_recurrence.rs
│   ├── business_day_recurrence.rs
│   ├── financial_period_recurrence.rs
│   └── recurrence_exception.rs
│
├── temporal/
│   ├── mod.rs
│   ├── timezone_reference.rs
│   ├── daylight_saving_policy.rs
│   ├── calendar_reference.rs
│   ├── holiday_policy.rs
│   ├── effective_time.rs
│   └── execution_window.rs
│
├── misfires/
│   ├── mod.rs
│   ├── missed_occurrence.rs
│   ├── skip_policy.rs
│   ├── catch_up_policy.rs
│   ├── coalesce_policy.rs
│   ├── bounded_replay.rs
│   └── misfire_resolution.rs
│
└── admission/
    ├── mod.rs
    ├── occurrence_admission.rs
    ├── duplicate_occurrence.rs
    ├── schedule_claim.rs
    └── admission_receipt.rs
```

Calendar shall own date arithmetic, recurrence calculation, time zones, business days and calendar systems.

Automation shall own scheduling policy, occurrence admission and execution coordination.

A scheduled operation shall distinguish its intended due time from the actual execution time.

### 15.1 Missed execution policies

When a device is offline or a server is unavailable, the workflow shall explicitly specify the applicable recovery policy.

| Policy   | Behaviour                                                   |
| -------- | ----------------------------------------------------------- |
| Skip     | Do not execute missed occurrences                           |
| Catch up | Execute eligible missed occurrences individually            |
| Coalesce | Combine eligible occurrences into one operation             |
| Review   | Require human assessment before proceeding                  |
| Expire   | Reject occurrences outside their permitted execution window |

Coalescing shall only be permitted when the authoritative action declares that combining occurrences preserves correctness.

### 16\. Conditions and expressions

```text
src/conditions/
├── mod.rs
├── condition.rs
├── condition_definition.rs
├── condition_context.rs
├── condition_evaluation.rs
├── condition_result.rs
├── condition_explanation.rs
│
├── predicates/
│   ├── mod.rs
│   ├── equality.rs
│   ├── comparison.rs
│   ├── range.rs
│   ├── existence.rs
│   ├── membership.rs
│   ├── temporal.rs
│   ├── monetary.rs
│   └── state.rs
│
└── composition/
    ├── mod.rs
    ├── all.rs
    ├── any.rs
    ├── negation.rs
    └── conditional_group.rs

src/expressions/
├── mod.rs
├── expression.rs
├── expression_tree.rs
├── expression_parser.rs
├── expression_type.rs
├── expression_validation.rs
├── expression_evaluator.rs
├── function_reference.rs
├── evaluation_budget.rs
└── expression_error.rs
```

Automation shall support a restricted, validated expression model.

It shall not implement unrestricted script execution, arbitrary system commands or a general programming language runtime.

Condition evaluation shall distinguish:

| Result  | Meaning                          |
| ------- | -------------------------------- |
| True    | Condition established            |
| False   | Condition not satisfied          |
| Unknown | Required information unavailable |
| Invalid | Expression or input is invalid   |
| Denied  | Evaluation is not authorised     |

Missing information shall not silently become zero, false or permission to proceed.

Monetary comparisons shall use authoritative Money and applicable currency semantics.

### 17\. Rules

```text
src/rules/
├── mod.rs
├── rule.rs
├── rule_definition.rs
├── rule_set.rs
├── rule_context.rs
├── rule_priority.rs
├── rule_evaluation.rs
├── rule_result.rs
├── rule_explanation.rs
│
├── conflict/
│   ├── mod.rs
│   ├── conflicting_rule.rs
│   ├── precedence_policy.rs
│   ├── conflict_detection.rs
│   └── conflict_resolution.rs
│
└── lifecycle/
    ├── mod.rs
    ├── rule_validation.rs
    ├── rule_activation.rs
    ├── rule_revision.rs
    └── rule_retirement.rs
```

Automation rules determine workflow behaviour.

They shall not replace accounting standards, tax rules, security policies or other authoritative domain rules.

Where a business automation conflicts with an authoritative security decision, the automation must not override the security decision.

### 18\. Variables and parameters

```text
src/variables/
├── mod.rs
├── variable.rs
├── variable_definition.rs
├── variable_scope.rs
├── variable_binding.rs
├── immutable_variable.rs
├── execution_variable.rs
├── variable_resolution.rs
└── variable_validation.rs

src/parameters/
├── mod.rs
├── parameter_definition.rs
├── parameter_schema.rs
├── parameter_value.rs
├── required_parameter.rs
├── optional_parameter.rs
├── default_parameter.rs
├── secret_reference.rs
├── input_mapping.rs
├── output_mapping.rs
└── parameter_validation.rs
```

Secrets shall be represented by protected references.

Passwords, API keys, encryption keys and access tokens shall not be embedded directly in ordinary workflow definitions or execution histories.

### 19\. Action registry and dispatch

```text
src/actions/
├── mod.rs
├── action.rs
├── action_definition.rs
├── action_descriptor.rs
├── action_registry.rs
├── action_version.rs
├── action_capability.rs
├── action_input.rs
├── action_output.rs
├── action_effect.rs
├── action_requirements.rs
├── action_authority.rs
├── action_receipt.rs
│
├── classification/
│   ├── mod.rs
│   ├── read_only.rs
│   ├── calculation.rs
│   ├── state_mutation.rs
│   ├── financial_mutation.rs
│   ├── external_effect.rs
│   └── irreversible_effect.rs
│
└── dispatch/
    ├── mod.rs
    ├── action_resolution.rs
    ├── action_validation.rs
    ├── action_dispatch.rs
    ├── dispatch_intent.rs
    ├── dispatch_receipt.rs
    └── unsupported_action.rs
```

Every action shall declare its input schema, output schema, required permissions, possible effects, idempotency support, compensation capabilities and applicable resource requirements.

Arbitrary service endpoints shall be replaced by registered action references.

For example:

```text
accounting.reconciliation.request
accounting.journal.post
assets.depreciation.calculate
reporting.statement.render
audit.procedure.request
inventory.replenishment.request
multimodal.document.extract
```

These are proposed action identifiers, not verified existing repository APIs.

### 20\. Handler architecture

The existing `StepHandler` abstraction shall be retained and strengthened.

```text
src/handler/
├── mod.rs
├── step_handler.rs
├── action_request.rs
├── action_response.rs
├── handler_context.rs
├── handler_registry.rs
├── handler_capabilities.rs
├── handler_error.rs
├── operation_reference.rs
├── execution_receipt.rs
├── reconciliation_request.rs
├── reconciliation_response.rs
├── no_actions.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_step_handler.rs
    └── compatibility_adapter.rs
```

A conceptual target interface is:

```rust
pub trait ActionHandler {
    fn execute(
        &self,
        request: &ActionRequest,
    ) -> Result<ActionReceipt, ActionFailure>;

    fn reconcile(
        &self,
        request: &ReconciliationRequest,
    ) -> Result<ActionOutcome, ActionFailure>;
}
```

The final interface shall be reconciled with Vimbai's application and runtime architecture before implementation.

An action shall not be considered successfully completed merely because a handler returned an arbitrary JSON object.

Financial actions must provide an applicable authoritative operation receipt.

### 21\. Workflow dependencies

```text
src/dependencies/
├── mod.rs
├── dependency.rs
├── dependency_graph.rs
├── dependency_type.rs
├── dependency_resolution.rs
├── dependency_satisfaction.rs
├── missing_dependency.rs
├── duplicate_dependency.rs
├── cycle_detection.rs
├── topological_order.rs
├── dependency_failure.rs
└── dependency_validation.rs
```

Dependencies shall be validated before workflow activation.

Ordinary workflow dependency graphs shall be acyclic.

Explicit iteration constructs may repeat a defined body under validated termination and resource constraints.

A dependent financial action must not proceed when a required predecessor has failed or has an unresolved outcome.

### 22\. Branching, iteration and parallelism

```text
src/branching/
├── mod.rs
├── conditional_branch.rs
├── decision_branch.rs
├── switch_branch.rs
├── default_branch.rs
├── branch_selection.rs
├── branch_result.rs
└── branch_merge.rs

src/iteration/
├── mod.rs
├── iteration_definition.rs
├── collection_iteration.rs
├── cursor_iteration.rs
├── conditional_iteration.rs
├── iteration_instance.rs
├── termination_policy.rs
├── iteration_budget.rs
└── iteration_checkpoint.rs

src/parallelism/
├── mod.rs
├── parallel_group.rs
├── parallel_branch.rs
├── parallel_execution.rs
├── join_policy.rs
├── all_completed.rs
├── first_success.rs
├── quorum_policy.rs
├── branch_cancellation.rs
└── parallel_result.rs
```

Parallel execution shall only occur where dependency, security and resource constraints permit it.

Parallel financial operations must remain subject to the authoritative ledger and storage concurrency guarantees.

### 23\. Unified automation engine

```text
src/engine/
├── mod.rs
├── automation_engine.rs
├── engine_context.rs
├── engine_configuration.rs
├── engine_command.rs
├── engine_event.rs
├── engine_state.rs
├── engine_transition.rs
├── engine_decision.rs
├── engine_effect.rs
├── engine_result.rs
├── engine_error.rs
├── engine_recovery.rs
│
└── legacy/
    ├── mod.rs
    ├── legacy_engine.rs
    ├── legacy_trigger.rs
    ├── legacy_metrics.rs
    └── compatibility_adapter.rs
```

The existing caller-owned state machine approach is valuable and shall be preserved for deterministic transition evaluation.

Durable storage and runtime execution shall surround that state machine.

The engine shall not directly depend on a particular operating system, database engine, cloud provider or HTTP service.

### 24\. Execution records

```text
src/execution/
├── mod.rs
├── execution.rs
├── execution_request.rs
├── execution_plan.rs
├── execution_instance.rs
├── execution_identity.rs
├── execution_context.rs
├── execution_status.rs
├── execution_result.rs
├── execution_failure.rs
│
├── runs/
│   ├── mod.rs
│   ├── workflow_run.rs
│   ├── run_admission.rs
│   ├── run_start.rs
│   ├── run_progress.rs
│   ├── run_completion.rs
│   └── run_failure.rs
│
├── steps/
│   ├── mod.rs
│   ├── step_execution.rs
│   ├── step_instance.rs
│   ├── step_readiness.rs
│   ├── step_dispatch.rs
│   ├── step_result.rs
│   └── step_failure.rs
│
├── attempts/
│   ├── mod.rs
│   ├── execution_attempt.rs
│   ├── attempt_identity.rs
│   ├── attempt_start.rs
│   ├── attempt_receipt.rs
│   └── attempt_outcome.rs
│
└── checkpoints/
    ├── mod.rs
    ├── execution_checkpoint.rs
    ├── checkpoint_manifest.rs
    ├── checkpoint_validation.rs
    └── checkpoint_resume.rs
```

One logical run may have multiple step attempts.

The run, its attempts and its financial effects must remain distinguishable.

### 25\. Execution state machine

```text
src/state_machine/
├── mod.rs
├── execution_state.rs
├── state_transition.rs
├── transition_guard.rs
├── transition_effect.rs
├── transition_receipt.rs
├── terminal_state.rs
├── invalid_transition.rs
├── state_reconstruction.rs
└── state_validation.rs
```

### 25.1 Proposed execution states

| State                    | Meaning                                             |
| ------------------------ | --------------------------------------------------- |
| Pending                  | Execution intent durably recorded                   |
| Queued                   | Eligible for worker admission                       |
| Waiting for dependencies | Required predecessor incomplete                     |
| Waiting for approval     | Human authority required                            |
| Waiting for connectivity | Required remote capability unavailable              |
| Running                  | Execution actively progressing                      |
| Retry scheduled          | Eligible failure awaiting retry                     |
| Outcome unknown          | Effect may have occurred; reconciliation required   |
| Paused                   | Execution temporarily suspended                     |
| Cancellation requested   | Cancellation initiated but not confirmed            |
| Compensating             | Approved corrective workflow underway               |
| Completed                | Required operations successfully established        |
| Failed                   | Execution terminated with failure                   |
| Partially completed      | Some effects occurred; required workflow incomplete |
| Cancelled                | Cancellation confirmed                              |
| Skipped                  | Execution deliberately omitted                      |
| Expired                  | Permitted execution window elapsed                  |
| Quarantined              | Unsafe or inconsistent execution requires review    |

The exact state machine shall define permitted transitions and terminal-state semantics.

### 26\. Workflow orchestration

```text
src/orchestration/
├── mod.rs
├── workflow_orchestrator.rs
├── orchestration_context.rs
├── orchestration_plan.rs
├── ready_step_resolution.rs
├── action_coordination.rs
├── dependency_coordination.rs
├── approval_coordination.rs
├── subworkflow_coordination.rs
├── long_running_workflow.rs
├── suspended_workflow.rs
├── workflow_completion.rs
└── orchestration_receipt.rs
```

Long-running workflows may continue across minutes, days, months or years.

An automation waiting for approval shall not need to keep an operating-system thread or database transaction open.

### 27\. Human approvals

```text
src/approvals/
├── mod.rs
├── approval_request.rs
├── approval_requirement.rs
├── approval_policy.rs
├── approval_context.rs
├── approval_authority.rs
├── approval_decision.rs
├── approval_evidence.rs
│
├── methods/
│   ├── mod.rs
│   ├── single_approval.rs
│   ├── sequential_approval.rs
│   ├── parallel_approval.rs
│   ├── quorum_approval.rs
│   ├── threshold_approval.rs
│   └── segregation_of_duties.rs
│
└── lifecycle/
    ├── mod.rs
    ├── approval_submission.rs
    ├── approval_acceptance.rs
    ├── approval_rejection.rs
    ├── approval_expiry.rs
    ├── approval_revocation.rs
    └── approval_revalidation.rs
```

Approval authority shall be established by Security and the applicable organisational governance infrastructure.

Automation shall coordinate the approval workflow.

An approval shall bind the approved operation, scope, parameters and relevant revision.

Changing the approved amount or recipient must invalidate the approval where the change is material to its authority.

### 28\. Human tasks and delegation

```text
src/human_tasks/
├── mod.rs
├── human_task.rs
├── task_assignment.rs
├── task_instruction.rs
├── task_completion.rs
├── task_evidence.rs
├── task_deadline.rs
├── task_reassignment.rs
└── task_review.rs

src/delegation/
├── mod.rs
├── delegation_reference.rs
├── delegated_execution.rs
├── delegated_scope.rs
├── delegation_expiry.rs
├── delegation_revocation.rs
├── authority_revalidation.rs
└── delegation_evidence.rs
```

Automation must not create its own permission or identity system.

Delegated authority shall be consumed from the authoritative security infrastructure and revalidated where required.

### 29\. Priorities and queues

```text
src/priorities/
├── mod.rs
├── execution_priority.rs
├── priority_policy.rs
├── deadline_priority.rs
├── resource_priority.rs
├── fairness_policy.rs
├── starvation_prevention.rs
└── priority_adjustment.rs

src/queues/
├── mod.rs
├── queue_contract.rs
├── queued_execution.rs
├── queue_partition.rs
├── queue_admission.rs
├── queue_claim.rs
├── queue_acknowledgement.rs
├── queue_backpressure.rs
├── delayed_execution.rs
├── dead_letter_reference.rs
└── queue_reconciliation.rs
```

Automation shall own business-workflow admission and priority policies.

General queue storage, transport and broker implementations shall remain with appropriate infrastructure.

### 30\. Workers and leases

```text
src/workers/
├── mod.rs
├── worker_reference.rs
├── worker_capabilities.rs
├── worker_assignment.rs
├── worker_eligibility.rs
├── worker_execution.rs
├── worker_heartbeat.rs
├── worker_failure.rs
└── worker_reassignment.rs

src/leases/
├── mod.rs
├── execution_lease.rs
├── lease_contract.rs
├── lease_acquisition.rs
├── lease_renewal.rs
├── lease_expiry.rs
├── lease_release.rs
├── fencing_token.rs
└── stale_worker_rejection.rs
```

A worker whose lease has expired must not be able to overwrite a newer worker's execution state.

Where applicable, authoritative action owners must validate fencing or equivalent operation-admission guarantees.

A lease alone is insufficient to prevent duplicate external or financial effects.

### 31\. Concurrency

```text
src/concurrency/
├── mod.rs
├── concurrency_policy.rs
├── concurrency_scope.rs
├── concurrency_admission.rs
├── concurrent_run.rs
├── resource_conflict.rs
├── expected_revision.rs
├── optimistic_concurrency.rs
├── exclusive_execution.rs
├── partitioned_execution.rs
├── overlap_policy.rs
├── concurrency_conflict.rs
└── concurrency_evidence.rs
```

The existing unused `max_concurrent` setting shall become an enforceable concurrency policy.

Possible overlap policies include queueing, skipping, rejecting, replacing eligible pending work or allowing safe parallel execution.

Replacing a pending run must not silently cancel a financial effect that has already been committed.

### 32\. Idempotency

```text
src/idempotency/
├── mod.rs
├── idempotency_key.rs
├── occurrence_identity.rs
├── logical_operation_identity.rs
├── step_instance_identity.rs
├── canonical_request_digest.rs
├── idempotency_scope.rs
├── duplicate_request.rs
├── duplicate_occurrence.rs
├── conflicting_payload.rs
├── existing_result.rs
├── operation_receipt.rs
└── idempotency_validation.rs
```

This is one of the most important modules for Vimbai.

A conceptual logical operation identity shall bind:

```text
Organisation scope
+ Book scope
+ Workflow identity
+ Workflow version
+ Occurrence identity
+ Step instance identity
+ Action identity
```

Retries shall reuse the applicable logical operation identity.

If the same identity is submitted with different material parameters, the authoritative action owner shall reject the conflict rather than treat it as a harmless duplicate.

Automation must not claim exactly-once execution across arbitrary distributed systems.

It shall support effectively-once business effects where authoritative operation owners provide the necessary atomic idempotency and reconciliation contracts.

### 33\. Financial transaction integration

```text
src/transactions/
├── mod.rs
├── transaction_intent.rs
├── transaction_request.rs
├── transaction_boundary.rs
├── transaction_authority.rs
├── transaction_receipt.rs
├── transaction_outcome.rs
├── uncertain_transaction.rs
├── transaction_reconciliation.rs
└── transaction_evidence.rs
```

Automation shall not implement financial transactions.

It shall coordinate requests to the authoritative financial transaction infrastructure.

Ledger Core and Storage shall retain responsibility for atomicity, consistency, isolation, durability and applicable financial invariants.

Automation must not directly insert journal entries into database tables.

### 34\. Compensation

```text
src/compensation/
├── mod.rs
├── compensation_policy.rs
├── compensation_plan.rs
├── compensation_action.rs
├── compensation_dependency.rs
├── compensation_authority.rs
├── compensation_execution.rs
├── compensation_receipt.rs
├── compensation_failure.rs
├── irreversible_effect.rs
└── compensation_review.rs
```

A multi-domain workflow cannot generally be rolled back as though it were one database transaction.

For example, if a financial journal has been committed and a subsequent report-generation step fails, the committed journal must not be deleted.

Where correction is necessary, Automation shall request an authorised reversal or other appropriate corrective operation.

Compensation shall preserve the original financial history.

### 35\. Retry infrastructure

```text
src/retries/
├── mod.rs
├── retry_policy.rs
├── retry_classification.rs
├── retry_attempt.rs
├── retry_schedule.rs
├── retry_budget.rs
├── fixed_delay.rs
├── exponential_backoff.rs
├── jitter_reference.rs
├── retry_after_reference.rs
├── retry_exhaustion.rs
├── retry_eligibility.rs
└── retry_evidence.rs
```

An illustrative exponential backoff policy is:

d_n=\\min(d_{\\max},d_0b^n)

Where the initial delay, multiplier, maximum delay and applicable jitter policy are configurable.

| Failure                          | Required response           |
| -------------------------------- | --------------------------- |
| Temporary connectivity failure   | Retry if eligible           |
| Invalid parameters               | Reject until corrected      |
| Permission denied                | Do not automatically bypass |
| Approval required                | Wait for approval           |
| Authoritative validation failure | Stop or request correction  |
| Unknown financial outcome        | Reconcile before retry      |
| Duplicate operation              | Recover existing result     |
| Permanent capability failure     | Escalate or terminate       |

Blindly retrying every error is prohibited.

### 36\. Timeouts and cancellation

```text
src/timeouts/
├── mod.rs
├── timeout_policy.rs
├── execution_deadline.rs
├── action_timeout.rs
├── approval_timeout.rs
├── connectivity_timeout.rs
├── timeout_detection.rs
└── timeout_resolution.rs

src/cancellation/
├── mod.rs
├── cancellation_request.rs
├── cancellation_authority.rs
├── cancellation_policy.rs
├── cancellation_signal.rs
├── cancellation_acknowledgement.rs
├── cancellation_boundary.rs
├── committed_effect.rs
└── cancellation_result.rs
```

A timeout does not prove that an operation failed.

Cancellation does not prove that an already dispatched external action was prevented.

Both shall preserve uncertainty until the outcome can be established.

### 37\. Recovery and reconciliation

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
├── interrupted_execution.rs
├── interrupted_dispatch.rs
├── interrupted_checkpoint.rs
├── expired_worker.rs
├── orphaned_execution.rs
├── pending_operation.rs
├── recovery_admission.rs
├── recovery_resume.rs
└── recovery_report.rs

src/reconciliation/
├── mod.rs
├── reconciliation_request.rs
├── reconciliation_context.rs
├── operation_status_query.rs
├── authoritative_receipt_lookup.rs
├── uncertain_outcome.rs
├── missing_receipt.rs
├── duplicate_effect.rs
├── conflicting_result.rs
├── reconciliation_decision.rs
└── reconciliation_evidence.rs
```

### 37.1 Critical financial recovery scenario

1\. Persist execution intent

Record the stable logical operation identity.

2\. Dispatch financial operation

Send an authorised request to the financial domain.

3\. Financial operation commits

Ledger and Storage establish the authoritative effect.

4\. Device or worker crashes

Automation has not yet received the completion receipt.

5\. Recover and reconcile

Query the authoritative owner using the original operation identity.

6\. Resume workflow

Recover the committed receipt without posting again.

The current implementation's execution-after-effects persistence pattern shall be corrected to support this recovery model.

### 38\. Exceptions and escalation

```text
src/exceptions/
├── mod.rs
├── automation_exception.rs
├── exception_type.rs
├── exception_classification.rs
├── exception_context.rs
├── exception_evidence.rs
├── exception_resolution.rs
├── exception_quarantine.rs
└── exception_history.rs

src/escalation/
├── mod.rs
├── escalation_policy.rs
├── escalation_condition.rs
├── escalation_level.rs
├── escalation_recipient_reference.rs
├── escalation_deadline.rs
├── escalation_request.rs
├── escalation_acknowledgement.rs
└── escalation_history.rs
```

Automation shall preserve actionable failure explanations.

Failures shall never be silently converted into successful executions.

### 39\. Notifications

```text
src/notifications/
├── mod.rs
├── notification_request.rs
├── notification_condition.rs
├── notification_policy.rs
├── recipient_reference.rs
├── notification_template_reference.rs
├── notification_deduplication.rs
├── notification_receipt.rs
└── notification_failure.rs
```

Automation shall determine when a notification is required.

Communication infrastructure shall deliver the notification.

Automation shall not implement email servers, SMS gateways or push notification transport.

### 40\. Templates and defaults

The existing `defaults.rs` shall become a configurable template catalogue.

```text
src/defaults/
├── mod.rs
├── default_catalogue.rs
├── default_configuration.rs
├── default_policy.rs
├── legacy_defaults.rs
└── template_activation.rs

src/templates/
├── mod.rs
├── automation_template.rs
├── workflow_template.rs
├── template_registry.rs
├── template_parameter.rs
├── template_version.rs
├── template_instantiation.rs
├── template_validation.rs
│
├── books/
│   ├── mod.rs
│   ├── personal.rs
│   ├── household.rs
│   ├── community.rs
│   ├── sole_trader.rs
│   ├── company.rs
│   ├── government.rs
│   └── international.rs
│
└── families/
    ├── mod.rs
    ├── accounting.rs
    ├── reconciliation.rs
    ├── reporting.rs
    ├── inventory.rs
    ├── procurement.rs
    ├── payroll.rs
    ├── taxation.rs
    ├── treasury.rs
    ├── investment.rs
    ├── insurance.rs
    ├── pensions.rs
    ├── audit.rs
    ├── compliance.rs
    ├── documents.rs
    └── system_operations.rs
```

Adding another Book shall require registering its applicable capabilities and templates, not rewriting Automation.

Financially mutating templates shall not automatically activate without applicable authority.

### 41\. Simulation and dry runs

```text
src/simulation/
├── mod.rs
├── simulation_request.rs
├── simulation_context.rs
├── simulation_plan.rs
├── simulated_trigger.rs
├── simulated_condition.rs
├── simulated_action.rs
├── simulated_branch.rs
├── predicted_effect.rs
├── approval_prediction.rs
├── resource_estimate.rs
├── simulation_limitation.rs
└── simulation_result.rs
```

Users shall be able to preview a workflow before activation.

Simulation must not create authoritative financial entries, send actual external notifications or perform other real-world mutations.

A simulated financial result shall be clearly distinguished from a committed result.

### 42\. Workflow versioning

```text
src/versioning/
├── mod.rs
├── workflow_revision.rs
├── immutable_definition.rs
├── definition_digest.rs
├── revision_comparison.rs
├── version_activation.rs
├── version_retirement.rs
├── running_version_reference.rs
├── migration_policy.rs
└── version_history.rs
```

An existing run shall normally remain bound to the workflow version under which it started.

Editing a workflow must not silently change the meaning of an in-progress or historical execution.

Migration of running workflows shall require an explicit validated transition.

### 43\. Automation lifecycle

```text
src/lifecycle/
├── mod.rs
├── draft.rs
├── validation.rs
├── simulation.rs
├── review.rs
├── approval.rs
├── activation.rs
├── suspension.rs
├── deactivation.rs
├── retirement.rs
├── archiving.rs
└── lifecycle_transition.rs
```

Draft

Validate

Simulate where applicable

Review and authorise

Activate

Execute and monitor

Revise, suspend or retire

Deactivation shall prevent new occurrences from being admitted.

Existing runs shall follow the explicitly approved suspension or cancellation policy.

### 44\. Monitoring and metrics

```text
src/monitoring/
├── mod.rs
├── automation_health.rs
├── execution_health.rs
├── scheduler_health.rs
├── queue_health.rs
├── worker_health.rs
├── stalled_execution.rs
├── missed_occurrence.rs
├── overdue_approval.rs
├── unresolved_outcome.rs
└── monitoring_snapshot.rs

src/metrics/
├── mod.rs
├── execution_metrics.rs
├── logical_run_metrics.rs
├── attempt_metrics.rs
├── success_rate.rs
├── failure_rate.rs
├── completion_latency.rs
├── scheduling_delay.rs
├── queue_delay.rs
├── retry_metrics.rs
├── resource_metrics.rs
├── reconciliation_metrics.rs
└── metric_definition.rs
```

Execution metrics shall distinguish logical runs from attempts.

An appropriate terminal success-rate metric may be defined as:

\\text{Success rate}
=
\\frac{\\text{Successfully completed runs}}
{\\text{Eligible terminal runs}}

The denominator shall explicitly define treatment of cancellations, skipped runs, expirations and partial completions.

Pending runs shall not be incorrectly counted as completed failures.

### 45\. Execution history and evidence

```text
src/history/
├── mod.rs
├── execution_history.rs
├── run_history.rs
├── step_history.rs
├── attempt_history.rs
├── transition_history.rs
├── approval_history.rs
├── history_query.rs
├── history_pagination.rs
├── history_retention.rs
└── historical_reconstruction.rs

src/evidence/
├── mod.rs
├── execution_evidence.rs
├── trigger_evidence.rs
├── condition_evidence.rs
├── authority_evidence.rs
├── approval_evidence.rs
├── action_receipt_reference.rs
├── failure_evidence.rs
├── reconciliation_evidence.rs
├── workflow_version_reference.rs
└── execution_manifest.rs
```

Automation shall preserve operational execution evidence.

Audit shall independently assess the reliability, completeness and integrity of that evidence.

Automation shall not create a competing universal audit trail implementation.

### 46\. Continuous accounting integration

```text
src/accounting_integration/
├── mod.rs
├── accounting_action_reference.rs
├── recurring_journal_request.rs
├── accrual_request.rs
├── depreciation_request.rs
├── reconciliation_request.rs
├── adjustment_request.rs
├── accounting_event_reference.rs
├── period_operation_request.rs
├── statement_refresh_request.rs
├── accounting_receipt.rs
└── accounting_failure.rs
```

Vimbai's continuous accounting requirement shall be preserved.

Economic transaction entered

Accounting recognition and validation

Durable ledger commitment

Authoritative committed event

Reporting

Current statements

Automation

Eligible workflows

Audit

Continuous assessment

Financial statements shall not wait for a daily trial balance automation.

Automation may schedule formal reporting, reconciliation, period controls or recurring economic operations, but it shall not become a prerequisite for retrieving already committed financial information.

Asynchronous projections must expose their applicable source watermarks and freshness.

### 47\. Ledger Core integration

```text
src/ledger_integration/
├── mod.rs
├── ledger_action_contract.rs
├── ledger_operation_reference.rs
├── posting_request_reference.rs
├── posting_receipt_reference.rs
├── committed_operation_reference.rs
├── reversal_request_reference.rs
├── ledger_idempotency_reference.rs
├── ledger_reconciliation_request.rs
├── ledger_snapshot_reference.rs
└── ledger_failure_reference.rs
```

### 47.1 Strict responsibility separation

| Capability                               | Authoritative owner                     |
| ---------------------------------------- | --------------------------------------- |
| Determine when recurring posting is due  | Automation                              |
| Determine accounting treatment           | Accounting                              |
| Calculate authoritative monetary amounts | Applicable calculation owner            |
| Validate double-entry                    | Ledger Core                             |
| Commit financial transaction             | Ledger and Storage                      |
| Prevent duplicate financial posting      | Authoritative ledger operation contract |
| Coordinate retry                         | Automation                              |
| Validate financial reversal              | Ledger Core                             |
| Request approved compensation            | Automation                              |
| Independently examine financial evidence | Audit                                   |

Automation shall never bypass financial validation because a workflow has been approved.

### 48\. Audit integration

```text
src/audit_integration/
├── mod.rs
├── automation_event_contract.rs
├── execution_evidence_reference.rs
├── workflow_change_event.rs
├── approval_event.rs
├── action_dispatch_event.rs
├── action_outcome_event.rs
├── failure_event.rs
├── recovery_event.rs
├── audit_procedure_request.rs
└── audit_receipt_reference.rs
```

Audit shall be able to establish:

* Which workflow version executed.

* Why execution was initiated.

* Which conditions were evaluated.

* Who authorised the operation.

* Which steps were performed.

* Which financial effects were committed.

* Which failures and retries occurred.

* Whether compensation or recovery was necessary.

Automation shall supply authoritative execution evidence without implementing another Audit crate.

### 49\. Vimbai Intelligence integration

```text
src/intelligence_integration/
├── mod.rs
├── intelligence_signal_reference.rs
├── recommendation_reference.rs
├── anomaly_trigger.rs
├── workflow_recommendation.rs
├── suggested_rule.rs
├── recommendation_explanation.rs
├── human_confirmation.rs
├── approved_execution_request.rs
└── intelligence_evidence.rs
```

Vimbai Intelligence may identify patterns and recommend automation.

For example:

| Intelligence observation        | Automation response                      |
| ------------------------------- | ---------------------------------------- |
| Repeated monthly rent expense   | Suggest a recurring transaction workflow |
| Frequent late customer payments | Suggest receivable follow-up             |
| Repeated manual reconciliations | Suggest reconciliation automation        |
| Unusual expenditure             | Request an authorised review             |
| Upcoming loan maturity          | Initiate a reminder                      |
| Repeated inventory shortages    | Suggest replenishment workflow           |

Intelligence shall not independently grant permission to execute a financial operation.

AI-generated workflows shall undergo the same validation, approval and security requirements as manually created workflows.

Vimbai Automation must remain fully capable of deterministic operation without AI.

### 50\. Analytics and Reporting integration

```text
src/analytics_integration/
├── mod.rs
├── analytical_metric_reference.rs
├── variance_reference.rs
├── threshold_evaluation.rs
├── anomaly_reference.rs
├── forecast_reference.rs
├── analytical_refresh_request.rs
└── analytical_result_reference.rs

src/reporting_integration/
├── mod.rs
├── report_request.rs
├── report_schedule.rs
├── report_parameters.rs
├── report_snapshot_reference.rs
├── report_generation_receipt.rs
├── report_distribution_request.rs
├── report_delivery_receipt.rs
└── report_failure.rs
```

Analytics shall calculate and interpret applicable economic measurements.

Reporting shall render and distribute authorised reports.

Automation shall coordinate the timing and conditions of these activities.

### 51\. Specialist domain integration

```text
src/domain_integration/
├── mod.rs
├── domain_action_contract.rs
├── domain_capability_reference.rs
├── domain_receipt.rs
│
├── finance/
│   ├── mod.rs
│   ├── budgeting.rs
│   ├── treasury.rs
│   ├── investment.rs
│   ├── financial_instruments.rs
│   ├── assets.rs
│   ├── liabilities.rs
│   ├── insurance.rs
│   ├── pensions.rs
│   └── actuarial.rs
│
├── operations/
│   ├── mod.rs
│   ├── inventory.rs
│   ├── procurement.rs
│   ├── sales.rs
│   ├── payroll.rs
│   ├── contracts.rs
│   └── projects.rs
│
├── governance/
│   ├── mod.rs
│   ├── taxation.rs
│   ├── compliance.rs
│   ├── risk.rs
│   ├── government.rs
│   └── environmental.rs
│
└── infrastructure/
    ├── mod.rs
    ├── multimodal.rs
    ├── document_processing.rs
    ├── backup.rs
    ├── recovery.rs
    ├── synchronisation.rs
    └── communications.rs
```

These modules shall contain Automation-facing contracts, capability references and result mappings.

Actual cross-domain handlers shall reside in approved application orchestration or adapter layers.

They shall not introduce unrestricted domain-to-domain Cargo dependencies.

### 52\. Economic event integration

```text
src/economic_events/
├── mod.rs
├── event_subscription.rs
├── event_reference.rs
├── event_filter.rs
├── event_matching.rs
├── event_occurrence.rs
├── event_watermark.rs
├── event_deduplication.rs
├── event_correlation.rs
├── event_causation.rs
├── feedback_loop_detection.rs
└── event_processing_receipt.rs
```

An automation-generated event may initiate another automation.

This creates a risk of uncontrolled feedback loops.

For example:

```text
Workflow A updates a record.
    ↓
Record update triggers Workflow B.
    ↓
Workflow B updates the same record.
    ↓
Workflow A triggers again.
```

Automation shall detect prohibited cycles, preserve causal relationships and enforce approved execution budgets.

General event definitions, transport and durable event delivery shall remain with the applicable event infrastructure.

### 53\. Security integration

```text
src/security_integration/
├── mod.rs
├── automation_resource_descriptor.rs
├── workflow_access.rs
├── workflow_creation_authority.rs
├── activation_authority.rs
├── execution_authority.rs
├── action_authority.rs
├── approval_authority.rs
├── delegated_authority.rs
├── cross_book_authority.rs
├── secret_access_reference.rs
├── authority_expiry.rs
├── authority_revocation.rs
├── authority_revalidation.rs
├── security_decision_reference.rs
└── security_evidence.rs
```

Automation shall integrate with Vimbai's authoritative identity, RBAC, ABAC and zero-trust security architecture.

Permission to create a workflow shall not automatically grant permission to execute every action in that workflow.

A workflow created by a privileged user must not become a permanent mechanism for bypassing subsequent permission revocation.

Authorisation shall be revalidated at applicable execution boundaries.

### 54\. Privacy

```text
src/privacy/
├── mod.rs
├── privacy_context.rs
├── purpose_limitation.rs
├── input_minimisation.rs
├── output_minimisation.rs
├── sensitive_parameter.rs
├── secret_reference.rs
├── execution_redaction.rs
├── confidential_workflow.rs
├── retention_reference.rs
└── privacy_evidence.rs
```

Automation histories shall not unnecessarily retain complete financial documents, payroll records, private personal information or credentials.

Protected references shall be preferred where full copies are unnecessary.

### 55\. Monetisation and entitlements

```text
src/entitlements/
├── mod.rs
├── automation_capability_reference.rs
├── book_entitlement_reference.rs
├── entitlement_requirement.rs
├── entitlement_validation.rs
├── entitlement_change.rs
├── restricted_activation.rs
├── suspended_capability.rs
└── entitlement_evidence.rs
```

Monetisation shall remain authoritative for subscription entitlements.

Automation shall consume those decisions.

Adding a Book or subscription tier shall not require rewriting the Automation engine.

Subscription expiry must not cause previously committed financial records, mandatory execution evidence or required recovery information to disappear.

Recovery and reconciliation of previously admitted financial operations must remain possible under appropriate authority.

### 56\. Persistence

```text
src/persistence/
├── mod.rs
├── automation_repository.rs
├── workflow_repository.rs
├── schedule_repository.rs
├── occurrence_repository.rs
├── run_repository.rs
├── step_repository.rs
├── attempt_repository.rs
├── approval_repository.rs
├── checkpoint_repository.rs
├── execution_receipt_repository.rs
├── transition_repository.rs
├── query_contract.rs
├── pagination.rs
├── atomic_transition_contract.rs
└── persistence_error.rs
```

The existing `vimbai_store` integration shall be preserved and reconciled with approved database contracts.

Automation shall not implement SQLite, PostgreSQL or another database engine.

Durable execution admission, revision checking and applicable uniqueness constraints shall be provided through authoritative storage interfaces.

### 57\. Resource management

```text
src/resources/
├── mod.rs
├── resource_profile.rs
├── execution_budget.rs
├── memory_budget.rs
├── compute_budget.rs
├── storage_budget.rs
├── network_budget.rs
├── energy_profile.rs
├── concurrency_budget.rs
├── resource_admission.rs
├── backpressure.rs
├── resource_exhaustion.rs
└── resource_evidence.rs
```

Vimbai shall adapt automation execution to available resources.

| Deployment                | Expected execution behaviour            |
| ------------------------- | --------------------------------------- |
| Offline mobile            | Lightweight local workflows             |
| Low-power device          | Deferred nonessential workloads         |
| Personal computer         | Local background automation             |
| Small business server     | Concurrent Book-scoped workflows        |
| Enterprise infrastructure | Partitioned workloads and worker pools  |
| Government infrastructure | Large-scale distributed execution       |
| Federated organisations   | Independently governed execution scopes |

Resource measurement and operating-system scheduling shall remain with appropriate runtime infrastructure.

### 58\. Offline-first automation

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── offline_capabilities.rs
├── local_workflow_snapshot.rs
├── local_schedule.rs
├── local_occurrence.rs
├── local_execution.rs
├── local_checkpoint.rs
├── offline_authority_reference.rs
├── pending_remote_action.rs
├── pending_external_confirmation.rs
├── provisional_outcome.rs
├── missed_occurrence_recovery.rs
└── offline_reconciliation.rs
```

Offline workflows shall support applicable local operations such as:

* Recurring transaction recording.

* Local calculations.

* Document processing.

* Inventory monitoring.

* Local reporting.

* Reminders.

* Local reconciliation.

* Workflow preparation and review.

Remote actions shall remain pending when their required capabilities are unavailable.

An offline device must not falsely report that a remote action succeeded.

Where multiple disconnected devices can independently initiate the same scheduled operation, the applicable ownership and conflict policy must be established before allowing financially mutating execution.

### 59\. Synchronisation

```text
src/synchronisation/
├── mod.rs
├── synchronisation_contract.rs
├── workflow_change.rs
├── schedule_change.rs
├── execution_change.rs
├── approval_change.rs
├── checkpoint_change.rs
├── revision_conflict.rs
├── occurrence_conflict.rs
├── duplicate_execution.rs
├── authority_conflict.rs
├── outcome_reconciliation.rs
└── synchronisation_evidence.rs
```

Synchronisation shall preserve the original identities of workflow occurrences and financial operation requests.

Conflicting workflow definitions shall not be silently merged into a new executable definition.

Transport, replication and database synchronisation shall remain outside Automation.

### 60\. Distributed execution

```text
src/distributed/
├── mod.rs
├── distributed_execution_context.rs
├── execution_partition.rs
├── partition_ownership.rs
├── scheduler_ownership.rs
├── worker_assignment.rs
├── distributed_admission.rs
├── distributed_lease_reference.rs
├── fencing_reference.rs
├── partition_recovery.rs
├── duplicate_dispatch.rs
├── network_partition_policy.rs
└── distributed_execution_evidence.rs
```

Distributed Automation shall support partitioning by organisation, Book, workflow or other approved execution boundaries.

Failure in one organisation must not bring down automation execution for every other organisation.

Automation shall consume appropriate distributed coordination guarantees rather than implement its own general consensus protocol.

### 61\. Federated automation

```text
src/federation/
├── mod.rs
├── federated_workflow.rs
├── participating_organisation.rs
├── participating_scope.rs
├── external_capability_reference.rs
├── federated_authority.rs
├── federated_action_request.rs
├── federated_receipt.rs
├── federated_checkpoint.rs
├── incomplete_participation.rs
├── federated_reconciliation.rs
└── federation_evidence.rs
```

Independent organisations shall be able to coordinate authorised workflows without surrendering control of their complete databases.

Cross-organisation workflows shall require explicitly established authority, trusted interfaces and applicable data-sharing policies.

### 62\. Interoperability

```text
src/interoperability/
├── mod.rs
├── workflow_import_contract.rs
├── workflow_export_contract.rs
├── schema_reference.rs
├── external_action_mapping.rs
├── external_trigger_mapping.rs
├── compatibility_assessment.rs
│
├── imports/
│   ├── mod.rs
│   ├── workflow_import.rs
│   ├── schedule_import.rs
│   ├── template_import.rs
│   └── legacy_rule_import.rs
│
└── exports/
    ├── mod.rs
    ├── workflow_export.rs
    ├── schedule_export.rs
    ├── execution_export.rs
    ├── evidence_export.rs
    └── export_manifest.rs
```

Applicable interoperability profiles may include:

| Standard                 | Potential use                                |
| ------------------------ | -------------------------------------------- |
| BPMN 2.0                 | Business process representation              |
| DMN                      | Decision modelling                           |
| CNCF Serverless Workflow | Workflow interchange                         |
| CloudEvents              | Event envelopes                              |
| RFC 5545                 | Calendar recurrence interchange              |
| ISO 8601                 | Temporal representation                      |
| JSON Schema              | Machine-readable input and output validation |
| OpenAPI                  | External action interface descriptions       |
| ISO 20022                | Applicable financial message references      |

Supporting an import or export profile does not establish full conformance to the associated standard.

### 63\. Validation

```text
src/validation/
├── mod.rs
├── automation_validation.rs
├── workflow_validation.rs
├── trigger_validation.rs
├── schedule_validation.rs
├── condition_validation.rs
├── expression_validation.rs
├── parameter_validation.rs
├── action_validation.rs
├── dependency_validation.rs
├── graph_validation.rs
├── cycle_validation.rs
├── authority_validation.rs
├── approval_validation.rs
├── resource_validation.rs
├── idempotency_validation.rs
├── compatibility_validation.rs
└── validation_report.rs
```

Invalid workflows shall be rejected before activation.

Runtime validation shall remain mandatory because permissions, data, resources and domain capabilities may change after activation.

### 64\. Migration of existing implementation

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_task_migration.rs
├── legacy_rule_migration.rs
├── legacy_trigger_migration.rs
├── legacy_schedule_migration.rs
├── legacy_action_migration.rs
├── legacy_execution_migration.rs
├── legacy_pending_stub.rs
├── legacy_operation_reference.rs
├── legacy_metrics_migration.rs
├── identity_mapping.rs
├── historical_preservation.rs
├── migration_reconciliation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs
```

| Existing implementation           | Migration requirement                                  |
| --------------------------------- | ------------------------------------------------------ |
| Engine                            | Preserve deterministic state-machine foundation        |
| In-memory scheduled tasks         | Migrate to durable task definitions                    |
| Persistent automation rules       | Migrate to versioned workflow definitions              |
| Two records per manual trigger    | Introduce one logical run and separate attempts        |
| Permanently pending stubs         | Preserve as qualified legacy history                   |
| Twenty-five fixed task types      | Register as initial capabilities                       |
| Four fixed triggers               | Register as initial trigger types                      |
| Seven predefined tasks            | Convert to configurable templates                      |
| Arbitrary endpoints               | Map to approved action capabilities                    |
| Unused retry settings             | Implement enforceable retry policy                     |
| Unused concurrency settings       | Implement atomic concurrency admission                 |
| Unused conditions                 | Implement validated evaluation                         |
| Inconsistent run IDs              | Preserve legacy references and correct future identity |
| Fixed retrieval limit             | Introduce pagination and streaming                     |
| Post-effect execution persistence | Introduce durable intent and receipts                  |

Historical records shall not be fabricated or silently rewritten.

Where a historical execution cannot be reconciled to an authoritative financial effect, the uncertainty shall remain visible.

### 65\. Compatibility and diagnostics

```text
src/compatibility/
├── mod.rs
├── legacy_task_api.rs
├── legacy_rule_api.rs
├── legacy_execution_api.rs
├── legacy_status_mapping.rs
├── legacy_handler_adapter.rs
├── legacy_schedule_adapter.rs
├── schema_compatibility.rs
├── version_negotiation.rs
├── deprecation.rs
└── compatibility_report.rs

src/diagnostics/
├── mod.rs
├── diagnostic.rs
├── diagnostic_code.rs
├── workflow_diagnostic.rs
├── scheduling_diagnostic.rs
├── condition_diagnostic.rs
├── action_diagnostic.rs
├── execution_diagnostic.rs
├── concurrency_diagnostic.rs
├── recovery_diagnostic.rs
├── dependency_status.rs
└── diagnostic_redaction.rs
```

Legacy compatibility shall not require preserving incorrect behaviour as the new authoritative execution model.

### 66\. Machine-readable schemas

```text
schemas/
├── automation.schema.json
├── workflow.schema.json
├── workflow-version.schema.json
├── workflow-step.schema.json
├── trigger.schema.json
├── schedule.schema.json
├── occurrence.schema.json
├── condition.schema.json
├── expression.schema.json
├── action.schema.json
├── action-request.schema.json
├── action-receipt.schema.json
├── execution.schema.json
├── execution-attempt.schema.json
├── execution-checkpoint.schema.json
├── approval.schema.json
├── retry-policy.schema.json
├── concurrency-policy.schema.json
├── compensation-policy.schema.json
├── resource-budget.schema.json
├── automation-template.schema.json
├── simulation-result.schema.json
└── execution-evidence.schema.json
```

Schemas shall be versioned and validated.

Monetary information shall use Vimbai's authoritative monetary representation rather than introducing another floating-point money implementation.

### 67\. Machine-readable contracts

```text
contracts/
├── crate-contract.toml
├── dependencies.toml
├── capabilities.toml
├── invariants.toml
├── workflow-lifecycle.toml
├── workflow-validation.toml
├── trigger-contract.toml
├── scheduling-contract.toml
├── condition-contract.toml
├── action-dispatch.toml
├── execution-state-machine.toml
├── approval-contract.toml
├── idempotency-contract.toml
├── concurrency-contract.toml
├── worker-lease-contract.toml
├── retry-contract.toml
├── cancellation-contract.toml
├── compensation-contract.toml
├── recovery-contract.toml
├── ledger-integration.toml
├── accounting-integration.toml
├── audit-integration.toml
├── security-contract.toml
├── privacy-contract.toml
├── offline-contract.toml
├── federation-contract.toml
├── resource-budgets.toml
└── compatibility.toml
```

The exact formats shall follow approved Vimbai repository conventions.

### 68\. Reference data

```text
data/
├── action-catalogues/
│   ├── accounting/
│   ├── finance/
│   ├── operations/
│   ├── governance/
│   └── infrastructure/
│
├── trigger-definitions/
├── condition-definitions/
├── workflow-templates/
│   ├── personal/
│   ├── household/
│   ├── community/
│   ├── sole-trader/
│   ├── company/
│   ├── government/
│   └── international/
│
├── industry-profiles/
├── jurisdiction-profiles/
├── scheduling-profiles/
├── retry-profiles/
├── approval-profiles/
├── resource-profiles/
├── compatibility-mappings/
├── synthetic-workflows/
├── reference-executions/
├── provenance/
├── snapshots/
└── manifests/
```

Templates shall contain workflow definitions and action references, not duplicated implementations of financial operations.

### 69\. Universal Book automation

| Book                       | Illustrative automation capabilities                 |
| -------------------------- | ---------------------------------------------------- |
| Personal                   | Recurring expenses, reminders, document workflows    |
| Household                  | Shared bills, contributions and approvals            |
| Community                  | Membership contributions, grant workflows            |
| Sole trader                | Invoicing, reconciliation and inventory              |
| Company                    | Procurement, payroll, accounting and reporting       |
| Financial institution      | Controlled financial workflows and reconciliation    |
| Insurance                  | Renewal, claims and actuarial workflow coordination  |
| Pension fund               | Contributions, benefit review and valuation requests |
| Government                 | Expenditure approval and programme workflows         |
| International organisation | Multinational and federated workflows                |

Every Book shall use the same underlying automation architecture.

Book-specific capabilities shall be registered through applicable profiles and action contracts.

### 70\. Proposed user experience

Automation should be accessible to ordinary users without requiring programming knowledge.

The user interface itself shall remain outside the Automation crate.

### Monthly expense automation

Illustrative Vimbai Personal workflow

Active

When

On the first day of each month

If

The recurring expense has not already been recorded

Then

Request recording of the approved expense

Authority

Within the approved recurring transaction mandate

Execution history

November occurrence

Completed

October occurrence

Completed

September occurrence

Skipped — already recorded

Advanced organisations may use a visual workflow builder with branching, approvals, parallel actions, dependencies and simulation.

Both interfaces shall produce the same canonical workflow definition.

### 71\. Architectural dependency model

### Vimbai Automation architecture

Users, organisations and authorised systems

Application and security boundary

Automation domain

Workflow definitions

Triggers and schedules

Conditions and rules

Execution state machine

Approvals

Concurrency admission

Retries and recovery

Execution evidence

Registered action contracts and application handlers

Accounting

Ledger Core

Security

Inventory

Treasury

Payroll

Audit

Reporting

Intelligence

Actuarial

Multimodal

Other domains

Authoritative operation receipts and committed events

This is an information-flow architecture, not a direct Cargo dependency graph.

### 72\. Prohibited duplication

| Responsibility                      | Authoritative owner                       |
| ----------------------------------- | ----------------------------------------- |
| Monetary arithmetic                 | Common Money                              |
| Currency definitions                | Currency                                  |
| Date and calendar calculations      | Calendar                                  |
| Statistical mathematics             | Statistics                                |
| Actuarial calculations              | Actuarial                                 |
| Financial mathematics               | Financial Mathematics                     |
| Financial valuation                 | Valuation                                 |
| Accounting recognition              | Accounting                                |
| Financial statements                | Accounting                                |
| Journal validation                  | Ledger Core                               |
| Financial posting                   | Ledger infrastructure                     |
| Financial reversals                 | Ledger Core                               |
| Financial hash chains               | Ledger Core                               |
| Asset administration                | Assets                                    |
| Inventory movements                 | Inventory                                 |
| Tax calculations                    | Taxation                                  |
| Payroll calculations                | Payroll                                   |
| Investment administration           | Investment                                |
| Treasury administration             | Treasury                                  |
| Insurance administration            | Insurance                                 |
| Pension administration              | Pensions                                  |
| Contract definitions                | Contracts                                 |
| Audit conclusions                   | Audit                                     |
| General risk assessment             | Risk                                      |
| Financial analysis                  | Analytics                                 |
| General reasoning                   | Intelligence                              |
| OCR and document extraction         | Multimodal                                |
| Report rendering                    | Reporting                                 |
| Identity and permissions            | Identity and authorisation infrastructure |
| Zero-trust enforcement              | Security                                  |
| Subscription entitlements           | Monetisation                              |
| Database engines                    | Storage                                   |
| General event transport             | Event infrastructure                      |
| Distributed replication             | Synchronisation                           |
| Cryptographic algorithms            | Cryptographic infrastructure              |
| Notification delivery               | Communication infrastructure              |
| Workflow definitions                | Automation                                |
| Workflow conditions                 | Automation                                |
| Business scheduling policies        | Automation                                |
| Workflow dependency management      | Automation                                |
| Action coordination                 | Automation                                |
| Execution lifecycle                 | Automation                                |
| Workflow approval coordination      | Automation                                |
| Retry and compensation coordination | Automation                                |
| Automation recovery                 | Automation                                |
| Automation execution evidence       | Automation                                |

### 73\. Fundamental invariants

| Invariant                | Mandatory guarantee                                            |
| ------------------------ | -------------------------------------------------------------- |
| Stable identity          | Logical operations retain their identity across retries        |
| Durable intent           | Required execution intent exists before side effects           |
| Idempotency              | Duplicate requests cannot silently duplicate financial effects |
| Authorisation            | Every applicable action is authorised                          |
| Activation               | Disabled workflows cannot admit unauthorised new runs          |
| Dependency correctness   | Required predecessors are satisfied                            |
| Version consistency      | Execution remains bound to an approved definition              |
| Concurrency safety       | Concurrent workers cannot silently overwrite state             |
| Financial integrity      | Automation cannot bypass Ledger Core                           |
| Honest outcomes          | Unknown outcomes are never reported as success                 |
| Recoverability           | Interrupted execution can be reconciled                        |
| Evidence preservation    | Material execution decisions remain traceable                  |
| Scope isolation          | Organisations and Books remain isolated                        |
| Resource safety          | Workloads cannot grow without enforceable budgets              |
| Privacy                  | Sensitive information is appropriately protected               |
| Compensation correctness | Committed financial history is not erased                      |
| Determinism              | Equivalent declared inputs produce equivalent decisions        |
| Extensibility            | New registered actions do not require engine redesign          |

### 74\. Testing architecture

```text
tests/
├── unit/
│   ├── workflow.rs
│   ├── triggers.rs
│   ├── conditions.rs
│   ├── expressions.rs
│   ├── scheduling.rs
│   ├── dependencies.rs
│   ├── state_machine.rs
│   ├── approvals.rs
│   ├── retries.rs
│   └── compensation.rs
│
├── property/
│   ├── identity_stability.rs
│   ├── transition_invariants.rs
│   ├── deterministic_evaluation.rs
│   ├── dependency_correctness.rs
│   ├── idempotency.rs
│   └── bounded_execution.rs
│
├── scheduling/
│   ├── calendar_recurrence.rs
│   ├── month_end.rs
│   ├── leap_year.rs
│   ├── timezone_changes.rs
│   ├── daylight_saving.rs
│   ├── missed_occurrences.rs
│   └── duplicate_occurrences.rs
│
├── concurrency/
│   ├── concurrent_admission.rs
│   ├── duplicate_worker.rs
│   ├── expired_lease.rs
│   ├── stale_worker.rs
│   ├── concurrent_revision.rs
│   └── overlapping_runs.rs
│
├── financial_integrity/
│   ├── duplicate_posting_request.rs
│   ├── committed_action_timeout.rs
│   ├── financial_reconciliation.rs
│   ├── partial_workflow_failure.rs
│   ├── compensation_authority.rs
│   └── reversal_preservation.rs
│
├── security/
│   ├── cross_book_access.rs
│   ├── unauthorised_action.rs
│   ├── permission_revocation.rs
│   ├── expired_delegation.rs
│   ├── approval_bypass.rs
│   ├── malicious_parameters.rs
│   ├── unrestricted_endpoint.rs
│   ├── secret_redaction.rs
│   └── resource_exhaustion.rs
│
├── recovery/
│   ├── crash_before_dispatch.rs
│   ├── crash_after_dispatch.rs
│   ├── crash_after_commit.rs
│   ├── missing_receipt.rs
│   ├── interrupted_checkpoint.rs
│   ├── worker_recovery.rs
│   └── uncertain_outcome.rs
│
├── offline/
│   ├── local_execution.rs
│   ├── offline_schedule.rs
│   ├── pending_remote_action.rs
│   ├── disconnected_devices.rs
│   └── synchronisation_conflict.rs
│
├── distributed/
│   ├── partition_isolation.rs
│   ├── scheduler_failover.rs
│   ├── network_partition.rs
│   ├── duplicate_delivery.rs
│   └── distributed_reconciliation.rs
│
├── integration/
│   ├── accounting.rs
│   ├── ledger.rs
│   ├── security.rs
│   ├── audit.rs
│   ├── intelligence.rs
│   ├── reporting.rs
│   └── storage.rs
│
├── migration/
│   ├── legacy_tasks.rs
│   ├── legacy_rules.rs
│   ├── legacy_pending_stubs.rs
│   ├── legacy_run_identity.rs
│   └── legacy_metrics.rs
│
├── end_to_end/
│   ├── recurring_expense.rs
│   ├── invoice_workflow.rs
│   ├── procurement_approval.rs
│   ├── depreciation_workflow.rs
│   ├── payroll_workflow.rs
│   ├── continuous_audit.rs
│   └── government_workflow.rs
│
└── fixtures/
    ├── workflows/
    ├── schedules/
    ├── execution_histories/
    ├── action_receipts/
    ├── failure_scenarios/
    └── legacy_records/
```

Cross-domain tests shall reside at the appropriate workspace or application layer where direct domain dependencies would violate architectural boundaries.

### 75\. Performance benchmarks

```text
benches/
├── workflow_validation.rs
├── workflow_compilation.rs
├── condition_evaluation.rs
├── trigger_matching.rs
├── schedule_admission.rs
├── dependency_resolution.rs
├── execution_transition.rs
├── concurrent_admission.rs
├── large_workflow.rs
├── parallel_workflow.rs
├── history_query.rs
├── checkpoint_recovery.rs
├── distributed_execution.rs
└── resource_constrained_execution.rs
```

Actual performance shall be measured for mobile, desktop, self-hosted and distributed deployment profiles.

Scalability shall not be claimed solely because the design contains distributed execution modules.

### 76\. Documentation structure

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── AUTOMATION-REGISTRY.md
├── WORKFLOW-MODEL.md
├── WORKFLOW-COMPILATION.md
├── TRIGGERS.md
├── SCHEDULING.md
├── CONDITIONS.md
├── EXPRESSIONS.md
├── ACTION-REGISTRY.md
├── HANDLER-CONTRACTS.md
├── DEPENDENCY-GRAPH.md
├── EXECUTION-STATE-MACHINE.md
├── APPROVALS.md
├── DELEGATION.md
├── CONCURRENCY.md
├── IDEMPOTENCY.md
├── WORKER-LEASES.md
├── TRANSACTION-BOUNDARIES.md
├── COMPENSATION.md
├── RETRIES.md
├── TIMEOUTS.md
├── CANCELLATION.md
├── RECOVERY.md
├── RECONCILIATION.md
├── CONTINUOUS-ACCOUNTING.md
├── LEDGER-INTEGRATION.md
├── AUDIT-INTEGRATION.md
├── INTELLIGENCE-INTEGRATION.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
├── RESOURCE-MODEL.md
├── OFFLINE-MODEL.md
├── DISTRIBUTED-EXECUTION.md
├── FEDERATION.md
├── INTEROPERABILITY.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── PERFORMANCE.md
├── TESTING.md
├── VERIFICATION.md
└── FREEZE-CRITERIA.md
```

Every individual source file shall additionally receive an implementation contract specifying purpose, ownership, dependencies, inputs, outputs, algorithms, invariants, security, precision, concurrency, errors, recovery, compatibility, tests and freeze criteria.

### 77\. Implementation sequence

| Phase | Implementation                                   |
| ----- | ------------------------------------------------ |
| 1     | Complete workspace consumer and dependency audit |
| 2     | Approve unified automation architecture          |
| 3     | Establish canonical execution identities         |
| 4     | Correct run identity inconsistency               |
| 5     | Correct duplicate manual execution records       |
| 6     | Introduce durable execution intent               |
| 7     | Implement governed execution state machine       |
| 8     | Establish action capability registry             |
| 9     | Strengthen handler contracts                     |
| 10    | Implement workflow validation                    |
| 11    | Implement dependency graph                       |
| 12    | Implement conditions and expressions             |
| 13    | Implement extensible triggers                    |
| 14    | Implement scheduling and occurrence admission    |
| 15    | Implement idempotency                            |
| 16    | Implement concurrency enforcement                |
| 17    | Implement worker admission and leases            |
| 18    | Implement retries and timeouts                   |
| 19    | Implement cancellation                           |
| 20    | Implement reconciliation and recovery            |
| 21    | Implement compensation                           |
| 22    | Implement human approvals                        |
| 23    | Implement delegation and authority revalidation  |
| 24    | Implement branching and iteration                |
| 25    | Implement parallel workflows                     |
| 26    | Implement workflow versioning                    |
| 27    | Implement reusable templates                     |
| 28    | Implement simulation                             |
| 29    | Implement accounting and ledger integration      |
| 30    | Implement audit and intelligence integration     |
| 31    | Implement specialist domain contracts            |
| 32    | Implement continuous event-driven execution      |
| 33    | Implement security and privacy                   |
| 34    | Implement monitoring and metrics                 |
| 35    | Implement resource-aware execution               |
| 36    | Implement offline workflows                      |
| 37    | Implement synchronisation reconciliation         |
| 38    | Implement distributed execution                  |
| 39    | Implement federation                             |
| 40    | Implement interoperability                       |
| 41    | Migrate existing task and rule records           |
| 42    | Complete compatibility verification              |
| 43    | Execute conformance and failure-injection tests  |
| 44    | Validate end-to-end financial correctness        |
| 45    | Validate production performance                  |

Every phase shall deliver actual functionality rather than empty directories or placeholder implementations.

### 78\. Production acceptance criteria

The Automation crate shall not be considered production-ready until the following conditions are independently demonstrated.

### Automation acceptance checklist

0/22

One stable logical identity per workflow occurrence

No abandoned pending execution stubs in new runs

Durable execution intent before financial dispatch

No duplicate financial effects under supported retry contracts

Recovery after a crash following financial commitment

Validated workflow dependency graphs

Correct condition evaluation

Correct calendar and recurrence integration

Enforced activation and concurrency policies

Typed action failures and authoritative receipts

Permission revocation respected during execution

Human approval requirements cannot be bypassed

Unknown outcomes reconciled before unsafe retries

No arbitrary fixed retrieval limits

Offline execution and conflict handling verified

Distributed worker failure recovery verified

Organisation and Book isolation verified

Continuous accounting integration verified

Historical workflow versions preserved

No duplicate Ledger Core implementation

No unsafe Rust in the crate

All required conformance and integration tests passing

Acceptance requirements, not evidence that these capabilities have already been implemented.

### 79\. D4 design readiness

Before freezing the Automation design at D4, Vimbai shall complete:

| Design requirement                               | Current assessment |
| ------------------------------------------------ | ------------------ |
| Existing Automation source inspection            | Completed          |
| Existing Cargo manifest inspection               | Completed          |
| Existing test source inspection                  | Completed          |
| Unified execution architecture proposal          | Drafted            |
| Complete workspace consumer inspection           | Outstanding        |
| Complete application handler inspection          | Outstanding        |
| Current Ledger Core contract reconciliation      | Outstanding        |
| Database atomic transition contract verification | Outstanding        |
| Runtime and scheduler integration verification   | Outstanding        |
| Applicable AGENTS.md reconciliation              | Outstanding        |
| Individual source file contracts                 | Outstanding        |
| Formal execution state-machine specification     | Outstanding        |
| Security threat model                            | Outstanding        |
| Distributed execution correctness model          | Outstanding        |
| Financial failure-injection fixtures             | Outstanding        |
| Performance acceptance budgets                   | Outstanding        |
| D4 freeze approval                               | Outstanding        |

### 80\. Repository verification status

| Assessment                       | Result                     |
| -------------------------------- | -------------------------- |
| Actual repository accessed       | Verified                   |
| Repository commit pinned         | Verified                   |
| Automation directory inspected   | Complete                   |
| Cargo.toml                       | Fully read                 |
| lib.rs                           | Fully read                 |
| automations.rs                   | Fully read                 |
| defaults.rs                      | Fully read                 |
| engine.rs                        | Fully read                 |
| execution.rs                     | Fully read                 |
| handler.rs                       | Fully read                 |
| task.rs                          | Fully read                 |
| types.rs                         | Fully read                 |
| tests.rs                         | Fully read                 |
| Existing tests executed          | No                         |
| Existing design document         | Absent at inspected commit |
| Rust code modified               | No                         |
| Repository modified              | No                         |
| Production readiness established | No                         |
| D4 readiness established         | No                         |

One bulk repository-reading request exceeded the Repository Manager's output budget. Smaller requests subsequently succeeded, allowing the complete Automation crate source to be read.

The proposed directory decomposition, unified execution architecture, action registry, lifecycle states and distributed execution policies are design decisions introduced here. Their compatibility with the entire workspace still requires verification.

### 81\. Final architectural decision

Retain:

```text
rust/crates/domains/automation/
```

Retain the existing Cargo package:

```text
vimbai_automation
```

Do not introduce a separate V2 Automation crate.

Vimbai Automation shall become the universal coordination layer that allows Vimbai to perform authorised, intelligent, repeatable and recoverable business processes without requiring users to manually initiate every operation.

The fundamental distinction between the major components shall remain:

* Ledger Core: Ensures financial recording integrity.

* Accounting: Determines financial recognition and treatment.

* Intelligence: Understands patterns and recommends appropriate actions.

* Analytics: Measures and interprets economic performance.

* Security: Determines and enforces permitted operations.

* Audit: Independently assesses evidence and controls.

* Automation: Coordinates when and how authorised workflows proceed.

* Reporting: Presents and distributes authoritative information.

Together, these components shall enable Vimbai to progress from conventional accounting software into continuous, autonomous, human-governed economic infrastructure.

The highest-priority implementation work is correcting execution identity, introducing durable intent before side effects, enforcing conditions and concurrency, implementing authoritative action receipts and establishing recovery without duplicate financial postings.

Automation must make Vimbai more autonomous without making its financial operations less trustworthy.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 083 implementation handoff reconciliation.** Scheduler intent has no automatic equipment, asset, inventory or accounting effects. See [operation contracts](../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Scheduling and stopping proposals do not recognize expense, refunds or losses. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** A scheduled reversal is an intent only, never evidence of posted financial effects. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Add versioned recurring invoice draft action without changing existing scheduled effects; due event never implies issuing, accounting recognition or external delivery. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Schedule day-close/report intent by policy version, exact occurrence and original identity; scheduler acceptance is not a durable close. Missing provider or hold means explicit pending or refusal, not fake completion. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 4 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Automation sequences work, Runtime owns admission/leases, and effect owners testify to accepted outcomes. Historical queued/completed display cannot replace owning receipt. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.


---

## Candidate 107: source-anchored implementation readiness

# Ownership

This file owns automation rule and dependency authority.

# Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

# Invariants

Observed pinned source `rust/crates/domains/automation/src/lib.rs:16` (`mod automations;`): Automation source root has a separate automation module in the current crate composition.

Revision 72 source evidence: Pinned source rust/crates/domains/automation/AUTOMATION-DESIGN.md (blob ddc339d1dfaad15b1b94989e4f9052ed4b577a0f): The pinned master describes durable occurrence, lease fencing, owner receipt reconciliation and stronger execution around an existing caller-owned engine.

Required behavior: Use versioned scoped capabilities and qualified typed owner receipts without turning Automation into a duplicate owner or external write dispatcher for arbitrary actions.

Revision 40 source observation at 2187ba166dcc (blob ddc339d1dfaad15b1b94989e4f9052ed4b577a0f): Automation contains both caller-owned Engine and stored automation rules.
Proposed protected behavior: Each approved rule revision snapshots typed dependencies, schedule and deterministic catch-up mode; rule approval never grants owner effect permissions.

Reconciliation rule: Master design catalog distinguishes registered automation record descriptors, execution observation records and planned module contracts; registry presence does not establish successful run or external effect.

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

File-specific proposed acceptance (NotRun): Synthetic task T is registered and proposed scheduler integration P is design-only; display T as existing metadata and P as unimplemented, with no execution evidence.

Proposed acceptance IDs RQ02, RQ03, RQ07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID. WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome. WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.


---

[Original pinned companion retained verbatim above.]

### Revision 72: Business execution evidence

Pinned source rust/crates/domains/automation/AUTOMATION-DESIGN.md (blob ddc339d1dfaad15b1b94989e4f9052ed4b577a0f): The pinned master describes durable occurrence, lease fencing, owner receipt reconciliation and stronger execution around an existing caller-owned engine.

Proposed: Use versioned scoped capabilities and qualified typed owner receipts without turning Automation into a duplicate owner or external write dispatcher for arbitrary actions.

Acceptance: WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID. WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome. WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.

### Revision 72: Durable business automation protocol

A schedule version pins calendar, timezone revision, fold/gap rules, misfire policy and resource budget. An occurrence is stable across replays and separate from worker attempts. Preserve both original scheduled time and resolved instant; coalescing must declare its eligible range and never merge separate protected effects without authorization. Use native Runtime and database mechanisms for real concurrency and fencing. A lease expiry makes the worker stale, but does not prove its owner action was never applied.

Persist durable scoped intent with original logical key and canonical material input digest before authorized dispatch to a registered business capability. Same key and digest returns prior outcome; same key and changed digest conflicts without disclosing protected input. Record the owner’s actual result independently of queue ACK, HTTP response, worker result, dashboard status and notifications. Retain pending/unknown dispatch when lookup or verified receipt is unavailable. Retry only under supported idempotency, current authorization and budget; cancellation may stop admission or signal a worker but cannot promise reversal of a committed effect.

Use simulated ports for preview; simulations never send notifications, create real approvals or invoke business writes. Preserve provisional offline intent and require fresh authority and original effect reconciliation after reconnect. Migration uses explicit version mappings and retired capability policies, qualified state verification, and prior evidence preservation. This handoff specifies deterministic business workflows only; it does not introduce arbitrary network actions.

## Rev163: Automation file-level implementation readiness

The pinned map contains 1,162 Rust paths. This overlay adds the remaining 1,061 colocated contracts and preserves original source and design content. [Acceptance and compatibility](AUTOMATION-ACCEPTANCE-163.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
