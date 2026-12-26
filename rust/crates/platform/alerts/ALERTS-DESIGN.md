**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI ALERTS

### Comprehensive platform architecture and engineering design specification

| Specification           | Definition                                                                         |
| ----------------------- | ---------------------------------------------------------------------------------- |
| Target directory        | rust/crates/platform/alerts/                                                       |
| Proposed document       | ALERTS-DESIGN.md                                                                   |
| Architectural layer     | Platform                                                                           |
| Target readiness        | D4 — implementation readiness                                                      |
| Implementation language | Safe Rust                                                                          |
| Architecture            | Offline-first, distributed, federated, sovereign                                   |
| Primary responsibility  | Alert management, condition evaluation, acknowledgement, escalation and resolution |
| Financial authority     | Ledger Core                                                                        |
| Deployment scope        | Individual offline devices through global distributed organisations                |

### PART I — ACTUAL REPOSITORY INSPECTION

### 1\. Verified repository structure

I accessed the actual Vimbai repository using the Repository Manager.

Verified commit: `d8a12ec767fe71a084d71ccd20ae7e1df97f757e`

[View the verified Alerts crate on GitHub](https://github.com/Benwellonedge28/Vimbai/tree/d8a12ec767fe71a084d71ccd20ae7e1df97f757e/rust/crates/platform/alerts)

The existing directory structure is:

```text
rust/crates/platform/alerts/
├── Cargo.toml
└── src/
    ├── alerts.rs
    └── lib.rs
```

| Existing file | Size         |
| ------------- | ------------ |
| Cargo.toml    | 361 bytes    |
| src/alerts.rs | 33,033 bytes |
| src/lib.rs    | 357 bytes    |
| Total         | 33,751 bytes |

The design shall expand this existing crate rather than introduce a separate Alerts V2 implementation.

### 2\. Existing package manifest

The actual `Cargo.toml` declares:

```toml
[package]
name = "vimbai_alerts"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Alerts service: the rules a Book watches and the alerts they raise."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The package name `vimbai_alerts` shall be preserved.

Both existing Rust source files enforce:

```rust
#![forbid(unsafe_code)]
```

### 3\. Existing persistent records

The crate currently defines two persistent record kinds:

```rust
pub const RULE: RecordKind =
    RecordKind::new("AlertRule", "OWNS_ALERT_RULE");

pub const ALERT: RecordKind =
    RecordKind::new("AlertRecord", "OWNS_ALERT");
```

These records must be preserved through a controlled migration.

### 4\. Existing public operations

| Function            | Current responsibility                       |
| ------------------- | -------------------------------------------- |
| set_alert_rule()    | Create an alert rule                         |
| alert_rules_held()  | List alert rules                             |
| rule_held()         | Retrieve a rule                              |
| replace_rule()      | Replace a rule's configuration               |
| remove_alert_rule() | Delete a rule                                |
| create_alert()      | Raise an alert directly                      |
| list_alerts()       | List and filter alerts                       |
| alert_held()        | Retrieve an alert                            |
| acknowledge_alert() | Acknowledge an alert                         |
| resolve_alert()     | Resolve an alert                             |
| dismiss_alert()     | Dismiss an alert                             |
| evaluate_data()     | Evaluate enabled rules against supplied data |
| trigger_rule()      | Trigger a rule directly                      |
| alerts_counted()    | Calculate alert statistics                   |

### 5\. Existing supported capabilities

| Classification       | Existing values                                          |
| -------------------- | -------------------------------------------------------- |
| Categories           | Fraud, compliance, financial, security, system, workflow |
| Severities           | Critical, high, medium, low, info                        |
| Statuses             | Active, acknowledged, resolved, dismissed                |
| Configured actions   | Notify, email, webhook, auto-resolve                     |
| Comparison operators | GT, GTE, LT, LTE, EQ, NEQ                                |
| Condition types      | Threshold, velocity pattern, deadline                    |

The existing threshold evaluation uses `vimbai_common::Money` rather than directly comparing binary floating-point values. This is a useful foundation for financial correctness, although general-purpose measurements should use appropriately typed quantities rather than treating every number as money.

### 6\. Verified implementation weaknesses

The following findings come from the actual `alerts.rs` implementation.

| Existing behaviour                                                    | Required improvement                          |
| --------------------------------------------------------------------- | --------------------------------------------- |
| Fixed six alert categories                                            | Extensible category registry                  |
| Fixed five severity levels                                            | Versioned severity policies                   |
| Rule names limited to 3–100 characters                                | Configurable validation policies              |
| Rule retrieval limited to 1,000                                       | Complete indexed pagination                   |
| Alert retrieval limited to 1,000                                      | Complete indexed pagination                   |
| Statistics calculated from at most 1,000 records                      | Accurate scoped aggregation                   |
| Default velocity threshold of 10                                      | Explicit configurable thresholds              |
| Velocity window fixed to a maximum of 60 minutes                      | Configurable temporal windows                 |
| Default deadline warning of seven days                                | Configurable deadline policies                |
| Explicit zero may be replaced by a default                            | Distinguish missing values from zero          |
| Unsupported conditions silently return false                          | Explicit invalid or indeterminate evaluation  |
| Rules can be saved without valid conditions                           | Validate before activation                    |
| Caller supplies source identity                                       | Authoritative producer evidence               |
| Caller supplies timestamps                                            | Trusted clock and temporal evidence           |
| Rule replacement has no explicit version guard                        | Optimistic concurrency and revision history   |
| Rule deletion removes its record                                      | Retirement and historical preservation        |
| Alert creation and trigger-count updates are separate writes          | Atomic or recoverable triggering              |
| Manual triggering bypasses enabled state and cooldown                 | Explicit privileged override policy           |
| Manual triggering does not update rule trigger statistics             | Consistent occurrence accounting              |
| Lifecycle operations ignore previous status                           | Validated state transitions                   |
| Dismissal records no dismissal timestamp                              | Complete transition evidence                  |
| Entire input data copied into alert metadata                          | Data minimisation                             |
| Configured actions are stored but not executed by this implementation | Authorised action-intent integration          |
| Active connection count always zero                                   | Obtain actual connection evidence from Events |
| Timestamp parsing implemented locally                                 | Shared validated time contracts               |
| No explicit trigger idempotency                                       | Duplicate-safe alert generation               |

### 7\. Existing test coverage

The source contains eight unit tests covering rule validation, thresholds, cooldowns, unsupported conditions, velocity patterns, deadlines, disabled-rule triggering, rule replacement, lifecycle operations and Book isolation.

Some tests deliberately preserve historical behaviour that should not become the permanent production contract.

For example, a test confirms that a disabled rule can still be triggered manually. Another confirms that a resolved alert can subsequently be dismissed without validating the transition.

These behaviours require deliberate compatibility migration rather than unquestioned preservation.

### PART II — ARCHITECTURAL RESPONSIBILITIES

### 8\. What Vimbai Alerts should become

Vimbai Alerts shall become the universal attention and exception management infrastructure of Vimbai.

It shall continuously evaluate authorised information, identify conditions requiring attention, raise meaningful alerts, manage their lifecycle and coordinate appropriate responses through other components.

The system must support:

* Financial and non-financial alerts.

* Continuous condition monitoring.

* Threshold, pattern and deadline alerts.

* Predictive and preventative warnings.

* Event-driven evaluation.

* Alert correlation and grouping.

* Alert deduplication.

* Escalation and assignment.

* Acknowledgement and resolution.

* Recurring and persistent conditions.

* Alert fatigue prevention.

* Offline alert processing.

* Distributed monitoring.

* Federated alert exchange.

* Historical analysis and independent verification.

* Configurable organisation-specific policies.

Adding a new domain, Book type, condition, alert category or delivery mechanism must not require rewriting the Alerts engine.

### 9\. Verified neighbouring platform components

The repository's platform directory contains, among others:

```text
rust/crates/platform/
├── access-control/
│   ├── abac/
│   └── rbac/
├── admin/
├── alerts/
├── books/
├── cache/
├── documents/
├── events/
├── identity/
├── integrations/
├── intelligence/
├── monetization/
├── notifications/
├── offline-sync/
└── tenancy/
```

These existing architectural boundaries must be respected.

### 10\. Cross-crate ownership

| Component       | Authoritative responsibility                          |
| --------------- | ----------------------------------------------------- |
| Alerts          | Conditions requiring attention and their lifecycle    |
| Events          | Event publication, distribution, streaming and replay |
| Notifications   | User communication and notification delivery          |
| Intelligence    | Reasoning, predictions and recommendations            |
| Ledger Core     | Authoritative financial commitments                   |
| Ledger Services | Ledger operation interfaces                           |
| Accounting      | Accounting recognition and financial interpretation   |
| Budgeting       | Budgets and budget variance calculations              |
| Risk            | Risk identification, assessment and scoring           |
| Compliance      | Regulatory obligations and compliance decisions       |
| Security        | Security policies and enforcement                     |
| Access Control  | RBAC and ABAC                                         |
| Identity        | Authenticated identities                              |
| Workflow        | Business process execution                            |
| Automation      | Automated business actions                            |
| Runtime         | Scheduling, workers and resource management           |
| Database        | Persistence and transaction guarantees                |
| Offline Sync    | Replication and synchronisation                       |
| Tenancy         | Tenant and organisation boundaries                    |
| Books           | Book capabilities and lifecycle                       |
| Monetization    | Commercial entitlements                               |
| Audit           | Independent assurance                                 |
| Common          | Shared foundational types                             |

The Alerts crate shall consume authoritative information from these components rather than reproduce their engines.

The precise dependency direction and paths of all domain components must be reconciled before implementation.

### 11\. Alerts versus Events versus Notifications

| Events                | Alerts                       | Notifications              |
| --------------------- | ---------------------------- | -------------------------- |
| Something happened    | Something requires attention | Someone should be informed |
| Event publication     | Condition evaluation         | Message delivery           |
| Stream subscription   | Alert rules                  | Communication preferences  |
| Event replay          | Alert recurrence             | Delivery retries           |
| Event acknowledgement | Human acknowledgement        | Delivery/read receipts     |
| Event routing         | Alert escalation             | Communication channels     |

For example:

Ledger Core

A financial transaction commits

Events

Distributes the committed transaction event

Budgeting

Determines the authoritative budget variance

### Alerts

Evaluates the variance policy and raises an alert

Notifications

Informs authorised users

An event is not automatically an alert, and an alert is not automatically a notification.

An alert may remain active even after every notification has been delivered successfully.

### PART III — ROOT DIRECTORY

### 12\. Proposed expanded crate

```text
rust/crates/platform/alerts/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── ALERTS-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── registry/
├── policies/
├── profiles/
├── templates/
├── fixtures/
├── locales/
├── docs/
│
├── src/
├── tests/
├── benches/
└── examples/
```

All structures below are proposed expansions, not claims that these files already exist.

### PART IV — FOUNDATION

### 13\. Shared alert foundations

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── alert_identity.rs
│   ├── rule_identity.rs
│   ├── occurrence_identity.rs
│   ├── evaluation_identity.rs
│   ├── escalation_identity.rs
│   ├── incident_reference.rs
│   ├── subject_reference.rs
│   ├── scope.rs
│   ├── provenance.rs
│   ├── version.rs
│   ├── time.rs
│   └── invariants.rs
│
├── model/
│   ├── mod.rs
│   ├── alert.rs
│   ├── alert_rule.rs
│   ├── alert_occurrence.rs
│   ├── alert_category.rs
│   ├── alert_severity.rs
│   ├── alert_status.rs
│   ├── alert_condition.rs
│   ├── alert_action.rs
│   ├── alert_context.rs
│   ├── alert_assignment.rs
│   ├── alert_evidence.rs
│   └── alert_receipt.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── rule_repository.rs
    ├── alert_repository.rs
    ├── observation_provider.rs
    ├── evaluation_provider.rs
    ├── clock_provider.rs
    ├── event_provider.rs
    ├── notification_provider.rs
    ├── action_provider.rs
    ├── authorisation_provider.rs
    ├── runtime_provider.rs
    └── operation_outcome.rs
```

Common shall remain authoritative for shared identifiers, monetary types and foundational primitives.

### PART V — ALERT REGISTRY

### 14\. Dynamic alert registration

```text
src/registry/
├── mod.rs
├── alert_registry.rs
├── alert_descriptor.rs
├── namespace.rs
├── registry_version.rs
│
├── registration/
│   ├── mod.rs
│   ├── category_registration.rs
│   ├── condition_registration.rs
│   ├── source_registration.rs
│   ├── severity_registration.rs
│   ├── action_registration.rs
│   └── registration_validation.rs
│
├── discovery/
│   ├── mod.rs
│   ├── category_discovery.rs
│   ├── condition_discovery.rs
│   ├── source_discovery.rs
│   ├── capability_discovery.rs
│   └── authorised_catalogue.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── deprecation.rs
    ├── retirement.rs
    └── compatibility.rs
```

The existing categories shall become initial registry entries rather than permanent limits.

### PART VI — ALERT CLASSIFICATION

### 15\. Extensible categories

```text
src/classification/
├── mod.rs
├── category.rs
├── category_registry.rs
├── category_hierarchy.rs
├── classification_context.rs
├── classification_policy.rs
├── classification_resolution.rs
└── classification_verification.rs
```

Proposed categories include:

| Category        | Example                                   |
| --------------- | ----------------------------------------- |
| Financial       | Insufficient available funds              |
| Accounting      | Unresolved reconciliation difference      |
| Budgeting       | Budget threshold exceeded                 |
| Treasury        | Liquidity requirement                     |
| Receivables     | Overdue customer invoice                  |
| Payables        | Supplier payment approaching              |
| Inventory       | Stock below configured level              |
| Assets          | Maintenance or impairment review required |
| Payroll         | Payroll approval outstanding              |
| Taxation        | Tax filing deadline approaching           |
| Compliance      | Regulatory obligation outstanding         |
| Fraud           | Authoritative suspicious activity signal  |
| Risk            | Exposure threshold exceeded               |
| Security        | Unauthorised access attempt               |
| Identity        | Verification evidence expiring            |
| Workflow        | Approval overdue                          |
| Operational     | Service unavailable                       |
| Infrastructure  | Storage capacity approaching limit        |
| Synchronisation | Device replication delayed                |
| Community       | Contribution deadline approaching         |
| Custom          | Organisation-defined condition            |

Alerts shall not calculate depreciation, liquidity, fraud probability, tax liability or other domain-specific values independently.

### PART VII — SEVERITY AND PRIORITY

### 16\. Configurable attention policies

```text
src/severity/
├── mod.rs
├── severity_definition.rs
├── severity_registry.rs
├── severity_policy.rs
├── severity_resolution.rs
├── severity_transition.rs
├── impact_binding.rs
├── urgency_binding.rs
└── severity_evidence.rs

src/priority/
├── mod.rs
├── priority_definition.rs
├── priority_policy.rs
├── priority_resolution.rs
├── deadline_priority.rs
├── assignment_priority.rs
├── escalation_priority.rs
├── fairness_binding.rs
└── starvation_prevention.rs
```

The existing five severity levels can remain default compatibility values.

CriticalImmediate attention required

HighSignificant condition requiring prompt action

MediumAttention required within applicable policy

LowLimited impact or early warning

InfoInformational awareness

Severity describes the significance of a condition. Priority determines the order in which attention or response is required.

Neither shall bypass authorisation or financial correctness.

### PART VIII — ALERT RULES

### 17\. Expansion of existing rule management

```text
src/rules/
├── mod.rs
├── rule.rs
├── rule_definition.rs
├── rule_context.rs
├── rule_revision.rs
├── rule_registry.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── create.rs
│   ├── validate.rs
│   ├── approve.rs
│   ├── activate.rs
│   ├── pause.rs
│   ├── resume.rs
│   ├── revise.rs
│   ├── disable.rs
│   ├── retire.rs
│   └── archive.rs
│
├── configuration/
│   ├── mod.rs
│   ├── condition_configuration.rs
│   ├── severity_configuration.rs
│   ├── action_configuration.rs
│   ├── cooldown_configuration.rs
│   ├── scope_configuration.rs
│   └── schedule_configuration.rs
│
├── governance/
│   ├── mod.rs
│   ├── rule_ownership.rs
│   ├── rule_approval_binding.rs
│   ├── mandatory_rule.rs
│   ├── rule_inheritance.rs
│   ├── rule_override.rs
│   └── rule_change_history.rs
│
└── validation/
    ├── mod.rs
    ├── definition_validation.rs
    ├── condition_validation.rs
    ├── source_validation.rs
    ├── action_validation.rs
    ├── scope_validation.rs
    └── activation_validation.rs
```

Rules must be versioned.

Editing a rule must not change the historical meaning of alerts generated under an earlier revision.

Mandatory security or compliance rules must not be disabled by unauthorised users.

### PART IX — CONDITION ENGINE

### 18\. Universal condition evaluation

```text
src/conditions/
├── mod.rs
├── condition.rs
├── condition_descriptor.rs
├── condition_context.rs
├── condition_registry.rs
├── condition_result.rs
│
├── threshold/
│   ├── mod.rs
│   ├── absolute_threshold.rs
│   ├── relative_threshold.rs
│   ├── percentage_threshold.rs
│   ├── range_threshold.rs
│   ├── dynamic_threshold_binding.rs
│   ├── threshold_crossing.rs
│   └── threshold_evaluation.rs
│
├── comparison/
│   ├── mod.rs
│   ├── comparison_operator.rs
│   ├── equality.rs
│   ├── inequality.rs
│   ├── ordered_comparison.rs
│   ├── membership_comparison.rs
│   ├── unit_validation.rs
│   └── comparison_evaluation.rs
│
├── logical/
│   ├── mod.rs
│   ├── conjunction.rs
│   ├── disjunction.rs
│   ├── negation.rs
│   ├── nested_condition.rs
│   └── logical_evaluation.rs
│
├── state/
│   ├── mod.rs
│   ├── state_condition.rs
│   ├── state_transition.rs
│   ├── persistent_state.rs
│   ├── missing_state.rs
│   └── state_evaluation.rs
│
├── temporal/
│   ├── mod.rs
│   ├── deadline.rs
│   ├── overdue.rs
│   ├── duration.rs
│   ├── inactivity.rs
│   ├── recurrence.rs
│   ├── temporal_window.rs
│   └── temporal_evaluation.rs
│
├── patterns/
│   ├── mod.rs
│   ├── velocity.rs
│   ├── frequency.rs
│   ├── repetition.rs
│   ├── sequence.rs
│   ├── absence.rs
│   ├── occurrence_count.rs
│   └── pattern_evaluation.rs
│
├── aggregate/
│   ├── mod.rs
│   ├── aggregate_reference.rs
│   ├── count_condition.rs
│   ├── sum_condition.rs
│   ├── average_condition.rs
│   ├── rate_condition.rs
│   └── aggregate_evaluation.rs
│
└── external/
    ├── mod.rs
    ├── authoritative_signal.rs
    ├── risk_signal_binding.rs
    ├── intelligence_signal_binding.rs
    ├── compliance_signal_binding.rs
    └── external_condition_contract.rs
```

General-purpose statistical and financial calculations shall remain in their authoritative components.

Alerts may maintain the minimal evaluation state required for its own condition windows and occurrence detection.

### 19\. Evaluation outcomes

The existing Boolean-only evaluation must be expanded.

| Outcome        | Meaning                                              |
| -------------- | ---------------------------------------------------- |
| Matched        | The condition is satisfied                           |
| Not matched    | Valid evidence shows the condition is not satisfied  |
| Indeterminate  | Available evidence is insufficient                   |
| Invalid        | The rule or input is malformed                       |
| Deferred       | Evaluation must wait for an applicable dependency    |
| Suppressed     | Condition matched, but policy suppresses a new alert |
| Not applicable | Rule does not apply to the observation               |

Missing financial data must not silently become zero.

Missing evidence must not be interpreted as proof that everything is safe.

### PART X — RULE EXPRESSIONS

### 20\. Safe configurable expressions

```text
src/expressions/
├── mod.rs
├── expression.rs
├── expression_schema.rs
├── expression_parser.rs
├── expression_validator.rs
├── expression_type_checker.rs
├── expression_compiler.rs
├── expression_evaluator.rs
├── expression_budget.rs
├── expression_explanation.rs
├── expression_version.rs
└── expression_verification.rs
```

Where a shared expression engine exists, Alerts must reuse it.

Expressions must not execute arbitrary system commands, access unauthorised records or consume unlimited resources.

### PART XI — OBSERVATIONS

### 21\. Authoritative monitoring inputs

```text
src/observations/
├── mod.rs
├── observation.rs
├── observation_identity.rs
├── observation_context.rs
├── observation_source.rs
│
├── ingestion/
│   ├── mod.rs
│   ├── event_observation.rs
│   ├── snapshot_observation.rs
│   ├── scheduled_observation.rs
│   ├── manual_observation.rs
│   └── observation_validation.rs
│
├── quality/
│   ├── mod.rs
│   ├── observation_freshness.rs
│   ├── observation_completeness.rs
│   ├── observation_provenance.rs
│   ├── observation_confidence.rs
│   └── observation_uncertainty.rs
│
└── resolution/
    ├── mod.rs
    ├── source_resolution.rs
    ├── field_resolution.rs
    ├── unit_resolution.rs
    └── observation_receipt.rs
```

A caller-supplied value labelled `ledger` must not automatically be trusted as an authoritative ledger observation.

Producer identity and evidence must be validated.

### PART XII — EVALUATION

### 22\. Continuous rule evaluation

```text
src/evaluation/
├── mod.rs
├── evaluation_request.rs
├── evaluation_context.rs
├── evaluation_result.rs
├── evaluation_receipt.rs
│
├── selection/
│   ├── mod.rs
│   ├── applicable_rules.rs
│   ├── enabled_rules.rs
│   ├── indexed_rule_selection.rs
│   ├── dependency_selection.rs
│   └── scope_selection.rs
│
├── execution/
│   ├── mod.rs
│   ├── single_evaluation.rs
│   ├── batch_evaluation.rs
│   ├── incremental_evaluation.rs
│   ├── continuous_evaluation.rs
│   ├── scheduled_evaluation.rs
│   └── historical_evaluation.rs
│
├── state/
│   ├── mod.rs
│   ├── evaluation_state.rs
│   ├── evaluation_checkpoint.rs
│   ├── evaluation_window.rs
│   ├── evaluation_watermark.rs
│   └── evaluation_recovery.rs
│
└── explanation/
    ├── mod.rs
    ├── condition_explanation.rs
    ├── matched_evidence.rs
    ├── missing_evidence.rs
    ├── decision_trace.rs
    └── evaluation_summary.rs
```

The engine must evaluate only relevant rules when possible rather than scan every rule for every transaction.

### PART XIII — ALERT GENERATION

### 23\. Durable alert creation

```text
src/generation/
├── mod.rs
├── generation_request.rs
├── generation_context.rs
├── generation_policy.rs
│
├── sources/
│   ├── mod.rs
│   ├── rule_generated_alert.rs
│   ├── domain_generated_alert.rs
│   ├── manually_generated_alert.rs
│   ├── predictive_alert.rs
│   └── system_generated_alert.rs
│
├── triggering/
│   ├── mod.rs
│   ├── trigger_request.rs
│   ├── trigger_identity.rs
│   ├── trigger_validation.rs
│   ├── trigger_authorisation.rs
│   ├── trigger_override.rs
│   └── trigger_receipt.rs
│
└── commitment/
    ├── mod.rs
    ├── alert_creation.rs
    ├── occurrence_commitment.rs
    ├── rule_statistics_update.rs
    ├── publication_intent_binding.rs
    └── generation_reconciliation.rs
```

Alert creation, occurrence recording and required rule-state updates must be atomic where the storage boundary permits.

Otherwise, a recoverable operation protocol must prevent duplicate alerts and inconsistent trigger statistics.

### PART XIV — ALERT LIFECYCLE

### 24\. Validated state transitions

```text
src/lifecycle/
├── mod.rs
├── alert_state.rs
├── lifecycle_policy.rs
├── state_transition.rs
├── transition_guard.rs
├── transition_history.rs
├── activation.rs
├── acknowledgement.rs
├── assignment.rs
├── investigation_binding.rs
├── resolution.rs
├── dismissal.rs
├── reopening.rs
├── expiration.rs
├── archival.rs
└── lifecycle_verification.rs
```

Condition detected

Active alert

Acknowledged

Under review / investigation

Resolved

Dismissed with reason

Archived according to policy

Illustrative lifecycle. Authorised reopening and direct resolution may be permitted by policy.

### 25\. Independent lifecycle dimensions

A single status field should not represent every aspect of an alert.

| Dimension       | Example states                           |
| --------------- | ---------------------------------------- |
| Condition       | Present, cleared, unknown                |
| Attention       | Unacknowledged, acknowledged             |
| Assignment      | Unassigned, assigned                     |
| Investigation   | Pending, under review, completed         |
| Resolution      | Open, resolved, dismissed                |
| Escalation      | None, pending, escalated                 |
| Notification    | Pending, delivered, failed               |
| Synchronisation | Local, pending, synchronised, conflicted |

Acknowledging an alert does not mean that the underlying condition has been corrected.

### PART XV — OCCURRENCES AND RECURRENCE

### 26\. Repeated condition management

```text
src/occurrences/
├── mod.rs
├── occurrence.rs
├── occurrence_identity.rs
├── occurrence_history.rs
├── occurrence_counter.rs
├── first_occurrence.rs
├── latest_occurrence.rs
├── recurring_occurrence.rs
├── persistent_occurrence.rs
├── occurrence_reconciliation.rs
└── occurrence_evidence.rs

src/recurrence/
├── mod.rs
├── recurrence_policy.rs
├── recurrence_window.rs
├── recurrence_detection.rs
├── recurrence_grouping.rs
├── recurrence_escalation.rs
├── recurrence_reopening.rs
└── recurrence_statistics.rs
```

A condition that remains present for several hours should not necessarily create thousands of identical alerts.

The system should support one alert with multiple recorded occurrences.

### PART XVI — DEDUPLICATION

### 27\. Duplicate-safe alert processing

```text
src/deduplication/
├── mod.rs
├── deduplication_key.rs
├── deduplication_policy.rs
├── condition_fingerprint.rs
├── observation_fingerprint.rs
├── duplicate_occurrence.rs
├── duplicate_alert.rs
├── deduplication_window.rs
├── durable_deduplication.rs
├── conflicting_duplicate.rs
└── deduplication_verification.rs
```

Deduplication must distinguish:

* Repeated delivery of the same event.

* Repeated evaluation of the same observation.

* A continuing condition.

* A genuinely new occurrence.

* A previously resolved condition that has returned.

Different financial transactions must not be merged merely because their amounts are identical.

### PART XVII — COOLDOWNS AND HYSTERESIS

### 28\. Prevent unstable alert behaviour

```text
src/cooldown/
├── mod.rs
├── cooldown_policy.rs
├── cooldown_scope.rs
├── cooldown_state.rs
├── cooldown_evaluation.rs
├── cooldown_expiration.rs
├── cooldown_override.rs
└── cooldown_recovery.rs

src/hysteresis/
├── mod.rs
├── hysteresis_policy.rs
├── activation_threshold.rs
├── clearance_threshold.rs
├── stability_window.rs
├── flapping_detection.rs
├── sustained_condition.rs
└── hysteresis_evaluation.rs
```

For example, an alert could activate when available funds fall below $100 but clear only when funds recover above $120.

### Illustrative threshold and recovery policy

Available funds

### $85

### Activation condition met

Example values only. Thresholds are configured by policy, not hardcoded in the engine.

This prevents repeated activation and resolution when a value fluctuates around one threshold.

### PART XVIII — SUPPRESSION AND MAINTENANCE

### 29\. Alert fatigue prevention

```text
src/suppression/
├── mod.rs
├── suppression_policy.rs
├── suppression_rule.rs
├── suppression_context.rs
├── suppression_reason.rs
├── suppression_window.rs
├── suppression_authorisation.rs
├── suppression_expiration.rs
├── suppressed_occurrence.rs
└── suppression_history.rs

src/maintenance/
├── mod.rs
├── maintenance_window_binding.rs
├── planned_outage_binding.rs
├── maintenance_suppression.rs
├── maintenance_exception.rs
├── maintenance_expiration.rs
└── post_maintenance_evaluation.rs
```

Suppression shall not erase evidence that a condition occurred.

Mandatory alerts may be protected against suppression according to applicable security and compliance policies.

### PART XIX — CORRELATION AND GROUPING

### 30\. Related alert management

```text
src/correlation/
├── mod.rs
├── correlation_context.rs
├── correlation_key.rs
├── causal_reference.rs
├── related_alert.rs
├── related_event.rs
├── related_subject.rs
├── correlation_policy.rs
├── correlation_evidence.rs
└── correlation_verification.rs

src/grouping/
├── mod.rs
├── alert_group.rs
├── group_identity.rs
├── grouping_policy.rs
├── subject_grouping.rs
├── source_grouping.rs
├── temporal_grouping.rs
├── hierarchical_grouping.rs
├── group_severity.rs
├── group_lifecycle.rs
└── group_statistics.rs
```

For example, a database outage may cause delayed synchronisation, failed reporting updates and unavailable dashboards.

Alerts should be able to group these related conditions without falsely claiming that it has independently established their root cause.

Intelligence or Runtime may supply root-cause evidence.

### PART XX — ESCALATION

### 31\. Configurable escalation policies

```text
src/escalation/
├── mod.rs
├── escalation_policy.rs
├── escalation_plan.rs
├── escalation_context.rs
├── escalation_level.rs
│
├── conditions/
│   ├── mod.rs
│   ├── acknowledgement_timeout.rs
│   ├── resolution_timeout.rs
│   ├── severity_increase.rs
│   ├── repeated_occurrence.rs
│   └── persistent_condition.rs
│
├── routing/
│   ├── mod.rs
│   ├── responsible_party_binding.rs
│   ├── organisational_hierarchy_binding.rs
│   ├── delegation_binding.rs
│   ├── availability_binding.rs
│   └── escalation_destination.rs
│
└── lifecycle/
    ├── mod.rs
    ├── schedule.rs
    ├── activate.rs
    ├── advance.rs
    ├── pause.rs
    ├── cancel.rs
    ├── complete.rs
    └── escalation_history.rs
```

Example enterprise escalation policy

* Responsible officer — Initial alert assignment.

* Department supervisor — If acknowledgement deadline expires.

* Department manager — If the condition remains unresolved.

* Executive or authorised oversight officer — If the applicable escalation policy requires further attention.

Actual recipients, deadlines and escalation levels shall be configurable.

Alerts must not duplicate the organisation hierarchy or employee directory.

### PART XXI — ASSIGNMENT

### 32\. Responsibility management

```text
src/assignment/
├── mod.rs
├── assignment.rs
├── assignment_policy.rs
├── assignment_context.rs
├── responsible_subject.rs
├── responsible_role_binding.rs
├── team_binding.rs
├── assignment_resolution.rs
├── assignment_acceptance.rs
├── reassignment.rs
├── delegation_binding.rs
├── unassigned_alert.rs
├── assignment_history.rs
└── assignment_verification.rs
```

Assignment must not grant access to information that the assigned individual is otherwise unauthorised to see.

### PART XXII — ACKNOWLEDGEMENT

### 33\. Human and service acknowledgement

```text
src/acknowledgements/
├── mod.rs
├── acknowledgement.rs
├── acknowledgement_policy.rs
├── acknowledgement_context.rs
├── acknowledgement_authorisation.rs
├── individual_acknowledgement.rs
├── group_acknowledgement.rs
├── service_acknowledgement.rs
├── acknowledgement_deadline.rs
├── acknowledgement_history.rs
└── acknowledgement_receipt.rs
```

A notification delivery receipt, an Events consumer acknowledgement and an alert acknowledgement are different facts.

They must remain distinguishable.

### PART XXIII — RESOLUTION

### 34\. Evidence-based alert resolution

```text
src/resolution/
├── mod.rs
├── resolution_request.rs
├── resolution_policy.rs
├── resolution_context.rs
├── resolution_reason.rs
│
├── manual/
│   ├── mod.rs
│   ├── manual_resolution.rs
│   ├── resolution_authorisation.rs
│   └── resolution_evidence.rs
│
├── automatic/
│   ├── mod.rs
│   ├── clearance_detection.rs
│   ├── automatic_resolution.rs
│   ├── stability_verification.rs
│   └── automatic_resolution_guard.rs
│
└── verification/
    ├── mod.rs
    ├── condition_reassessment.rs
    ├── authoritative_receipt_binding.rs
    ├── resolution_validation.rs
    └── resolution_receipt.rs
```

An automatically resolved alert must have sufficient evidence that its resolution policy has been satisfied.

Closing an alert must never fabricate a financial correction or regulatory compliance outcome.

### PART XXIV — DISMISSAL AND FALSE POSITIVES

### 35\. Controlled dismissal

```text
src/dismissal/
├── mod.rs
├── dismissal_request.rs
├── dismissal_reason.rs
├── dismissal_policy.rs
├── dismissal_authorisation.rs
├── dismissal_evidence.rs
├── false_positive.rs
├── duplicate_alert_binding.rs
├── dismissal_history.rs
└── dismissal_receipt.rs

src/feedback/
├── mod.rs
├── alert_feedback.rs
├── relevance_feedback.rs
├── false_positive_feedback.rs
├── missed_condition_feedback.rs
├── rule_quality_feedback.rs
├── intelligence_feedback_binding.rs
└── feedback_history.rs
```

False-positive feedback may be supplied to Intelligence or rule administrators.

It must not automatically weaken mandatory controls.

### PART XXV — DEADLINES AND ATTENTION WINDOWS

### 36\. Temporal alert management

```text
src/deadlines/
├── mod.rs
├── deadline_reference.rs
├── deadline_policy.rs
├── approaching_deadline.rs
├── overdue_condition.rs
├── missed_deadline.rs
├── recurring_deadline.rs
├── business_calendar_binding.rs
├── timezone_binding.rs
├── deadline_evaluation.rs
└── deadline_recovery.rs

src/attention_windows/
├── mod.rs
├── attention_window.rs
├── acknowledgement_target.rs
├── resolution_target.rs
├── response_deadline.rs
├── target_breach.rs
├── pause_policy.rs
└── target_statistics.rs
```

The existing seven-day warning default must become an explicit policy.

Taxation, Compliance, Payables and other domains remain authoritative for their actual obligation deadlines.

Alerts monitors those deadlines.

### PART XXVI — ALERT ACTIONS

### 37\. Authorised response intents

```text
src/actions/
├── mod.rs
├── action_descriptor.rs
├── action_registry.rs
├── action_intent.rs
├── action_policy.rs
│
├── bindings/
│   ├── mod.rs
│   ├── notification_binding.rs
│   ├── email_notification_binding.rs
│   ├── webhook_binding.rs
│   ├── workflow_binding.rs
│   ├── automation_binding.rs
│   ├── incident_binding.rs
│   └── resolution_binding.rs
│
├── protection/
│   ├── mod.rs
│   ├── action_authorisation.rs
│   ├── action_idempotency.rs
│   ├── action_scope_guard.rs
│   ├── action_loop_guard.rs
│   └── action_approval_binding.rs
│
└── outcomes/
    ├── mod.rs
    ├── pending_action.rs
    ├── accepted_action.rs
    ├── completed_action.rs
    ├── failed_action.rs
    ├── uncertain_action.rs
    └── action_receipt.rs
```

The existing `notify`, `email`, `webhook` and `auto_resolve` actions shall be migrated into explicit response contracts.

Alerts requests appropriate actions. It does not become an email sender, webhook transport, payment processor or workflow engine.

### PART XXVII — EVENTS INTEGRATION

### 38\. Event-driven monitoring

```text
src/event_binding/
├── mod.rs
├── event_subscription_binding.rs
├── event_observation_mapping.rs
├── event_schema_binding.rs
├── event_provenance_binding.rs
├── event_checkpoint_binding.rs
├── event_replay_binding.rs
├── event_deduplication_binding.rs
├── alert_publication_binding.rs
└── event_reconciliation.rs
```

The existing Events crate shall provide event distribution.

Alerts shall not introduce another event broker, WebSocket hub, durable stream engine or subscription transport.

### 39\. Alert-owned event catalogue

```text
src/events/
├── mod.rs
├── rule_created.rs
├── rule_revised.rs
├── rule_activated.rs
├── rule_retired.rs
├── condition_detected.rs
├── alert_raised.rs
├── occurrence_recorded.rs
├── alert_acknowledged.rs
├── alert_assigned.rs
├── alert_escalated.rs
├── alert_suppressed.rs
├── alert_resolved.rs
├── alert_dismissed.rs
├── alert_reopened.rs
└── publication_binding.rs
```

Example event types:

```text
alerts.rule.created
alerts.rule.revised
alerts.condition.detected
alerts.alert.raised
alerts.alert.acknowledged
alerts.alert.escalated
alerts.alert.resolved
alerts.alert.reopened
```

The Alerts crate owns the meaning of these events. Events owns their distribution.

### PART XXVIII — NOTIFICATIONS INTEGRATION

### 40\. Communication requests

```text
src/notification_binding/
├── mod.rs
├── alert_notification_request.rs
├── recipient_reference.rs
├── notification_template_reference.rs
├── notification_priority_binding.rs
├── notification_preference_binding.rs
├── notification_grouping_binding.rs
├── reminder_notification_binding.rs
├── escalation_notification_binding.rs
├── notification_receipt.rs
└── notification_reconciliation.rs
```

Notifications shall remain responsible for communication channels, delivery preferences and delivery attempts.

Alerts shall retain the authoritative condition and attention lifecycle even if notifications fail.

### PART XXIX — FINANCIAL ALERTS

### 41\. Financial domain bindings

```text
src/financial/
├── mod.rs
├── financial_alert_context.rs
├── financial_observation.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_commitment_binding.rs
│   ├── ledger_sequence_binding.rs
│   ├── ledger_exception_binding.rs
│   └── ledger_evidence_reference.rs
│
├── accounting/
│   ├── mod.rs
│   ├── reconciliation_signal.rs
│   ├── accounting_exception.rs
│   ├── balance_observation.rs
│   └── reporting_freshness_binding.rs
│
├── monetary/
│   ├── mod.rs
│   ├── money_binding.rs
│   ├── currency_validation.rs
│   ├── monetary_threshold.rs
│   ├── exchange_rate_binding.rs
│   └── monetary_comparison.rs
│
└── obligations/
    ├── mod.rs
    ├── payable_observation.rs
    ├── receivable_observation.rs
    ├── liquidity_observation.rs
    ├── budget_observation.rs
    └── obligation_deadline_binding.rs
```

### 42\. Financial correctness requirements

Alerts must:

* Reuse `vimbai_common::Money`.

* Preserve Vimbai's six-decimal monetary wire policy.

* Avoid binary floating-point comparisons for authoritative money.

* Reject incompatible currency comparisons unless an authorised conversion is available.

* Distinguish committed, pending, estimated and provisional financial information.

* Preserve references to authoritative financial evidence.

* Never create or modify journal entries directly.

A financial alert is not a financial transaction.

### PART XXX — RISK AND FRAUD

### 43\. Authoritative risk signals

```text
src/risk_binding/
├── mod.rs
├── risk_observation.rs
├── risk_assessment_reference.rs
├── exposure_signal.rs
├── risk_threshold_binding.rs
├── risk_severity_binding.rs
├── risk_freshness.rs
└── risk_evidence.rs

src/fraud_binding/
├── mod.rs
├── fraud_signal.rs
├── suspicious_activity_reference.rs
├── fraud_assessment_reference.rs
├── transaction_velocity_binding.rs
├── anomaly_reference.rs
├── fraud_severity_binding.rs
└── fraud_evidence.rs
```

Alerts must not implement an independent fraud scoring engine.

A suspicious activity alert must not be presented as proof that fraud has occurred.

### PART XXXI — INTELLIGENCE INTEGRATION

### 44\. Predictive and preventative alerts

```text
src/intelligence_binding/
├── mod.rs
├── prediction_reference.rs
├── anomaly_signal.rs
├── forecast_signal.rs
├── recommendation_reference.rs
├── confidence_binding.rs
├── explanation_binding.rs
├── prediction_freshness.rs
├── predictive_condition.rs
├── preventative_alert.rs
└── intelligence_feedback.rs
```

Vimbai Alerts should support predictive warnings such as:

| Authoritative prediction                | Possible alert            |
| --------------------------------------- | ------------------------- |
| Forecast cash shortage                  | Future liquidity warning  |
| Expected stock depletion                | Replenishment attention   |
| Expected budget overrun                 | Preventative budget alert |
| Unusual transaction pattern             | Review requested          |
| Predicted infrastructure capacity issue | Capacity warning          |
| Expected late obligation                | Deadline risk alert       |

Intelligence produces the prediction. Alerts determines whether it requires attention under an applicable policy.

### PART XXXII — COMPLIANCE AND SECURITY SIGNALS

### 45\. Regulatory and security monitoring

```text
src/compliance_binding/
├── mod.rs
├── obligation_reference.rs
├── compliance_deadline.rs
├── compliance_breach_signal.rs
├── regulatory_change_signal.rs
├── mandatory_alert_binding.rs
└── compliance_evidence.rs

src/security_binding/
├── mod.rs
├── security_signal.rs
├── access_violation_signal.rs
├── credential_expiry_signal.rs
├── policy_violation_signal.rs
├── suspicious_session_signal.rs
├── security_incident_reference.rs
└── security_evidence.rs
```

Alerts must not implement regulatory interpretation, authentication, access enforcement or security incident response engines.

### PART XXXIII — SECURITY ENFORCEMENT

### 46\. Zero-trust alert infrastructure

```text
src/security/
├── mod.rs
├── alert_security_context.rs
├── authenticated_source_binding.rs
├── trusted_actor_binding.rs
│
├── authorisation/
│   ├── mod.rs
│   ├── rule_authorisation.rs
│   ├── evaluation_authorisation.rs
│   ├── alert_creation_authorisation.rs
│   ├── acknowledgement_authorisation.rs
│   ├── resolution_authorisation.rs
│   ├── suppression_authorisation.rs
│   └── escalation_authorisation.rs
│
├── controls/
│   ├── mod.rs
│   ├── rbac_binding.rs
│   ├── abac_binding.rs
│   ├── cross_scope_guard.rs
│   ├── source_impersonation_guard.rs
│   ├── mandatory_rule_guard.rs
│   ├── privilege_override_guard.rs
│   └── replay_guard.rs
│
└── protection/
    ├── mod.rs
    ├── encryption_binding.rs
    ├── integrity_binding.rs
    ├── signature_binding.rs
    ├── secret_reference_binding.rs
    └── security_evidence.rs
```

The crate must consume authoritative security decisions rather than establish another RBAC or ABAC implementation.

### PART XXXIV — PRIVACY

### 47\. Confidential alert information

```text
src/privacy/
├── mod.rs
├── alert_data_classification.rs
├── metadata_minimisation.rs
├── sensitive_field_binding.rs
├── authorised_projection.rs
├── disclosure_policy_binding.rs
├── redaction_binding.rs
├── pseudonymisation_binding.rs
├── retention_binding.rs
├── legal_hold_binding.rs
└── privacy_evidence.rs
```

The current implementation copies entire input payloads into alert metadata.

Production Alerts should instead retain necessary evidence references and explicitly authorised information.

A notification about payroll should not expose confidential employee salaries to unauthorised recipients.

### PART XXXV — TENANT AND BOOK ISOLATION

### 48\. Multi-organisation boundaries

```text
src/isolation/
├── mod.rs
├── isolation_context.rs
├── tenant_scope_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── personal_scope_binding.rs
├── platform_scope_binding.rs
├── scoped_rule_repository.rs
├── scoped_alert_repository.rs
├── scoped_evaluation_state.rs
├── scoped_statistics.rs
├── resource_isolation_binding.rs
└── isolation_verification.rs
```

Rules belonging to one organisation must not evaluate another organisation's data without explicit authorised federation.

An alert storm in one organisation must not bring the entire Vimbai installation down.

### PART XXXVI — CONCURRENCY AND IDEMPOTENCY

### 49\. Concurrent alert operations

```text
src/concurrency/
├── mod.rs
├── expected_version.rs
├── rule_revision_guard.rs
├── evaluation_claim.rs
├── occurrence_commit_guard.rs
├── trigger_counter_guard.rs
├── lifecycle_transition_guard.rs
├── assignment_guard.rs
├── escalation_guard.rs
├── cooldown_guard.rs
├── fencing_binding.rs
├── conflict_resolution.rs
└── concurrency_verification.rs

src/idempotency/
├── mod.rs
├── idempotency_key.rs
├── observation_idempotency.rs
├── evaluation_idempotency.rs
├── generation_idempotency.rs
├── transition_idempotency.rs
├── escalation_idempotency.rs
├── action_idempotency.rs
├── conflicting_request.rs
└── idempotency_verification.rs
```

| Concurrent scenario                                 | Required guarantee                              |
| --------------------------------------------------- | ----------------------------------------------- |
| Two workers evaluate the same event                 | No duplicate logical alert                      |
| Concurrent rule updates                             | No silent lost revision                         |
| Alert resolved while another worker acknowledges it | Valid lifecycle outcome                         |
| Two workers escalate the same alert                 | No duplicate escalation effect                  |
| Rule disabled during evaluation                     | Defined version and activation semantics        |
| Crash after alert creation                          | Recover occurrence and action state             |
| Event replay                                        | No unintended repeated alert or business action |

### PART XXXVII — OFFLINE-FIRST ALERTS

### 50\. Local monitoring

```text
src/offline/
├── mod.rs
├── offline_alert_context.rs
├── local_rule_registry.rs
├── local_observation.rs
├── local_evaluation.rs
├── local_alert_generation.rs
├── local_acknowledgement.rs
├── local_resolution.rs
├── offline_deadline_monitoring.rs
├── deferred_notification.rs
├── deferred_escalation.rs
├── provisional_observation.rs
├── offline_authority_binding.rs
├── synchronisation_binding.rs
└── reconnect_reconciliation.rs
```

Vimbai must continue monitoring locally available information without internet access.

An offline device may raise a local low-funds alert based on its authoritative local records.

However, it must not claim that remote balances, remote security states or external obligations have been verified when those sources are unavailable.

### PART XXXVIII — DISTRIBUTED ALERTS

### 51\. Multi-node evaluation

```text
src/distributed/
├── mod.rs
├── distributed_alert_context.rs
├── evaluation_partition.rs
├── evaluation_authority.rs
│
├── coordination/
│   ├── mod.rs
│   ├── worker_assignment_binding.rs
│   ├── partition_ownership_binding.rs
│   ├── lease_binding.rs
│   ├── fencing_binding.rs
│   └── authority_transfer.rs
│
├── continuity/
│   ├── mod.rs
│   ├── distributed_checkpoint.rs
│   ├── evaluation_watermark.rs
│   ├── delayed_observation.rs
│   ├── network_partition.rs
│   └── distributed_reconciliation.rs
│
└── verification/
    ├── mod.rs
    ├── duplicate_evaluation_guard.rs
    ├── authority_verification.rs
    └── distributed_verification.rs
```

Runtime owns worker placement and infrastructure coordination.

Alerts owns the correctness of distributed condition evaluation.

### PART XXXIX — FEDERATION

### 52\. Independent installations

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── federated_alert_reference.rs
├── federated_source.rs
├── exchange_agreement_binding.rs
├── inbound_alert_signal.rs
├── outbound_alert_signal.rs
├── origin_verification.rs
├── disclosure_validation.rs
├── namespace_collision_guard.rs
├── forwarding_loop_guard.rs
├── federation_checkpoint.rs
└── federation_reconciliation.rs
```

A multinational organisation may receive authorised alerts from independently operated subsidiaries without requiring unrestricted access to their underlying financial records.

Events and Offline Sync shall provide applicable exchange infrastructure.

### PART XL — ALERT STORMS AND RESOURCE MANAGEMENT

### 53\. Large-scale attention management

```text
src/backpressure/
├── mod.rs
├── alert_pressure.rs
├── evaluation_pressure.rs
├── alert_storm_detection.rs
├── occurrence_coalescing.rs
├── evaluation_batching.rs
├── queue_budget_binding.rs
├── admission_control_binding.rs
├── scoped_throttling.rs
├── overflow_policy.rs
└── pressure_recovery.rs

src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── evaluation_workload.rs
├── deadline_workload.rs
├── escalation_workload.rs
├── reconciliation_workload.rs
├── retention_workload.rs
├── resource_requirements.rs
├── checkpoint_contract.rs
├── cancellation_contract.rs
└── runtime_binding.rs
```

The crate shall support:

* Indexed rule selection.

* Incremental condition evaluation.

* Bounded queues.

* Streaming observations.

* Adaptive batching.

* Alert coalescing.

* Configurable resource budgets.

* Tenant-specific workload isolation.

Resource limits must be configurable and must not silently omit mandatory conditions.

### PART XLI — RESILIENCE AND RECOVERY

### 54\. Failure isolation

```text
src/resilience/
├── mod.rs
├── failure_classification.rs
├── degraded_evaluation.rs
├── observation_unavailable.rs
├── notification_unavailable.rs
├── local_continuity.rs
├── dependency_health_binding.rs
├── retry_policy_binding.rs
├── circuit_breaker_binding.rs
├── bulkhead_binding.rs
└── resilience_verification.rs

src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
├── interrupted_evaluation.rs
├── incomplete_alert_generation.rs
├── inconsistent_trigger_counter.rs
├── expired_evaluation_claim.rs
├── missed_deadline_recovery.rs
├── missed_escalation_recovery.rs
├── pending_action_recovery.rs
├── uncertain_action_reconciliation.rs
├── checkpoint_recovery.rs
└── recovery_verification.rs
```

| Failure                        | Required behaviour                                |
| ------------------------------ | ------------------------------------------------- |
| Events unavailable             | Recover monitoring from authoritative checkpoints |
| Notifications unavailable      | Preserve active alerts                            |
| Database unavailable           | Do not fabricate successful alert commitment      |
| Runtime restart                | Resume recoverable evaluations                    |
| Device power loss              | Recover committed alerts and rule state           |
| Observation source unavailable | Mark evaluation indeterminate or deferred         |
| Duplicate event                | Reconcile without duplicate logical effects       |
| Invalid clock                  | Preserve temporal uncertainty                     |
| Organisation overload          | Isolate affected workloads                        |

### PART XLII — STORAGE AND QUERIES

### 55\. Alert-specific persistence contracts

```text
src/storage/
├── mod.rs
├── alert_record.rs
├── rule_record.rs
├── occurrence_record.rs
├── evaluation_record.rs
├── transition_record.rs
├── escalation_record.rs
├── action_intent_record.rs
├── checkpoint_record.rs
├── repository_contract.rs
├── transaction_binding.rs
├── index_requirements.rs
└── storage_verification.rs

src/queries/
├── mod.rs
├── alert_lookup.rs
├── rule_lookup.rs
├── active_alert_query.rs
├── severity_query.rs
├── category_query.rs
├── assignment_query.rs
├── deadline_query.rs
├── occurrence_query.rs
├── escalation_query.rs
├── historical_query.rs
├── evidence_query.rs
├── pagination_binding.rs
└── authorised_query_projection.rs
```

SQLite, PostgreSQL and other database implementations remain owned by the Database infrastructure.

The current 1,000-record retrieval limit must not determine the maximum number of alerts or rules Vimbai can support.

### PART XLIII — STATISTICS AND ALERT QUALITY

### 56\. Operational attention analytics

```text
src/statistics/
├── mod.rs
├── alert_counts.rs
├── severity_distribution.rs
├── category_distribution.rs
├── lifecycle_distribution.rs
├── occurrence_statistics.rs
├── acknowledgement_statistics.rs
├── resolution_statistics.rs
├── escalation_statistics.rs
├── suppression_statistics.rs
├── recurrence_statistics.rs
├── assignment_statistics.rs
├── evaluation_statistics.rs
└── statistics_freshness.rs

src/quality/
├── mod.rs
├── rule_effectiveness.rs
├── false_positive_statistics.rs
├── missed_condition_evidence.rs
├── alert_noise.rs
├── alert_fatigue.rs
├── duplicate_rate.rs
├── response_effectiveness.rs
├── stale_rule_detection.rs
└── quality_report.rs
```

Alerts owns statistics concerning its own rules and alert lifecycle.

General financial analytics remain outside the crate.

### 57\. Illustrative alert dashboard

### Attention centre

Illustrative interface — not live Vimbai data

Active alerts

### 48

Awaiting acknowledgement

### 12

Escalated

### 4

Resolved today

### 27

Active alerts by severity

Critical

3

High

8

Medium

15

Low

12

Info

10

Conditions requiring attention

Liquidity below configured thresholdFinancial · Critical

Supplier invoice overduePayables · High

Budget variance detectedBudgeting · Medium

Device synchronisation delayedSystem · Low

The user interface belongs to Vimbai's application and presentation layers. Alerts supplies the authorised data and operation contracts.

### PART XLIV — TEMPLATES AND LOCALISATION

### 58\. Meaningful alert descriptions

```text
src/templates/
├── mod.rs
├── alert_template.rs
├── template_registry.rs
├── template_version.rs
├── template_parameter.rs
├── title_template.rs
├── description_template.rs
├── explanation_template.rs
├── template_validation.rs
├── safe_rendering.rs
└── template_resolution.rs

src/localisation/
├── mod.rs
├── locale_binding.rs
├── message_key.rs
├── translated_template.rs
├── monetary_display_binding.rs
├── date_display_binding.rs
└── localisation_validation.rs
```

The existing universal title suffix `Threshold exceeded` must be replaced with condition-appropriate messages.

Deadline alerts, security alerts and missing-information alerts should not all be described as threshold breaches.

### PART XLV — TIME CORRECTNESS

### 59\. Temporal evidence

```text
src/time/
├── mod.rs
├── observation_time.rs
├── evaluation_time.rs
├── occurrence_time.rs
├── commitment_time.rs
├── acknowledgement_time.rs
├── resolution_time.rs
├── escalation_time.rs
├── clock_binding.rs
├── clock_uncertainty.rs
├── monotonic_duration_binding.rs
├── timezone_binding.rs
└── temporal_verification.rs
```

The existing local `seconds_between()` implementation shall be replaced by shared validated temporal contracts.

The engine must distinguish when a condition occurred from when Vimbai discovered it.

Offline clock uncertainty must not cause uncontrolled cooldown bypasses or false deadline conclusions.

### PART XLVI — EVIDENCE AND VERIFICATION

### 60\. Independently explainable alerts

```text
src/evidence/
├── mod.rs
├── alert_evidence.rs
├── observation_evidence.rs
├── rule_revision_evidence.rs
├── evaluation_evidence.rs
├── condition_evidence.rs
├── generation_evidence.rs
├── acknowledgement_evidence.rs
├── escalation_evidence.rs
├── resolution_evidence.rs
├── dismissal_evidence.rs
├── action_evidence.rs
└── evidence_manifest.rs

src/verification/
├── mod.rs
├── verification_context.rs
├── rule_verification.rs
├── observation_verification.rs
├── evaluation_verification.rs
├── occurrence_verification.rs
├── lifecycle_verification.rs
├── escalation_verification.rs
├── provenance_verification.rs
├── commitment_reference_verification.rs
└── verification_receipt.rs
```

Every material alert should be explainable:

* Which rule revision generated it?

* Which observation satisfied the condition?

* Was the observation authoritative?

* Why was this severity assigned?

* Who acknowledged or resolved it?

* Was the underlying condition actually cleared?

* Which response actions were requested?

* Which actions were confirmed?

Audit remains responsible for independent assurance.

### PART XLVII — RETENTION AND ARCHIVAL

### 61\. Historical alert preservation

```text
src/retention/
├── mod.rs
├── retention_policy.rs
├── retention_class.rs
├── retention_context.rs
├── retention_eligibility.rs
├── legal_hold_binding.rs
├── evidence_dependency.rs
├── expiration.rs
├── authorised_removal.rs
└── retention_evidence.rs

src/archival/
├── mod.rs
├── alert_archive.rs
├── rule_revision_archive.rs
├── occurrence_archive.rs
├── archive_manifest.rs
├── archive_storage_binding.rs
├── archive_retrieval.rs
└── archive_verification.rs
```

Retiring a rule must not erase historical alerts generated by that rule.

Removing an expired alert must not remove the underlying financial record.

### PART XLVIII — OBSERVABILITY

### 62\. Infrastructure health

```text
src/observability/
├── mod.rs
├── evaluation_metrics.rs
├── generation_metrics.rs
├── active_alert_metrics.rs
├── occurrence_metrics.rs
├── escalation_metrics.rs
├── suppression_metrics.rs
├── evaluation_lag_metrics.rs
├── checkpoint_metrics.rs
├── action_metrics.rs
├── tracing_binding.rs
└── diagnostics_binding.rs

src/health/
├── mod.rs
├── alert_service_health.rs
├── evaluation_health.rs
├── observation_source_health.rs
├── storage_health_binding.rs
├── event_health_binding.rs
├── notification_health_binding.rs
├── escalation_health.rs
├── degraded_state.rs
├── readiness.rs
└── health_report.rs
```

The existing `active_connections: 0` response must be replaced with authoritative Events information or explicitly reported as unavailable.

A monitoring engine must also detect when its own ability to monitor has degraded.

### PART XLIX — SIMULATION

### 63\. Rule testing before activation

```text
src/simulation/
├── mod.rs
├── simulation_context.rs
├── simulated_observation.rs
├── simulated_clock_binding.rs
├── simulated_rule.rs
├── historical_rule_evaluation.rs
├── threshold_sensitivity.rs
├── escalation_simulation.rs
├── alert_volume_estimation.rs
├── side_effect_guard.rs
└── simulation_report.rs
```

Administrators should be able to test a proposed rule against authorised historical observations before activating it.

Simulation must never send real notifications, create authoritative financial records or execute actual automated business actions.

### PART L — CONFIGURATION AND POLICIES

### 64\. Versioned policy infrastructure

```text
src/policies/
├── mod.rs
├── alert_policy.rs
├── policy_registry.rs
├── policy_version.rs
├── policy_resolution.rs
├── policy_validation.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── evaluation_policy.rs
│   ├── observation_policy.rs
│   ├── condition_policy.rs
│   └── uncertainty_policy.rs
│
├── attention/
│   ├── mod.rs
│   ├── severity_policy.rs
│   ├── priority_policy.rs
│   ├── cooldown_policy.rs
│   ├── suppression_policy.rs
│   └── escalation_policy.rs
│
└── governance/
    ├── mod.rs
    ├── rule_approval_policy.rs
    ├── mandatory_alert_policy.rs
    ├── resolution_policy.rs
    ├── retention_policy.rs
    ├── privacy_policy_binding.rs
    └── security_policy_binding.rs
```

Canonical policy types must be defined once. Subsystem modules should consume those types rather than create incompatible duplicates.

Policy inheritance may operate across installation, tenant, organisation, department, Book and individual scopes where applicable.

### PART LI — BOOK PROFILES

### 65\. Universal Book support

```text
alerts/profiles/
├── profile.schema.json
│
├── personal/
│   ├── default.json
│   └── financial-attention.json
├── household/
│   ├── default.json
│   └── shared-obligations.json
├── community/
│   ├── default.json
│   └── member-obligations.json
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
├── government/
│   └── default.json
├── international/
│   └── default.json
└── custom/
```

| Book          | Possible alerts                                    |
| ------------- | -------------------------------------------------- |
| Personal      | Bills, low funds, upcoming obligations             |
| Household     | Shared expenses, household commitments             |
| Community     | Contributions, member obligations                  |
| Sole trader   | Stock, cash flow, overdue invoices                 |
| Partnership   | Capital commitments and approvals                  |
| Company       | Financial, operational and departmental exceptions |
| Cooperative   | Member contributions and collective obligations    |
| Non-profit    | Grant restrictions and reporting deadlines         |
| Government    | Budgetary and regulatory exceptions                |
| International | Federated organisational conditions                |

These profiles are proposed configurations, not a new Book registry.

Adding a Book shall require registering its applicable alert capabilities rather than rewriting the Alerts engine.

### 66\. Monetization boundaries

Alerts must consume entitlements from Monetization.

For example, advanced predictive financial alerts may require an applicable paid entitlement, while mandatory security and integrity alerts should remain available independently of commercial feature restrictions.

The Alerts crate must not contain subscription prices or implement billing.

### PART LII — DEPLOYMENT PROFILES

### 67\. Hardware-adaptive operation

```text
alerts/profiles/deployment/
├── embedded.json
├── mobile_offline.json
├── desktop_local.json
├── single_server.json
├── enterprise_cluster.json
├── distributed.json
└── federated.json
```

Offline mobileLocal rules, deadlines and financial attention

DesktopContinuous local monitoring

Self-hosted serverOrganisation-wide monitoring and escalation

Distributed enterprisePartitioned evaluation and isolated workloads

Global federationAuthorised cross-organisation attention management

The engine must adapt to available processing power, storage, memory and connectivity through Runtime.

### PART LIII — PORTABILITY

### 68\. Import and export

```text
src/import/
├── mod.rs
├── rule_import.rs
├── alert_history_import.rs
├── import_manifest.rs
├── schema_resolution.rs
├── provenance_validation.rs
├── identity_conflict.rs
├── import_validation.rs
└── import_receipt.rs

src/export/
├── mod.rs
├── rule_export.rs
├── alert_history_export.rs
├── evidence_export.rs
├── statistics_export.rs
├── export_manifest.rs
├── disclosure_binding.rs
└── export_receipt.rs
```

Imported alerts must retain their original provenance.

Importing historical alert records must not automatically execute their associated actions.

### PART LIV — INTEROPERABILITY

### 69\. Open integration contracts

```text
src/interoperability/
├── mod.rs
├── external_alert_contract.rs
├── external_rule_mapping.rs
├── external_severity_mapping.rs
├── external_status_mapping.rs
├── external_incident_reference.rs
├── event_schema_binding.rs
├── telemetry_signal_binding.rs
├── interchange_validation.rs
└── interoperability_receipt.rs
```

Potential standards and integration formats include:

| Standard                 | Intended application                       |
| ------------------------ | ------------------------------------------ |
| CloudEvents              | Alert event envelopes through Events       |
| JSON Schema              | Machine-readable alert contracts           |
| RFC 3339                 | Timestamp representation                   |
| ISO 8601                 | Date and duration interchange              |
| OpenTelemetry            | Operational monitoring signals             |
| AsyncAPI                 | Asynchronous alert interfaces              |
| Common Alerting Protocol | Applicable public warning interoperability |

These are proposed targets, not verified existing standards implementations.

### PART LV — LEGACY MIGRATION

### 70\. Existing file migration

| Existing file | Proposed destination                                                               |
| ------------- | ---------------------------------------------------------------------------------- |
| src/lib.rs    | Stable public exports and crate boundaries                                         |
| src/alerts.rs | Rules, conditions, evaluation, generation, lifecycle, statistics and compatibility |

### 71\. Existing function migration

| Existing function   | Proposed destination                        |
| ------------------- | ------------------------------------------- |
| set_alert_rule()    | rules/lifecycle/create.rs                   |
| alert_rules_held()  | queries/rule_lookup.rs                      |
| rule_held()         | queries/rule_lookup.rs                      |
| replace_rule()      | rules/lifecycle/revise.rs                   |
| remove_alert_rule() | rules/lifecycle/retire.rs                   |
| create_alert()      | generation/commitment/alert_creation.rs     |
| list_alerts()       | queries/                                    |
| alert_held()        | queries/alert_lookup.rs                     |
| acknowledge_alert() | acknowledgements/                           |
| resolve_alert()     | resolution/                                 |
| dismiss_alert()     | dismissal/                                  |
| evaluate_data()     | evaluation/execution/                       |
| trigger_rule()      | generation/triggering/                      |
| alerts_counted()    | statistics/                                 |
| matches()           | conditions/                                 |
| seconds_between()   | Shared time binding                         |
| source_of()         | Authoritative observation source resolution |
| settle()            | Validated lifecycle transitions             |
| rule_fields()       | Rule definition validation                  |
| rule_answer()       | Authorised rule projection                  |
| alert_answer()      | Authorised alert projection                 |

### 72\. Persistent record migration

```text
src/migration/
├── mod.rs
├── legacy_alert_rule.rs
├── legacy_alert_record.rs
├── legacy_category.rs
├── legacy_severity.rs
├── legacy_status.rs
├── legacy_action.rs
├── legacy_condition.rs
├── legacy_threshold.rs
├── legacy_velocity.rs
├── legacy_deadline.rs
├── legacy_cooldown.rs
├── legacy_trigger_counter.rs
├── legacy_source.rs
├── legacy_timestamp.rs
├── legacy_metadata.rs
├── legacy_scope.rs
├── historical_evidence_preservation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

Historical records with caller-supplied source identities must not automatically become verified authoritative observations.

Existing resolved alerts must not automatically acquire evidence that their underlying conditions were cleared.

### 73\. Compatibility layer

```text
src/compatibility/
├── mod.rs
├── legacy_alert_exports.rs
├── legacy_rule_contract.rs
├── legacy_alert_contract.rs
├── legacy_condition_contract.rs
├── legacy_status_mapping.rs
├── legacy_action_mapping.rs
├── legacy_statistics_response.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_verification.rs
```

Existing API consumers must be reconciled before removing public exports.

Compatibility must not permanently preserve insecure or misleading behaviour.

### PART LVI — MACHINE-READABLE CONTRACTS

### 74\. Contract directory

```text
alerts/contracts/
├── alert.schema.json
├── alert-rule.schema.json
├── rule-revision.schema.json
├── alert-occurrence.schema.json
├── alert-category.schema.json
├── alert-severity.schema.json
├── alert-condition.schema.json
├── condition-expression.schema.json
├── threshold-condition.schema.json
├── pattern-condition.schema.json
├── deadline-condition.schema.json
├── observation.schema.json
├── observation-source.schema.json
├── evaluation-request.schema.json
├── evaluation-result.schema.json
├── evaluation-receipt.schema.json
├── generation-request.schema.json
├── trigger-receipt.schema.json
├── lifecycle-transition.schema.json
├── acknowledgement.schema.json
├── assignment.schema.json
├── escalation-policy.schema.json
├── escalation-record.schema.json
├── suppression-policy.schema.json
├── cooldown-policy.schema.json
├── recurrence-policy.schema.json
├── resolution-request.schema.json
├── resolution-receipt.schema.json
├── dismissal.schema.json
├── alert-action-intent.schema.json
├── action-receipt.schema.json
├── notification-request.schema.json
├── alert-group.schema.json
├── alert-evidence.schema.json
├── alert-statistics.schema.json
├── retention-policy.schema.json
├── alert-template.schema.json
├── alert-profile.schema.json
└── operation-outcome.schema.json
```

Each contract must define ownership, validation, versioning, scope, invariants, failure semantics and compatibility.

### PART LVII — TESTING

### 75\. Comprehensive verification structure

```text
alerts/tests/
├── conformance/
├── integration/
├── foundation/
├── registry/
├── classification/
├── severity/
├── priority/
├── rules/
├── conditions/
│   ├── threshold/
│   ├── comparison/
│   ├── logical/
│   ├── state/
│   ├── temporal/
│   ├── patterns/
│   └── aggregate/
├── expressions/
├── observations/
├── evaluation/
├── generation/
├── lifecycle/
├── occurrences/
├── recurrence/
├── deduplication/
├── cooldown/
├── hysteresis/
├── suppression/
├── maintenance/
├── correlation/
├── grouping/
├── escalation/
├── assignment/
├── acknowledgements/
├── resolution/
├── dismissal/
├── feedback/
├── deadlines/
├── attention_windows/
├── actions/
├── event_binding/
├── notification_binding/
├── financial/
├── risk_binding/
├── fraud_binding/
├── intelligence_binding/
├── compliance_binding/
├── security/
├── privacy/
├── isolation/
├── concurrency/
├── idempotency/
├── offline/
├── distributed/
├── federation/
├── backpressure/
├── resilience/
├── recovery/
├── storage/
├── queries/
├── statistics/
├── quality/
├── templates/
├── localisation/
├── time/
├── evidence/
├── verification/
├── retention/
├── archival/
├── observability/
├── simulation/
├── policies/
├── workloads/
├── interoperability/
├── migration/
├── compatibility/
├── property_based/
├── model_based/
├── fault_injection/
└── scale/
```

### 76\. Benchmarks

```text
alerts/benches/
├── rule_validation.rs
├── rule_selection.rs
├── threshold_evaluation.rs
├── expression_evaluation.rs
├── temporal_evaluation.rs
├── pattern_evaluation.rs
├── batch_evaluation.rs
├── continuous_evaluation.rs
├── alert_generation.rs
├── occurrence_commitment.rs
├── duplicate_detection.rs
├── alert_grouping.rs
├── escalation_resolution.rs
├── lifecycle_transition.rs
├── concurrent_evaluation.rs
├── historical_query.rs
├── statistics_aggregation.rs
├── alert_storm_handling.rs
├── tenant_isolation.rs
├── checkpoint_recovery.rs
└── offline_evaluation.rs
```

### 77\. Mandatory acceptance criteria

| Scenario                        | Required result                                    |
| ------------------------------- | -------------------------------------------------- |
| Invalid condition               | Rule cannot become an active valid rule            |
| Missing observation             | Explicit indeterminate or deferred outcome         |
| Zero threshold                  | Preserved as zero where valid                      |
| Unsupported operator            | Validation failure                                 |
| Duplicate observation           | No duplicate logical occurrence                    |
| Concurrent rule evaluation      | Consistent alert generation                        |
| Disabled rule                   | No ordinary triggering                             |
| Privileged override             | Explicit authority and evidence                    |
| Caller impersonates Ledger Core | Rejected                                           |
| Cross-Book observation          | Rejected                                           |
| Invalid lifecycle transition    | Rejected                                           |
| Alert acknowledged              | Underlying condition remains independently tracked |
| Automatic resolution            | Applicable clearance evidence required             |
| Alert dismissed                 | Reason and actor recorded                          |
| More than 1,000 rules           | No silent omission                                 |
| More than 1,000 alerts          | Complete paginated retrieval                       |
| Notification failure            | Alert remains available                            |
| Event replay                    | No unintended repeated actions                     |
| Crash after alert creation      | Recover consistent occurrence state                |
| Offline evaluation              | Applicable local conditions continue               |
| Stale remote observation        | No false authoritative conclusion                  |
| Alert storm                     | Bounded resources and isolated workloads           |
| Rule retirement                 | Historical evidence preserved                      |
| Currency mismatch               | Explicit rejection or authorised conversion        |
| Ledger commitment failure       | No false committed financial observation           |
| Unsafe Rust                     | Prohibited                                         |

### PART LVIII — FUNDAMENTAL GUARANTEES

### 78\. Required engineering characteristics

| Guarantee             | Alerts interpretation                                                  |
| --------------------- | ---------------------------------------------------------------------- |
| Atomicity             | Alert generation and required state updates commit consistently        |
| Consistency           | Rules, occurrences and lifecycle states remain valid                   |
| Isolation             | Tenant, organisation and Book boundaries remain protected              |
| Durability            | Committed alerts survive applicable failures                           |
| Immutability          | Historical rule revisions and material transitions remain traceable    |
| Determinism           | Equivalent evidence and rule versions produce reproducible evaluations |
| Idempotency           | Repeated observations do not duplicate logical effects                 |
| Traceability          | Every material alert has explainable provenance                        |
| Recoverability        | Interrupted evaluations and escalations can recover                    |
| Extensibility         | New categories and conditions do not require engine rewrites           |
| Sovereignty           | Independent installations retain control                               |
| Confidentiality       | Alert information is disclosed only as authorised                      |
| Resilience            | Failures and excessive workloads remain isolated                       |
| Temporal correctness  | Occurrence, evaluation and commitment times remain distinct            |
| Financial integrity   | Alerts cannot fabricate financial truth                                |
| Resource adaptability | Evaluation respects available hardware and deployment budgets          |
| Explainability        | Conditions and decisions can be independently examined                 |

### PART LIX — DOCUMENTATION

### 79\. Documentation directory

```text
alerts/docs/
├── architecture/
│   ├── overview.md
│   ├── platform-boundaries.md
│   ├── alert-model.md
│   ├── rule-model.md
│   ├── condition-engine.md
│   ├── observation-model.md
│   ├── evaluation-model.md
│   ├── alert-generation.md
│   ├── lifecycle-model.md
│   ├── occurrence-model.md
│   ├── deduplication.md
│   ├── cooldown-and-hysteresis.md
│   ├── suppression.md
│   ├── correlation-and-grouping.md
│   ├── escalation.md
│   ├── assignment.md
│   ├── acknowledgement.md
│   ├── resolution.md
│   ├── deadline-monitoring.md
│   ├── action-contracts.md
│   ├── events-integration.md
│   ├── notifications-integration.md
│   ├── ledger-integration.md
│   ├── intelligence-integration.md
│   ├── security-model.md
│   ├── privacy-model.md
│   ├── tenant-isolation.md
│   ├── concurrency.md
│   ├── offline-alerts.md
│   ├── distributed-alerts.md
│   ├── federation.md
│   ├── alert-storm-management.md
│   ├── recovery-model.md
│   └── alert-quality.md
│
├── subsystems/
├── files/
├── contracts/
├── schemas/
├── policies/
├── profiles/
├── templates/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 80\. Independent per-file engineering contracts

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
ALERT_INVARIANTS
RULE_INVARIANTS
EVALUATION_INVARIANTS
MONETARY_INVARIANTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONCURRENCY
IDEMPOTENCY
TEMPORAL_REQUIREMENTS
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

No placeholder implementation or fabricated alert outcome shall satisfy production acceptance.

### PART LX — CONSOLIDATED TARGET STRUCTURE

### 81\. Complete proposed Alerts crate

```text
rust/crates/platform/alerts/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── ALERTS-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── registry/
├── policies/
├── profiles/
├── templates/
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
│   ├── registry/
│   ├── classification/
│   ├── severity/
│   ├── priority/
│   ├── rules/
│   ├── conditions/
│   ├── expressions/
│   ├── observations/
│   ├── evaluation/
│   ├── generation/
│   ├── lifecycle/
│   ├── occurrences/
│   ├── recurrence/
│   ├── deduplication/
│   ├── cooldown/
│   ├── hysteresis/
│   ├── suppression/
│   ├── maintenance/
│   ├── correlation/
│   ├── grouping/
│   ├── escalation/
│   ├── assignment/
│   ├── acknowledgements/
│   ├── resolution/
│   ├── dismissal/
│   ├── feedback/
│   ├── deadlines/
│   ├── attention_windows/
│   ├── actions/
│   ├── event_binding/
│   ├── events/
│   ├── notification_binding/
│   ├── financial/
│   ├── risk_binding/
│   ├── fraud_binding/
│   ├── intelligence_binding/
│   ├── compliance_binding/
│   ├── security_binding/
│   ├── security/
│   ├── privacy/
│   ├── isolation/
│   ├── concurrency/
│   ├── idempotency/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── backpressure/
│   ├── workloads/
│   ├── resilience/
│   ├── recovery/
│   ├── storage/
│   ├── queries/
│   ├── statistics/
│   ├── quality/
│   ├── templates/
│   ├── localisation/
│   ├── time/
│   ├── evidence/
│   ├── verification/
│   ├── retention/
│   ├── archival/
│   ├── observability/
│   ├── health/
│   ├── simulation/
│   ├── policies/
│   ├── import/
│   ├── export/
│   ├── interoperability/
│   ├── migration/
│   └── compatibility/
│
├── tests/
├── benches/
└── examples/
```

These are logical subsystem boundaries. They must be reconciled against actual dependencies and consolidated wherever separate modules would otherwise duplicate canonical types or implementations.

### PART LXI — IMPLEMENTATION ROADMAP

### 82\. Dependency-first implementation sequence

* Repository reconciliation — Inspect consumers, routes, database contracts, governance documents and neighbouring designs.

* Canonical foundations — Establish typed alerts, rules, observations, identities and outcomes.

* Security corrections — Remove reliance on caller-controlled source identity, scope and authoritative timestamps.

* Dynamic registries — Replace fixed categories, severities and condition catalogues.

* Rule management — Introduce revision history, activation validation and governance.

* Condition engine — Implement typed, deterministic and explainable evaluation.

* Durable generation — Ensure consistent alert creation, occurrence state and counters.

* Lifecycle management — Implement validated acknowledgement, assignment, resolution and dismissal.

* Attention management — Introduce deduplication, recurrence, cooldowns, hysteresis and suppression.

* Escalation — Implement configurable responsibility and response policies.

* Events and Notifications — Establish authoritative integration without duplicating their infrastructure.

* Domain integration — Connect financial, risk, compliance, security and intelligence signals.

* Offline and distributed operation — Introduce recoverable evaluation state and authority boundaries.

* Resource management — Implement scalable evaluation, alert storm protection and workload isolation.

* Recovery and migration — Preserve existing records and reconcile historical semantics.

* Production assurance — Complete independent file contracts, tests, benchmarks and D4 assessment.

### PART LXII — ULTIMATE CAPABILITIES

### 83\. Target capabilities

Universal alert engine

Dynamic categories

Configurable severity

Versioned alert rules

Threshold monitoring

Pattern monitoring

Deadline monitoring

Continuous evaluation

Event-driven evaluation

Predictive warnings

Preventative alerts

Authoritative observations

Typed condition expressions

Durable alert generation

Lifecycle management

Occurrence tracking

Alert deduplication

Recurring alerts

Cooldown policies

Hysteresis

Alert suppression

Maintenance windows

Alert correlation

Alert grouping

Escalation

Assignment

Acknowledgement

Automatic resolution

Manual resolution

False-positive feedback

Attention deadlines

Action intents

Notification integration

Events integration

Financial monitoring

Ledger evidence binding

Risk integration

Fraud signal integration

Intelligence integration

Compliance monitoring

Security monitoring

Zero-trust enforcement

Privacy protection

Tenant isolation

Book isolation

Offline-first operation

Distributed evaluation

Federation

Self-hosting

Alert storm protection

Adaptive resource management

Crash recovery

Historical evidence

Independent verification

Alert quality analysis

Operational dashboards

Localisation

Rule simulation

Portable rules

Safe Rust

These are proposed target capabilities rather than existing implementation claims.

### PART LXIII — FINAL ARCHITECTURAL POSITION

### 84\. Alerts within Vimbai

Ledger Core

Business domains

Runtime

Security

Intelligence

Events

### Vimbai Alerts

Universal attention and exception management

Observe · Evaluate · Detect · Raise · Assign · Escalate · Resolve

Notifications

Workflow

Automation

User interfaces

Administration

Audit

Shared infrastructure

Database

Access Control

Identity

Tenancy

Offline Sync

Common

### 85\. Definitive ownership

| Question                                     | Authoritative owner                                |
| -------------------------------------------- | -------------------------------------------------- |
| Did the transaction commit?                  | Ledger Core                                        |
| What does the transaction mean?              | Accounting                                         |
| What happened?                               | Authoritative domain and Events                    |
| Does the condition require attention?        | Alerts                                             |
| How serious is the underlying risk?          | Risk                                               |
| Is a security policy violated?               | Security                                           |
| What is likely to happen next?               | Intelligence                                       |
| Who should acknowledge the alert?            | Alerts using authorised responsibility information |
| Who is permitted to see the alert?           | Access Control and Security                        |
| How is the person informed?                  | Notifications                                      |
| What business process follows?               | Workflow                                           |
| Should an automated business action execute? | Automation                                         |
| Which worker performs evaluation?            | Runtime                                            |
| How is alert state persisted?                | Database                                           |
| How is alert state replicated?               | Offline Sync                                       |
| Who independently verifies the system?       | Audit                                              |

### PART LXIV — FINAL REPOSITORY ASSESSMENT

### 86\. Verification status

| Requirement                               | Status                    |
| ----------------------------------------- | ------------------------- |
| Actual Alerts directory                   | Verified                  |
| Existing Cargo.toml                       | Inspected                 |
| Existing lib.rs                           | Inspected                 |
| Existing alerts.rs                        | Inspected in two sections |
| Existing persistent record kinds          | 2 confirmed               |
| Existing public functions                 | 14 confirmed              |
| Existing unit tests                       | 8 confirmed               |
| Existing condition types                  | 3 confirmed               |
| Existing category catalogue               | 6 confirmed               |
| Existing severity catalogue               | 5 confirmed               |
| Neighbouring platform directory inventory | Inspected                 |
| Comprehensive target architecture         | Specified                 |
| Exhaustive cross-crate reconciliation     | Outstanding               |
| Repository governance reconciliation      | Outstanding               |
| Independent per-file contracts            | Outstanding               |
| Implementation                            | Not performed             |
| Compilation and testing                   | Not performed             |
| D4 readiness freeze                       | Outstanding               |

### 87\. Final recommendation

Retain and expand the existing `vimbai_alerts` crate.

The highest-priority improvements are:

* Authoritative observation and producer validation.

* Typed and explainable condition evaluation.

* Atomic and idempotent alert generation.

* Validated alert lifecycle transitions.

* Continuous event-driven monitoring.

* Alert fatigue and storm prevention.

* Configurable escalation and assignment.

* Offline, distributed and federated operation.

* Strict separation from Events, Notifications, Intelligence and Ledger Core.

I inspected the actual Alerts source at commit `d8a12ec767fe71a084d71ccd20ae7e1df97f757e`, including its manifest, production functions and existing unit tests. I also inspected the neighbouring platform directory inventory.

The neighbouring crates' complete implementations, latest design documents, API consumers and repository governance requirements have not yet been exhaustively reconciled. The proposed directory structure, additional condition types, interoperability standards and deployment profiles are architectural recommendations.

No repository files have been modified. This specification is not yet frozen at D4.

Ultimately, Vimbai Alerts should enable Vimbai to continuously identify conditions requiring attention, from an individual's offline financial Book to billions of financial and operational observations across independent organisations worldwide.

Ledger Core preserves financial truth. Events distributes changes. Intelligence identifies possibilities. Alerts determines what requires attention. Notifications informs people. Workflow and Automation coordinate the appropriate response.


# Ownership

This file owns authoritative monitored condition and attention lifecycle.

# Does not own

This file does not own unqualified member activation, source-domain effects or unrelated authority decisions.

# Invariants

Pinned source rust/crates/platform/alerts/ALERTS-DESIGN.md (blob 02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1): Pinned master distinguishes active condition, acknowledgement, notification and resolution, and requires validated producer evidence.

Required behavior: Keep observation/source identity, alert state and Notifications receipt independent; qualified clearance requires fresh owner data.

Observed pinned source `rust/crates/platform/alerts/src/alerts.rs:531` (`.entry(or_default(alert, "status", "active"))`): The alert summary defaults missing stored status to active when aggregating records.

Reconciliation rule: Preserve compatibility counters separately from quality coverage in a qualified aggregate; no unstated status qualifies as observed active.

# Integration

```text
authorised scoped invitation, notification or alert producer
   ↓
authoritative monitored condition and attention lifecycle
   ↓
authorised recipient or responsible consumer
```

# Scalability

No semantic limit is imposed on retained history, recipient, invitation or occurrence counts. Use stable pagination, explicit budgets and typed partial outcomes.

# Determinism

Freeze scope, evidence cut, version and ordering. Replays deduplicate by logical identity without changing qualification.

# Resource safety

Safe Rust only. Bound payload/working memory, accounts and queues. Cancellation preserves durable outcomes and minimum authorized evidence.

# Errors

Distinguish invalid scope, expired, unavailable, conflict and unknown outcome. Never leak private links, advice, credentials or unrelated recipients.

# Serialization

Version evidence and bind originating scope, recipient/occurrence and prior revision. Project only allowed fields; do not serialize key or redemption secrets.

# Testing

File-specific proposed acceptance (NotRun): Fixture one explicit active office reminder and one missing status gives observed active 1 and unknown 1, with legacy active count 2 annotated as compatibility.

IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence. IN75-11 (NotRun): Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication. IN75-12 (NotRun): Latest ledger observation is stale or unverified while a monitor suggests clear. Expected: Return unresolved and retain existing alert. Clearing requires eligible owner observation and qualified stability window. IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.


---

[Original pinned companion retained verbatim above.]


### Revision 75: Recipient and condition evidence

Pinned source rust/crates/platform/alerts/ALERTS-DESIGN.md (blob 02334e3964c2c99c5ce6cbbb5dc5309c9a52c7d1): Pinned master distinguishes active condition, acknowledgement, notification and resolution, and requires validated producer evidence.

Proposed: Keep observation/source identity, alert state and Notifications receipt independent; qualified clearance requires fresh owner data.

Acceptance: IN75-10 (NotRun): A notice is read while the related alert occurrence persists or its invite is still unaccepted. Expected: Read, alert acknowledgement, alert closure and membership activation remain independent evidence. IN75-11 (NotRun): Duplicate evidence represents the same alert observation, followed by a different event of equal amount. Expected: Same canonical event does not create another occurrence; distinct material event is retained without false deduplication. IN75-12 (NotRun): Latest ledger observation is stale or unverified while a monitor suggests clear. Expected: Return unresolved and retain existing alert. Clearing requires eligible owner observation and qualified stability window. IN75-13 (NotRun): A condition flaps around activation threshold and has not crossed qualified clearance threshold consistently. Expected: One continuing case with scoped history; correct configured hysteresis and no synthetic remediation.

### Revision 75: Observation, acknowledgement and delivery trace

Classify condition evidence with exact rule version, source owner, scope, quantity and effective/recorded cut after verifying provenance. Identical delivery of a single source event is one occurrence; distinct equal values remain distinct. Continuing conditions use rule-declared recurrence and hysteresis, retaining actual observations without triggering endless independent alerts. Stale or absent qualified evidence cannot resolve a previously active condition. Activate, acknowledge, assign, escalate, dismiss and resolve as separate guarded outcomes.

Alerts owns its condition and attention workflow. Notification only carries authorized context and staged delivery proof. A person reading an invite or alert doesn't acknowledge the alert or clear its source condition; a qualified alert acknowledgement doesn't imply an unrelated membership grant, ledger correction or paid obligation. Recover original source/event, escalation and receipt keys; validate exact relationship and recipient lineage on migration and restoration, not only record counts. Real external actions were not performed during this design verification.

## Rev169: Alerts file-level implementation readiness

The pinned map contains 1,007 Rust paths. This overlay adds the remaining 904 colocated contracts and preserves original source and design content. [Acceptance and compatibility](ALERTS-ACCEPTANCE-169.md) documents the qualified boundary; new acceptance is NotRun. Legacy source and workflows remain unchanged.
