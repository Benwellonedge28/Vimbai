Worked for 50s

### VIMBAI AUTOMATION HANDS — COMPREHENSIVE DESIGN DOCUMENT

Target directory: `rust/crates/application/automation-hands/` Design document: `AUTOMATION-HANDS-DESIGN.md` Design readiness target: D4 Language: Safe Rust Architectural layer: Application Development approach: Expand the existing implementation rather than introduce a replacement V2.

### 1\. Fundamental purpose

Automation Hands shall become Vimbai's authoritative binding layer between automation rules and executable application operations.

The distinction between Automation, Automation Hands, Application and Runtime is fundamental.

| Component        | Responsibility                                                       |
| ---------------- | -------------------------------------------------------------------- |
| Automation       | Determines what should happen under an approved rule                 |
| Automation Hands | Resolves the action and invokes the authorised application operation |
| Application      | Coordinates the complete business operation                          |
| Runtime          | Determines how execution resources are allocated                     |
| Accounting       | Determines financial recognition and treatment                       |
| Ledger Core      | Establishes authoritative financial commitment                       |
| Security         | Determines whether execution is permitted                            |
| Database         | Provides durable persistence                                         |

Automation Hands must not become another automation engine, scheduler, accounting engine, workflow engine or ledger.

Its purpose is to enable Vimbai to perform authorised operations autonomously, reliably and securely, including in offline, self-hosted, distributed and federated environments.

### 2\. Verified repository baseline

I have accessed the repository again and read both existing Rust source files in full.

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com)

Inspected commit:

```text
a92b45d5f96c13a2899b4e0471abd253efa56092
```

### 2.1 Existing directory structure

```text
rust/crates/application/automation-hands/
├── Cargo.toml
└── src/
    ├── lib.rs
    └── standard.rs
```

| Existing file   | Size         |
| --------------- | ------------ |
| Cargo.toml      | 682 bytes    |
| src/lib.rs      | 16,324 bytes |
| src/standard.rs | 8,367 bytes  |
| Total           | 25,373 bytes |

There is no standalone design document, separate integration-test directory or benchmark directory in the inspected crate.

### 2.2 Existing implementation

The existing `lib.rs` implements:

* `EngineActions<'a, G>`

* `StepHandler` implementation

* `ACTIONS` action catalogue

* `post_depreciation`

* `close_period`

* Current-month and current-day resolution

* Previous-month resolution

* Book-scoped execution

* Repeated depreciation handling

* Repeated period-closing handling

* Unsupported-action rejection

The existing `standard.rs` implements:

* `standard_rules(now)`

* `install_standard_rules(graph, scope, now)`

* Default monthly depreciation rule

* Default monthly closing rule

* Default rule installation

* Preservation of existing user-edited rules during sequential installation

### 2.3 Existing default automation rules

| Rule                            | Action            | Schedule                                   | Initially enabled |
| ------------------------------- | ----------------- | ------------------------------------------ | ----------------- |
| Charge depreciation every month | post_depreciation | First day of next month, recurring monthly | Yes               |
| Close the month                 | close_period      | First day of next month, recurring monthly | Yes               |

Both rules operate on `last_month`.

The existing implementation deliberately makes these operations automatic when a Book is created. This behaviour shall be preserved while strengthening its safety, configuration, authority and dependency requirements.

### 3\. Verified weaknesses requiring correction

The following findings come directly from the inspected source.

| Finding                  | Existing behaviour                              | Required improvement                     |
| ------------------------ | ----------------------------------------------- | ---------------------------------------- |
| Action registration      | Fixed two-element ACTIONS array                 | Extensible authoritative registry        |
| Dispatch                 | Hardcoded action-name matching                  | Registered typed action handlers         |
| Execution time           | now: f64                                        | Authoritative exact time representation  |
| Period resolution        | Based on execution time                         | Stable scheduled occurrence context      |
| Period validation        | Length and hyphen check                         | Authoritative calendar validation        |
| Duplicate depreciation   | Matches "already recorded" in error text        | Structured domain outcome                |
| Duplicate closing        | Matches "already closed" in error text          | Structured domain outcome                |
| Asset response           | Non-array becomes empty array                   | Explicit contract violation              |
| Missing asset identifier | Defaults to empty string                        | Reject malformed record                  |
| Missing charge amount    | Defaults to JSON null                           | Verify authoritative receipt             |
| Asset processing         | Clones complete returned array                  | Bounded, checkpointed processing         |
| Partial depreciation     | Successful effects followed by string error     | Structured partial outcome               |
| Default installation     | List rules, compare names, create missing rules | Atomic installation identity             |
| Rule identity            | Display name                                    | Stable template identity                 |
| Default schedules        | Both actions due simultaneously                 | Explicit prerequisite coordination       |
| Execution identity       | closed_by: "automation"                         | Verified actor and delegation evidence   |
| Error handling           | Result<Value, String>                           | Typed outcomes with legacy compatibility |

The existing code has useful safeguards, particularly refusal of unsupported actions, preservation of user-disabled rules and delegation to Assets and Accounting.

However, the inspected implementation alone does not establish crash-safe, concurrent, distributed or production-grade execution.

### 4\. Existing dependency contract

The verified package identity is:

```toml
[package]
name = "vimbai_automation_hands"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
```

Its current dependencies are:

```toml
[dependencies]
automation = { package = "vimbai_automation", path = "../../domains/automation" }
accounting = { package = "vimbai_service_accounting", path = "../../domains/accounting" }
assets = { package = "vimbai_assets", path = "../../domains/assets" }
common = { package = "vimbai_common", path = "../../common" }
store = { package = "vimbai_store", path = "../../adapters/database" }
serde_json = { workspace = true }
```

The package name shall remain unchanged.

### 4.1 Verified Automation interface

I also read the existing `domains/automation/src/handler.rs` at the same commit.

It defines:

```rust
pub struct ActionRequest<'a> {
    pub run_id: &'a str,
    pub step_id: &'a str,
    pub action: &'a str,
    pub params: &'a Value,
}

pub trait StepHandler {
    fn act(
        &self,
        request: &ActionRequest<'_>,
    ) -> Result<Value, String>;
}
```

It also defines an operation reference derived from the run and step:

```rust
pub fn reference(&self) -> String {
    format!("{}-{}", self.run_id, self.step_id)
}
```

This existing contract is an important foundation for idempotency.

However, the current depreciation and closing handlers do not explicitly propagate this reference into their domain calls.

The expanded architecture shall propagate stable operation identities through Application and the authoritative domain interfaces.

### PART I — ARCHITECTURAL FOUNDATION

### 5\. Architectural position

Scheduled rules

Event-driven rules

Authorised manual runs

Automation domainRules, conditions, triggers and run semantics

### AUTOMATION HANDS

Action resolution

Authority binding

Input validation

Context binding

Operation invocation

Outcome mapping

Occurrence identity

Recovery binding

Evidence

ApplicationShared business use cases

Accounting

Ledger Core

Security

Domains

Calculations

Platform

Database and Runtime

### 6\. Fundamental characteristics

| Characteristic   | Required guarantee                                      |
| ---------------- | ------------------------------------------------------- |
| Autonomy         | Approved operations execute without manual intervention |
| Correctness      | Actions invoke authoritative operations                 |
| Atomicity        | Respect supported transaction boundaries                |
| Consistency      | Preserve applicable business invariants                 |
| Isolation        | Separate Books, organisations and execution authorities |
| Durability       | Require authoritative outcome evidence                  |
| Determinism      | Preserve occurrence context and input revisions         |
| Idempotency      | Repeated execution cannot duplicate intended effects    |
| Concurrency      | Competing runs cannot violate domain invariants         |
| Resilience       | Recover interrupted execution                           |
| Traceability     | Connect rules, occurrences, operations and commitments  |
| Security         | Enforce delegated execution authority                   |
| Privacy          | Minimise exposed information                            |
| Extensibility    | Register new actions without redesigning the engine     |
| Offline-first    | Support authorised local actions                        |
| Distribution     | Preserve execution authority across workers             |
| Federation       | Respect independently governed deployments              |
| Scalability      | Support bounded processing across large workloads       |
| Interoperability | Use canonical application contracts                     |
| Verifiability    | Distinguish completed effects from attempted actions    |
| Maintainability  | Preserve clear ownership and documented contracts       |

### 7\. Responsibility boundaries

| Component       | Automation Hands must not duplicate                           |
| --------------- | ------------------------------------------------------------- |
| Automation      | Rule engine, triggers, schedules and run state                |
| Application     | Business-operation orchestration                              |
| Workflow        | Workflow definitions and transitions                          |
| Runtime         | Worker pools, task queues, scheduling and execution resources |
| Ledger Core     | Posting, balancing, hash chains and ledger invariants         |
| Ledger Services | Ledger-derived reporting                                      |
| Accounting      | Recognition, measurement and accounting principles            |
| Assets          | Depreciation algorithms and asset lifecycle                   |
| Common          | Money, currency, identifiers, dates and universal primitives  |
| Security        | Policy evaluation and cryptography                            |
| RBAC            | Role evaluation                                               |
| ABAC            | Attribute evaluation                                          |
| Identity        | Authentication and identity evidence                          |
| Tenancy         | Membership and authoritative scope                            |
| Books           | Book lifecycle and configuration                              |
| Documents       | Templates, rendering, signatures and document storage         |
| Database        | Persistence, locks and transactions                           |
| Events          | Event transport and delivery                                  |
| Notifications   | Notification delivery                                         |
| Offline Sync    | Replication and conflict resolution                           |
| Intelligence    | Inference and recommendation algorithms                       |
| Multimodal      | OCR+, extraction and interpretation                           |
| Integrations    | External provider communication                               |
| Monetization    | Subscription and entitlement decisions                        |
| Gateway         | Transport request routing                                     |
| Wire            | Canonical serialization                                       |

### 8\. Dependency direction

The intended dependency direction is:

```text
Worker / Local Runtime / Application Host
                  │
                  ▼
          Automation Hands
                  │
          ┌───────┴────────┐
          ▼                ▼
      Automation       Application
      contracts        use cases
                           │
                           ▼
                  Authoritative domains
                  and platform services
```

Application must not simultaneously depend on Automation Hands if Automation Hands depends on Application.

Application hosts shall compose both packages.

The existing direct Assets and Accounting dependencies shall remain during migration, but their business-operation coordination should ultimately pass through shared Application use cases.

### PART II — COMPLETE DIRECTORY STRUCTURE

### 9\. Expanded root hierarchy

```text
rust/crates/application/automation-hands/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── AUTOMATION-HANDS-DESIGN.md
├── AUTOMATION-HANDS-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── standard.rs
│   ├── error.rs
│   ├── result.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── context/
│   ├── registry/
│   ├── descriptors/
│   ├── parameters/
│   ├── dispatch/
│   ├── handlers/
│   ├── actions/
│   ├── defaults/
│   ├── occurrences/
│   ├── temporal/
│   ├── authority/
│   ├── security/
│   ├── entitlements/
│   ├── prerequisites/
│   ├── execution/
│   ├── outcomes/
│   ├── receipts/
│   ├── batches/
│   ├── checkpoints/
│   ├── idempotency/
│   ├── concurrency/
│   ├── recovery/
│   ├── reconciliation/
│   ├── documents/
│   ├── calculations/
│   ├── workflows/
│   ├── events/
│   ├── intelligence/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── integrations/
│   ├── privacy/
│   ├── resources/
│   ├── observability/
│   ├── compatibility/
│   └── verification/
│
├── contracts/
├── specifications/
├── templates/
├── configuration/
├── locales/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

These are proposed logical modules. Small related components may be consolidated into individual files where separate files would introduce unnecessary indirection.

No empty production modules shall be created merely to satisfy the directory hierarchy.

### PART III — FOUNDATION AND CONTRACTS

### 10\. Foundation

```text
src/foundation/
├── mod.rs
├── action_identity.rs
├── action_revision.rs
├── action_reference.rs
├── handler_reference.rs
├── operation_reference.rs
├── execution_reference.rs
├── occurrence_reference.rs
├── template_reference.rs
├── correlation_binding.rs
├── causation_binding.rs
├── provenance_binding.rs
└── invariants.rs
```

Automation Hands owns action-specific binding identities and metadata.

It shall reuse universal identifiers, timestamps and monetary representations from Common.

### 11\. Contracts

```text
src/contracts/
├── mod.rs
├── action_contract.rs
├── handler_contract.rs
├── descriptor_contract.rs
├── parameter_contract.rs
├── outcome_contract.rs
├── receipt_contract.rs
├── template_contract.rs
│
├── ports/
│   ├── mod.rs
│   ├── application_port.rs
│   ├── automation_port.rs
│   ├── authority_port.rs
│   ├── capability_port.rs
│   └── outcome_resolution_port.rs
│
└── compatibility/
    ├── mod.rs
    ├── step_handler_binding.rs
    ├── legacy_request_binding.rs
    └── legacy_result_binding.rs
```

The existing `StepHandler` trait belongs to Automation.

Automation Hands shall implement or adapt that contract rather than establish a competing rule-execution interface.

### 12\. Execution context

```text
src/context/
├── mod.rs
├── action_context.rs
├── occurrence_context.rs
├── application_context_binding.rs
├── context_validation.rs
│
├── identity/
│   ├── mod.rs
│   ├── rule_owner_reference.rs
│   ├── initiating_actor.rs
│   ├── executing_service.rs
│   └── delegated_actor.rs
│
├── scope/
│   ├── mod.rs
│   ├── book_scope_binding.rs
│   ├── organisation_scope_binding.rs
│   ├── deployment_scope_binding.rs
│   └── verified_scope_binding.rs
│
├── revisions/
│   ├── mod.rs
│   ├── rule_revision.rs
│   ├── step_revision.rs
│   ├── configuration_revision.rs
│   ├── action_revision.rs
│   └── policy_revision.rs
│
└── evidence/
    ├── mod.rs
    ├── authority_evidence.rs
    ├── trigger_evidence.rs
    ├── occurrence_evidence.rs
    └── context_provenance.rs
```

Every protected action shall execute under a verified context.

A rule's existence is not sufficient evidence that its action remains authorised.

### PART IV — ACTION REGISTRATION AND DISCOVERY

### 13\. Action registry

```text
src/registry/
├── mod.rs
├── action_registry.rs
├── registry_builder.rs
├── action_registration.rs
├── action_resolution.rs
├── action_catalogue.rs
├── registry_snapshot.rs
├── registry_validation.rs
│
├── availability/
│   ├── mod.rs
│   ├── capability_availability.rs
│   ├── dependency_availability.rs
│   ├── entitlement_availability.rs
│   └── deployment_availability.rs
│
└── revisions/
    ├── mod.rs
    ├── action_revision_resolution.rs
    ├── action_alias.rs
    └── deprecated_action.rs
```

The existing `ACTIONS` constant shall be replaced internally by a single authoritative registry.

Legacy consumers shall continue receiving compatible action listings until migrated.

The catalogue and dispatcher must never disagree about which actions exist.

### 14\. Action descriptors

```text
src/descriptors/
├── mod.rs
├── action_descriptor.rs
├── action_metadata.rs
├── action_category.rs
├── action_parameter_descriptor.rs
├── action_output_descriptor.rs
├── action_effect_descriptor.rs
├── action_authority_descriptor.rs
├── action_dependency_descriptor.rs
├── action_recovery_descriptor.rs
├── action_resource_descriptor.rs
└── action_compatibility_descriptor.rs
```

Every action descriptor shall establish:

| Property            | Meaning                                       |
| ------------------- | --------------------------------------------- |
| Action identity     | Stable machine-readable name                  |
| Revision            | Applicable action contract                    |
| Display name        | Localised human-readable description          |
| Parameters          | Accepted input contract                       |
| Operation           | Authoritative Application use case            |
| Effects             | Read-only, operational, financial or external |
| Authority           | Required permissions and obligations          |
| Dependencies        | Required capabilities                         |
| Offline eligibility | Applicable execution restrictions             |
| Idempotency         | Repetition semantics                          |
| Recovery            | Outcome-resolution requirements               |
| Resources           | Expected workload characteristics             |
| Availability        | Whether the action can actually execute       |

### 15\. Action parameters

```text
src/parameters/
├── mod.rs
├── parameter_binding.rs
├── parameter_validation.rs
├── parameter_resolution.rs
├── parameter_schema_binding.rs
├── required_parameter.rs
├── optional_parameter.rs
├── parameter_defaults.rs
├── reference_parameter.rs
├── temporal_parameter.rs
├── monetary_parameter_binding.rs
├── parameter_redaction.rs
└── parameter_fingerprint_binding.rs
```

Missing, malformed and explicitly empty parameters must remain distinguishable.

The existing `ActionRequest::setting()` returns an empty string when a value is absent or is not a string. Financially significant parameters shall use stronger typed validation.

### 16\. Dispatch

```text
src/dispatch/
├── mod.rs
├── action_dispatcher.rs
├── dispatch_request.rs
├── dispatch_context.rs
├── dispatch_resolution.rs
├── dispatch_validation.rs
├── dispatch_authorization.rs
├── dispatch_invocation.rs
├── dispatch_outcome.rs
└── unsupported_action.rs
```

Unknown, unavailable or unauthorised actions shall never be recorded as completed.

### 17\. Handlers

```text
src/handlers/
├── mod.rs
├── engine_actions.rs
├── handler_adapter.rs
├── registered_handler.rs
├── application_handler.rs
├── legacy_handler.rs
├── read_only_handler.rs
├── operation_handler.rs
├── batch_handler.rs
└── handler_verification.rs
```

The existing `EngineActions` public interface shall remain compatible while its internal responsibilities are separated.

Handlers shall remain thin bindings. They must not accumulate business algorithms.

### PART V — ACTION CATALOGUE

### 18\. Complete action hierarchy

```text
src/actions/
├── mod.rs
├── accounting/
├── ledger/
├── assets/
├── liabilities/
├── equity/
├── ownership/
├── finance/
├── banking/
├── payments/
├── receivables/
├── payables/
├── invoicing/
├── treasury/
├── investment/
├── taxation/
├── payroll/
├── costing/
├── budgeting/
├── insurance/
├── pensions/
├── actuarial/
├── risk/
├── reporting/
├── consolidation/
├── catalogue/
├── procurement/
├── sales/
├── inventory/
├── manufacturing/
├── transport/
├── logistics/
├── contracts/
├── projects/
├── services/
├── property/
├── environmental/
├── nonprofit/
├── partnerships/
├── governance/
├── compliance/
├── audit/
├── data/
├── documents/
├── notifications/
├── integrations/
└── administration/
```

The catalogue below describes proposed action bindings. Only `post_depreciation` and `close_period` are verified as existing executable actions in this crate.

All other actions require verified owning capabilities and approved contracts before registration as available.

### 19\. Accounting actions

```text
src/actions/accounting/
├── mod.rs
├── prepare_journal.rs
├── submit_journal.rs
├── recurring_transaction.rs
├── recurring_accrual.rs
├── release_prepayment.rs
├── prepare_adjustment.rs
├── prepare_reclassification.rs
├── prepare_correction.rs
├── authorized_reversal.rs
├── reconcile_accounts.rs
│
└── period_end/
    ├── mod.rs
    ├── prepare_period_end.rs
    ├── verify_prerequisites.rs
    ├── close_period.rs
    └── closing_outcome.rs
```

Accounting determines financial treatment. Application coordinates posting. Automation Hands binds approved rule actions to those operations.

### 20\. Ledger actions

```text
src/actions/ledger/
├── mod.rs
├── submit_approved_operation.rs
├── verify_commitment.rs
├── resolve_commitment_status.rs
├── request_integrity_verification.rs
└── prepare_ledger_report.rs
```

There shall be no action capable of directly inserting arbitrary ledger rows, deleting committed entries or bypassing Accounting and Security.

### 21\. Asset actions

```text
src/actions/assets/
├── mod.rs
│
├── depreciation/
│   ├── mod.rs
│   ├── post_depreciation.rs
│   ├── prepare_depreciation.rs
│   ├── depreciation_batch_binding.rs
│   ├── depreciation_outcome.rs
│   └── depreciation_recovery.rs
│
├── amortisation/
│   ├── mod.rs
│   ├── prepare_amortisation.rs
│   └── post_amortisation.rs
│
├── valuation/
│   ├── mod.rs
│   ├── request_valuation.rs
│   ├── prepare_impairment.rs
│   └── prepare_revaluation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── prepare_asset_inspection.rs
    ├── prepare_maintenance_operation.rs
    ├── prepare_disposal.rs
    └── reconcile_assets.rs
```

Depreciation and amortisation methods shall remain with Assets and the applicable calculation owners.

### 22\. Liabilities, equity and ownership

```text
src/actions/liabilities/
├── mod.rs
├── prepare_liability_measurement.rs
├── prepare_provision.rs
├── prepare_liability_adjustment.rs
└── reconcile_liabilities.rs

src/actions/equity/
├── mod.rs
├── prepare_capital_operation.rs
├── prepare_distribution.rs
└── reconcile_equity.rs

src/actions/ownership/
├── mod.rs
├── prepare_ownership_report.rs
├── verify_ownership_evidence.rs
└── reconcile_ownership.rs
```

Ownership changes and distributions require the applicable authoritative approval and legal evidence.

### 23\. Finance and investment

```text
src/actions/finance/
├── mod.rs
├── prepare_financial_analysis.rs
├── prepare_financing_scenario.rs
├── request_investment_appraisal.rs
└── prepare_financial_forecast.rs

src/actions/investment/
├── mod.rs
├── request_portfolio_valuation.rs
├── prepare_investment_income.rs
├── prepare_impairment_assessment.rs
├── prepare_portfolio_report.rs
└── reconcile_investments.rs
```

These actions shall not independently initiate investment trades or transfer user funds.

### 24\. Banking and payments

```text
src/actions/banking/
├── mod.rs
├── import_bank_statement.rs
├── process_bank_observation.rs
├── prepare_bank_reconciliation.rs
├── prepare_bank_charge.rs
└── prepare_interest_recognition.rs

src/actions/payments/
├── mod.rs
├── process_payment_observation.rs
├── verify_payment_evidence.rs
├── allocate_confirmed_payment.rs
├── prepare_payment_receipt.rs
├── reconcile_cash_collection.rs
└── reconcile_pos_records.rs
```

Vimbai shall automate recording, verification, allocation and reconciliation without becoming a money-transfer or custodial platform.

### 25\. Receivables and payables

```text
src/actions/receivables/
├── mod.rs
├── prepare_receivable_statement.rs
├── prepare_ageing_report.rs
├── allocate_confirmed_receipt.rs
├── prepare_impairment_assessment.rs
└── reconcile_receivables.rs

src/actions/payables/
├── mod.rs
├── prepare_payable_statement.rs
├── prepare_ageing_report.rs
├── process_supplier_invoice.rs
├── allocate_confirmed_settlement.rs
└── reconcile_payables.rs
```

### 26\. Invoicing

```text
src/actions/invoicing/
├── mod.rs
├── prepare_recurring_invoice.rs
├── issue_approved_invoice.rs
├── prepare_credit_note.rs
├── prepare_debit_note.rs
├── distribute_issued_invoice.rs
├── prepare_customer_statement.rs
└── reconcile_invoices.rs
```

A recurring invoice shall preserve its own occurrence identity. Replaying a monthly rule must not create a second invoice for the same contractual occurrence.

### 27\. Treasury

```text
src/actions/treasury/
├── mod.rs
├── prepare_cash_position.rs
├── prepare_liquidity_forecast.rs
├── prepare_debt_schedule.rs
├── prepare_interest_accrual.rs
├── request_foreign_exchange_valuation.rs
├── prepare_treasury_report.rs
└── reconcile_treasury.rs
```

### 28\. Taxation

```text
src/actions/taxation/
├── mod.rs
├── prepare_tax_calculation.rs
├── prepare_tax_return.rs
├── validate_tax_return.rs
├── submit_approved_return.rs
├── process_tax_assessment.rs
├── process_tax_payment_evidence.rs
└── reconcile_taxation.rs
```

Tax rates, filing deadlines, jurisdictions and statutory rules shall remain with authoritative Taxation and Common components.

External submissions shall require verified authority and provider confirmation.

### 29\. Payroll

```text
src/actions/payroll/
├── mod.rs
│
├── preparation/
│   ├── mod.rs
│   ├── prepare_payroll.rs
│   ├── collect_attendance_binding.rs
│   ├── collect_timesheet_binding.rs
│   └── validate_payroll_inputs.rs
│
├── processing/
│   ├── mod.rs
│   ├── calculate_payroll_binding.rs
│   ├── submit_payroll_review.rs
│   └── commit_approved_payroll.rs
│
├── documents/
│   ├── mod.rs
│   ├── prepare_payslips.rs
│   ├── distribute_payslips.rs
│   └── prepare_statutory_report.rs
│
└── reconciliation/
    ├── mod.rs
    ├── reconcile_payroll.rs
    └── process_payment_evidence.rs
```

The payroll handler shall not calculate salaries, deductions, pensions or taxes itself.

### 30\. Costing

```text
src/actions/costing/
├── mod.rs
├── collect_cost_facts.rs
├── prepare_cost_allocation.rs
├── prepare_job_costing.rs
├── prepare_process_costing.rs
├── prepare_product_costing.rs
├── prepare_service_costing.rs
├── prepare_variance_report.rs
└── reconcile_costs.rs
```

### 31\. Budgeting

```text
src/actions/budgeting/
├── mod.rs
├── prepare_budget.rs
├── prepare_budget_revision.rs
├── prepare_forecast.rs
├── prepare_budget_comparison.rs
├── prepare_budget_report.rs
└── prepare_scenario_analysis.rs
```

Budgeting actions shall respect the Book's applicable entitlement and configuration.

No commercial subscription prices shall be embedded in Automation Hands.

### 32\. Insurance

```text
src/actions/insurance/
├── mod.rs
├── prepare_premium_operation.rs
├── prepare_policy_review.rs
├── process_claim_evidence.rs
├── request_reserve_valuation.rs
├── prepare_reinsurance_statement.rs
├── prepare_insurance_report.rs
└── reconcile_insurance.rs
```

### 33\. Pensions

```text
src/actions/pensions/
├── mod.rs
├── prepare_contributions.rs
├── prepare_benefit_operation.rs
├── request_pension_valuation.rs
├── prepare_funding_assessment.rs
├── prepare_pension_statement.rs
└── reconcile_pensions.rs
```

### 34\. Actuarial actions

```text
src/actions/actuarial/
├── mod.rs
├── request_actuarial_valuation.rs
├── request_mortality_analysis.rs
├── request_longevity_analysis.rs
├── request_probability_analysis.rs
├── request_liability_projection.rs
├── request_reserve_projection.rs
├── request_sensitivity_analysis.rs
├── request_stress_scenario.rs
├── prepare_assumption_review.rs
├── prepare_actuarial_report.rs
└── submit_valuation_review.rs
```

Each actuarial invocation shall preserve the authoritative model reference, assumptions, valuation date, input revision and result provenance.

No actuarial mathematics shall be implemented here.

### 35\. Risk

```text
src/actions/risk/
├── mod.rs
├── request_risk_assessment.rs
├── request_exposure_analysis.rs
├── request_sensitivity_analysis.rs
├── request_stress_test.rs
├── prepare_risk_report.rs
└── prepare_control_review.rs
```

These shall execute approved rules and user-configured assessments rather than introduce hardcoded industry-specific thresholds or unsolicited watchpoints.

### 36\. Reporting

```text
src/actions/reporting/
├── mod.rs
│
├── financial/
│   ├── mod.rs
│   ├── prepare_financial_position.rs
│   ├── prepare_income_statement.rs
│   ├── prepare_comprehensive_income.rs
│   ├── prepare_cash_flow.rs
│   ├── prepare_changes_in_equity.rs
│   ├── prepare_trial_balance.rs
│   └── prepare_disclosures.rs
│
├── operational/
│   ├── mod.rs
│   ├── prepare_operational_report.rs
│   ├── prepare_performance_report.rs
│   └── prepare_management_report.rs
│
├── historical/
│   ├── mod.rs
│   ├── prepare_as_of_report.rs
│   └── prepare_comparative_report.rs
│
└── delivery/
    ├── mod.rs
    ├── export_report.rs
    └── distribute_approved_report.rs
```

### 37\. Consolidation

```text
src/actions/consolidation/
├── mod.rs
├── prepare_consolidation.rs
├── request_currency_translation.rs
├── prepare_intercompany_matching.rs
├── prepare_eliminations.rs
├── prepare_consolidated_report.rs
└── reconcile_consolidation.rs
```

### PART VI — COMMERCIAL AND OPERATIONAL ACTIONS

### 38\. Catalogue

```text
src/actions/catalogue/
├── mod.rs
├── import_catalogue_binding.rs
├── prepare_catalogue_revision.rs
├── prepare_price_revision.rs
├── publish_approved_catalogue.rs
└── prepare_catalogue_report.rs
```

### 39\. Procurement

```text
src/actions/procurement/
├── mod.rs
├── prepare_purchase_requisition.rs
├── prepare_request_for_quotation.rs
├── prepare_quotation_comparison.rs
├── prepare_purchase_order.rs
├── issue_approved_purchase_order.rs
├── process_goods_receipt.rs
├── process_service_receipt.rs
├── process_supplier_invoice.rs
├── request_two_way_matching.rs
├── request_three_way_matching.rs
├── prepare_discrepancy_review.rs
└── reconcile_procurement.rs
```

A procurement automation shall not approve its own purchase unless the authoritative security and governance policy explicitly permits that operation.

### 40\. Sales

```text
src/actions/sales/
├── mod.rs
├── prepare_quotation.rs
├── process_quotation_acceptance.rs
├── prepare_sales_order.rs
├── coordinate_approved_fulfilment.rs
├── process_delivery_confirmation.rs
├── prepare_sales_invoice.rs
├── process_sales_return.rs
└── reconcile_sales.rs
```

### 41\. Inventory

```text
src/actions/inventory/
├── mod.rs
│
├── receiving/
│   ├── mod.rs
│   ├── prepare_expected_receipt.rs
│   ├── process_goods_receipt.rs
│   └── prepare_receiving_inspection.rs
│
├── fulfilment/
│   ├── mod.rs
│   ├── reserve_approved_stock.rs
│   ├── allocate_approved_stock.rs
│   ├── prepare_pick_list.rs
│   ├── prepare_packing_list.rs
│   └── process_goods_issue.rs
│
├── transfers/
│   ├── mod.rs
│   ├── prepare_stock_transfer.rs
│   ├── process_transfer_dispatch.rs
│   └── process_transfer_receipt.rs
│
├── control/
│   ├── mod.rs
│   ├── prepare_stocktake.rs
│   ├── prepare_cycle_count.rs
│   ├── prepare_stock_adjustment.rs
│   ├── prepare_quality_review.rs
│   ├── prepare_recall_operation.rs
│   └── prepare_disposal_operation.rs
│
├── valuation/
│   ├── mod.rs
│   ├── request_inventory_valuation.rs
│   ├── prepare_landed_cost.rs
│   ├── prepare_write_down.rs
│   └── reconcile_inventory_cost.rs
│
└── planning/
    ├── mod.rs
    ├── request_demand_forecast.rs
    ├── prepare_replenishment.rs
    ├── prepare_material_requirements.rs
    └── prepare_inventory_report.rs
```

Automation Hands shall never independently determine available stock, cost layers, ownership or physical custody.

### 42\. Manufacturing

```text
src/actions/manufacturing/
├── mod.rs
├── prepare_production_order.rs
├── prepare_material_requirements.rs
├── prepare_material_reservation.rs
├── process_material_issue.rs
├── process_material_return.rs
├── process_production_output.rs
├── process_finished_goods_receipt.rs
├── process_scrap_evidence.rs
├── prepare_production_cost.rs
└── reconcile_manufacturing.rs
```

### 43\. Transport

```text
src/actions/transport/
├── mod.rs
│
├── passenger/
│   ├── mod.rs
│   ├── prepare_passenger_manifest.rs
│   ├── prepare_ticket_document.rs
│   ├── process_ticket_validation.rs
│   └── reconcile_fare_collection.rs
│
├── freight/
│   ├── mod.rs
│   ├── prepare_freight_order.rs
│   ├── prepare_cargo_manifest.rs
│   ├── process_custody_evidence.rs
│   └── process_delivery_evidence.rs
│
├── operations/
│   ├── mod.rs
│   ├── prepare_trip_operation.rs
│   ├── prepare_vehicle_assignment.rs
│   ├── prepare_driver_assignment.rs
│   ├── prepare_inspection.rs
│   ├── prepare_maintenance_operation.rs
│   └── process_fuel_observation.rs
│
└── financial/
    ├── mod.rs
    ├── prepare_transport_cost.rs
    ├── prepare_transport_invoice.rs
    ├── prepare_driver_payroll.rs
    └── reconcile_transport_remittance.rs
```

Automation Hands shall not directly control vehicles, aircraft, railway signalling or other safety-critical machinery.

Its responsibility is authorised administrative, operational and financial coordination.

### 44\. Logistics

```text
src/actions/logistics/
├── mod.rs
├── prepare_shipment.rs
├── prepare_shipment_manifest.rs
├── prepare_custody_transfer.rs
├── process_delivery_confirmation.rs
├── prepare_customs_document.rs
├── prepare_freight_cost.rs
└── reconcile_shipments.rs
```

### 45\. Contracts

```text
src/actions/contracts/
├── mod.rs
├── prepare_contract_review.rs
├── prepare_contract_renewal.rs
├── prepare_obligation_review.rs
├── prepare_performance_report.rs
├── prepare_contract_amendment.rs
└── prepare_contract_completion.rs
```

Contract preparation shall not constitute legal execution or electronic signature.

### 46\. Projects, services and property

```text
src/actions/projects/
├── mod.rs
├── prepare_project_report.rs
├── prepare_milestone_review.rs
├── prepare_project_cost.rs
├── prepare_progress_certificate.rs
└── prepare_project_invoice.rs

src/actions/services/
├── mod.rs
├── prepare_recurring_service.rs
├── process_service_completion.rs
├── prepare_service_cost.rs
└── prepare_service_invoice.rs

src/actions/property/
├── mod.rs
├── prepare_rental_invoice.rs
├── prepare_lease_review.rs
├── prepare_property_inspection.rs
├── prepare_property_valuation.rs
└── reconcile_property_records.rs
```

### 47\. Environmental

```text
src/actions/environmental/
├── mod.rs
├── collect_activity_evidence.rs
├── request_resource_consumption_analysis.rs
├── request_emissions_calculation.rs
├── prepare_waste_report.rs
├── prepare_environmental_cost.rs
└── prepare_environmental_report.rs
```

### PART VII — ORGANISATIONAL ACTIONS

### 48\. Nonprofit and community

```text
src/actions/nonprofit/
├── mod.rs
├── prepare_donation_receipt.rs
├── prepare_grant_report.rs
├── prepare_restricted_fund_statement.rs
├── prepare_membership_statement.rs
├── prepare_programme_report.rs
└── reconcile_grants.rs
```

### 49\. Partnerships and governance

```text
src/actions/partnerships/
├── mod.rs
├── prepare_partner_statement.rs
├── prepare_contribution_report.rs
└── prepare_distribution_review.rs

src/actions/governance/
├── mod.rs
├── prepare_governance_report.rs
├── prepare_approval_request.rs
├── prepare_delegation_review.rs
└── collect_governance_evidence.rs
```

### 50\. Compliance and audit

```text
src/actions/compliance/
├── mod.rs
├── prepare_compliance_assessment.rs
├── collect_compliance_evidence.rs
├── prepare_regulatory_submission.rs
├── submit_approved_filing.rs
└── prepare_remediation_review.rs

src/actions/audit/
├── mod.rs
├── collect_audit_evidence.rs
├── request_integrity_verification.rs
├── prepare_audit_working_paper.rs
├── prepare_audit_report.rs
└── prepare_corrective_action.rs
```

Automation shall not falsely certify compliance, issue an independent audit opinion or approve its own audit evidence.

### 51\. Data and administration

```text
src/actions/data/
├── mod.rs
├── prepare_data_import.rs
├── validate_import_binding.rs
├── prepare_data_export.rs
├── prepare_data_quality_report.rs
└── reconcile_imported_data.rs

src/actions/administration/
├── mod.rs
├── request_backup.rs
├── request_backup_verification.rs
├── prepare_restoration_review.rs
├── prepare_configuration_review.rs
└── prepare_administrative_report.rs
```

Backup, restoration and data maintenance implementations remain with their authoritative components.

### PART VIII — DEFAULT AUTOMATION RULES

### 52\. Expand existing `standard.rs`

```text
src/defaults/
├── mod.rs
├── standard_rule_binding.rs
├── default_catalogue.rs
├── default_descriptor.rs
├── applicability_binding.rs
│
├── templates/
│   ├── mod.rs
│   ├── template_reference.rs
│   ├── template_revision.rs
│   ├── template_resolution.rs
│   └── template_validation.rs
│
├── installation/
│   ├── mod.rs
│   ├── installation_request.rs
│   ├── installation_identity.rs
│   ├── installation_plan.rs
│   ├── atomic_installation_binding.rs
│   ├── installation_outcome.rs
│   └── installation_recovery.rs
│
├── preservation/
│   ├── mod.rs
│   ├── user_override_binding.rs
│   ├── disabled_rule_preservation.rs
│   ├── deleted_rule_preservation.rs
│   └── customization_preservation.rs
│
└── migration/
    ├── mod.rs
    ├── legacy_name_resolution.rs
    ├── template_identity_migration.rs
    ├── revision_migration.rs
    └── migration_verification.rs
```

The existing `standard.rs` shall remain a compatibility facade.

### 53\. Stable default installation identity

The current implementation identifies existing rules using their display names.

The target identity shall instead be based on an authoritative combination of:

```text
Book identity
Default template identity
Installation lineage
```

Template revisions shall not automatically create another installation.

A user may rename, disable or customise a rule without losing its installation identity.

### 54\. Concurrent installation

Installer ASame Book and template

Installer BSame Book and template

Authoritative atomic installation

Created

Already installed

Exactly one installed rule for the intended template identity.

Database and Automation must provide the atomic installation guarantee. Automation Hands shall consume it rather than implement a separate locking mechanism.

### 55\. Default rule catalogue

| Rule                            | Existing status | Target behaviour                     |
| ------------------------------- | --------------- | ------------------------------------ |
| Monthly depreciation            | Implemented     | Enabled under applicable Book policy |
| Monthly period closing          | Implemented     | Enabled with verified prerequisites  |
| Recurring amortisation          | Proposed        | Configurable                         |
| Recurring accruals              | Proposed        | Configurable                         |
| Prepayment releases             | Proposed        | Configurable                         |
| Recurring invoices              | Proposed        | Configurable                         |
| Payroll preparation             | Proposed        | Configurable                         |
| Financial report preparation    | Proposed        | Configurable                         |
| Bank reconciliation             | Proposed        | Configurable                         |
| Inventory count preparation     | Proposed        | Configurable                         |
| Actuarial valuation preparation | Proposed        | Configurable                         |
| Tax return preparation          | Proposed        | Configurable                         |

New rules shall not be enabled indiscriminately for every Book.

Default applicability must be derived from approved Book capabilities, configuration, authority and entitlement.

### PART IX — OCCURRENCES AND TIME

### 56\. Occurrence binding

```text
src/occurrences/
├── mod.rs
├── occurrence_binding.rs
├── occurrence_identity.rs
├── occurrence_context.rs
├── occurrence_revision.rs
├── occurrence_reference.rs
├── step_occurrence.rs
├── child_operation_identity.rs
├── occurrence_validation.rs
├── occurrence_receipt_binding.rs
└── occurrence_recovery_binding.rs
```

Automation remains the authoritative owner of scheduled occurrences.

Automation Hands shall consume the occurrence identity and derive stable child-operation identities where required.

### 57\. Temporal binding

```text
src/temporal/
├── mod.rs
├── temporal_context.rs
├── scheduled_time_binding.rs
├── execution_time_binding.rs
├── effective_time_binding.rs
├── recorded_time_binding.rs
├── calendar_binding.rs
├── timezone_binding.rs
├── accounting_period_binding.rs
├── period_resolution.rs
├── period_validation.rs
├── missed_occurrence_binding.rs
└── temporal_verification.rs
```

### 58\. Separate scheduled and execution time

The existing implementation derives `last_month` from `now`.

That can produce the wrong accounting period when an occurrence is delayed.

| Property                            | Example         |
| ----------------------------------- | --------------- |
| Scheduled occurrence                | 1 December 2026 |
| Actual execution                    | 5 January 2027  |
| Intended accounting period          | November 2026   |
| Incorrect execution-time resolution | December 2026   |

The intended accounting period shall be resolved from the original scheduled occurrence and applicable calendar policy, not recalculated from the retry date.

### 59\. Calendar requirements

Automation Hands shall consume authoritative calendar support for calendar months, financial periods, fiscal years, time zones, leap years, irregular periods and applicable business calendars.

It shall not implement its own calendar engine or assume that every accounting period is a Gregorian calendar month.

The existing monthly interface shall remain supported.

### PART X — SECURITY AND AUTHORITY

### 60\. Authority

```text
src/authority/
├── mod.rs
├── action_authority.rs
├── authority_context.rs
├── authority_binding.rs
│
├── delegation/
│   ├── mod.rs
│   ├── delegation_reference.rs
│   ├── delegation_scope.rs
│   ├── delegation_validation.rs
│   ├── delegation_expiration.rs
│   └── delegation_revocation.rs
│
├── actors/
│   ├── mod.rs
│   ├── rule_creator_binding.rs
│   ├── rule_approver_binding.rs
│   ├── service_actor_binding.rs
│   └── execution_actor_binding.rs
│
└── verification/
    ├── mod.rs
    ├── occurrence_authority.rs
    ├── action_authority_verification.rs
    └── commitment_authority_binding.rs
```

### 61\. Security integration

```text
src/security/
├── mod.rs
├── security_contract_binding.rs
├── security_context_binding.rs
├── decision_binding.rs
├── obligation_binding.rs
├── action_enforcement.rs
├── parameter_security_binding.rs
├── approval_binding.rs
├── step_up_binding.rs
├── offline_authority_binding.rs
├── evidence_binding.rs
└── security_failure.rs
```

| Security decision | Required behaviour                     |
| ----------------- | -------------------------------------- |
| Permit            | Invoke authorised operation            |
| Deny              | Refuse action                          |
| Approval required | Return pending approval                |
| Step-up required  | Await additional evidence              |
| Indeterminate     | Do not grant protected execution       |
| Not applicable    | Apply authoritative policy composition |

### 62\. Prevent privilege escalation

An automation rule must not gain more authority than its approved delegation.

Changing action parameters, changing the action identity, editing the Book scope or modifying the rule revision may invalidate previous approval.

Execution shall not rely on the permissions of a privileged worker process.

The worker's service identity and the rule's delegated authority are separate.

### 63\. Entitlements

```text
src/entitlements/
├── mod.rs
├── action_entitlement_binding.rs
├── book_entitlement_binding.rs
├── capability_entitlement_binding.rs
├── entitlement_validation.rs
└── entitlement_outcome.rs
```

Commercial eligibility must be evaluated through the authoritative Monetization contract.

Existing financial records shall not be modified or deleted because an entitlement expires.

### PART XI — PREREQUISITES AND EXECUTION

### 64\. Prerequisite binding

```text
src/prerequisites/
├── mod.rs
├── prerequisite_descriptor.rs
├── prerequisite_binding.rs
├── prerequisite_resolution.rs
├── prerequisite_outcome.rs
├── dependency_reference.rs
├── dependency_completion_binding.rs
├── approval_prerequisite.rs
├── financial_prerequisite.rs
└── prerequisite_verification.rs
```

Automation Hands may describe and verify action prerequisites through authoritative interfaces.

It shall not establish a competing dependency scheduler.

### 65\. Execution

```text
src/execution/
├── mod.rs
├── action_execution.rs
├── execution_request.rs
├── execution_preparation.rs
├── application_invocation.rs
├── execution_outcome.rs
│
├── modes/
│   ├── mod.rs
│   ├── immediate_binding.rs
│   ├── deferred_binding.rs
│   ├── background_binding.rs
│   └── batch_binding.rs
│
└── controls/
    ├── mod.rs
    ├── cancellation_binding.rs
    ├── deadline_binding.rs
    ├── retry_binding.rs
    └── resource_binding.rs
```

### 66\. Universal action lifecycle

Receive action occurrenceAutomation supplies rule, step and occurrence identity

Resolve registered actionVerify action revision and availability

Validate parametersReject malformed or unsupported inputs

Verify context and authoritySecurity, Book, organisation and entitlement

Verify prerequisitesUse authoritative completion evidence

Invoke ApplicationExecute the shared business operation

Resolve authoritative outcomeDistinguish commitment from attempted execution

Return structured resultAutomation records the resulting run state

### PART XII — DEPRECIATION AND PERIOD CLOSING

### 67\. Strengthen existing depreciation action

The current action processes all returned active assets and counts successful, already-recorded and failed charges.

The expanded implementation shall retain the ability to process independent assets without unnecessarily stopping the entire batch.

However, the target operation must:

* Resolve the intended accounting period.

* Establish authoritative eligible assets for that period.

* Obtain a consistent or otherwise explicitly defined processing population.

* Process assets using stable child-operation identities.

* Delegate calculations and recognition to authoritative components.

* Preserve individual commitment receipts.

* Distinguish valid no-work results from malformed responses.

* Record incomplete and uncertain outcomes.

* Resume only outstanding work.

* Return authoritative batch completion evidence.

Eligibility must not depend solely on whether an asset is currently marked active. Historical depreciation may require considering acquisition, disposal and holding dates applicable to the intended period.

### 68\. Depreciation batch example

Illustrative operation: 10,000 eligible assets

Committed

### 9,800

Previously committed

### 150

Rejected

### 30

Uncertain

### 20

Established financial outcomes

99.5%

Unresolved assets

50

The batch is partially completed. The remaining assets require rejection resolution or commitment reconciliation.

The 9,950 established outcomes must not be repeated merely because 50 assets remain unresolved.

### 69\. Correct period closing

The existing default rules schedule depreciation and closing at the same instant.

This creates a potential ordering problem. Closing may occur before depreciation finishes unless another authoritative component establishes the required dependency.

Period-end occurrence

Depreciation

Accruals and prepayments

Other required operations

Accounting close eligibility

EligibleInvoke close-period operation

UnresolvedReturn pending prerequisite

Accounting must define which prerequisites are mandatory.

The closing operation must revalidate eligibility within the authoritative transaction boundary to prevent concurrent changes from invalidating an earlier check.

### 70\. Continuous reporting

Automatic period closing shall not be a prerequisite for viewing reports.

Users must be able to obtain statements at any supported minute, hour, day, month or year.

Automation Hands shall support scheduled report generation and distribution using the same reporting operations available to interactive users.

Reports shall identify their authoritative checkpoint and distinguish committed, pending, provisional and forecast information.

### PART XIII — OUTCOMES AND RECEIPTS

### 71\. Structured outcomes

```text
src/outcomes/
├── mod.rs
├── action_outcome.rs
├── outcome_mapping.rs
├── completed.rs
├── already_completed.rs
├── no_work.rs
├── rejected.rs
├── pending_approval.rs
├── pending_prerequisite.rs
├── deferred.rs
├── partially_completed.rs
├── uncertain.rs
├── cancelled.rs
├── unavailable.rs
└── recovery_required.rs
```

| Outcome              | Meaning                                   |
| -------------------- | ----------------------------------------- |
| Completed            | Required effects established              |
| Already completed    | Original effect independently established |
| No work              | Valid operation with nothing applicable   |
| Rejected             | Authoritative refusal                     |
| Pending approval     | Required approval absent                  |
| Pending prerequisite | Required preceding operation incomplete   |
| Deferred             | Execution must occur later                |
| Partially completed  | Some required effects established         |
| Uncertain            | Commitment outcome not yet known          |
| Cancelled            | Remaining execution cancelled             |
| Unavailable          | Required capability unavailable           |
| Recovery required    | Operation must be reconciled or resumed   |

The authoritative Automation domain must understand these outcomes before the expanded handler contract becomes normative.

### 72\. Receipts

```text
src/receipts/
├── mod.rs
├── action_receipt.rs
├── operation_receipt_binding.rs
├── commitment_receipt_binding.rs
├── batch_receipt_binding.rs
├── no_work_evidence.rs
├── refusal_evidence.rs
├── receipt_reference.rs
├── receipt_verification.rs
└── receipt_redaction.rs
```

A receipt shall connect:

```text
Rule identity
Rule revision
Occurrence identity
Step identity
Action identity
Action revision
Application operation identity
Verified execution authority
Effective period
Authoritative result reference
Commitment evidence, where applicable
Final outcome
```

Automation Hands shall not maintain a competing financial ledger or audit ledger.

### PART XIV — BATCHES, CHECKPOINTS AND IDEMPOTENCY

### 73\. Batch binding

```text
src/batches/
├── mod.rs
├── batch_action.rs
├── batch_context.rs
├── batch_population_binding.rs
├── batch_partition_binding.rs
├── batch_item_identity.rs
├── batch_item_outcome.rs
├── batch_progress_binding.rs
├── batch_completion_binding.rs
└── batch_recovery_binding.rs
```

Large operations shall be partitioned and processed with bounded memory.

The authoritative Application and domain operations shall establish which items belong to a batch and how changes to that population are handled.

### 74\. Checkpoints

```text
src/checkpoints/
├── mod.rs
├── checkpoint_reference.rs
├── checkpoint_binding.rs
├── completed_item_binding.rs
├── pending_item_binding.rs
├── uncertain_item_binding.rs
├── checkpoint_resolution.rs
└── checkpoint_verification.rs
```

Automation Hands shall consume durable checkpoint mechanisms from Automation, Application and persistence infrastructure.

It shall not introduce a separate checkpoint database.

### 75\. Idempotency

```text
src/idempotency/
├── mod.rs
├── action_operation_key.rs
├── occurrence_key_binding.rs
├── child_operation_key.rs
├── parameter_fingerprint_binding.rs
├── duplicate_outcome_binding.rs
├── conflicting_replay.rs
├── commitment_lookup_binding.rs
└── replay_verification.rs
```

An action identity shall distinguish different legitimate effects while remaining stable across retries.

Conceptually:

```text
Operation identity =
    authoritative Book scope
    + occurrence identity
    + step identity
    + stable child-operation identity
```

This must use canonical, unambiguous encoding rather than unsafe concatenation of arbitrary strings.

### 75.1 Two levels of duplicate prevention

| Level                      | Purpose                                                                          |
| -------------------------- | -------------------------------------------------------------------------------- |
| Occurrence idempotency     | Prevent repeating the same rule step                                             |
| Business-effect uniqueness | Prevent separate occurrences from producing the same prohibited financial effect |

For example, two different rules might both request depreciation for the same asset and accounting period.

Even though the occurrence identities differ, the Assets and Ledger contracts must prevent duplicate depreciation where prohibited.

### PART XV — CONCURRENCY AND RECOVERY

### 76\. Concurrency

```text
src/concurrency/
├── mod.rs
├── execution_claim_binding.rs
├── concurrent_occurrence_binding.rs
├── expected_revision_binding.rs
├── resource_scope_binding.rs
├── authority_epoch_binding.rs
├── fencing_binding.rs
├── conflict_outcome.rs
└── concurrency_verification.rs
```

Automation Hands shall consume authoritative execution claims, transaction mechanisms and fencing guarantees.

It shall not implement a competing distributed lock manager.

### 77\. Recovery

```text
src/recovery/
├── mod.rs
├── recovery_request.rs
├── recovery_context.rs
├── recovery_binding.rs
│
├── interrupted/
│   ├── mod.rs
│   ├── interrupted_action.rs
│   ├── incomplete_action.rs
│   └── lost_response.rs
│
├── resolution/
│   ├── mod.rs
│   ├── resolve_operation_identity.rs
│   ├── resolve_commitment_status.rs
│   ├── resolve_completed_items.rs
│   └── resolve_remaining_work.rs
│
├── resumption/
│   ├── mod.rs
│   ├── authority_revalidation.rs
│   ├── prerequisite_revalidation.rs
│   └── resume_operation_binding.rs
│
└── verification/
    ├── mod.rs
    ├── recovered_outcome.rs
    └── recovery_verification.rs
```

### 78\. Crash after financial commitment

Automation occurrence begins

Financial commitment succeeds

Worker crashes before recording result

Recover original occurrence identity

Query authoritative commitment status

Return already-completed receiptNo duplicate financial posting

### 79\. Reconciliation

```text
src/reconciliation/
├── mod.rs
├── action_reconciliation.rs
├── occurrence_reconciliation.rs
├── application_outcome_binding.rs
├── financial_commitment_binding.rs
├── batch_reconciliation.rs
├── external_outcome_binding.rs
├── discrepancy_binding.rs
└── reconciliation_outcome.rs
```

Reconciliation shall establish what actually happened, rather than assume that a timeout means failure.

### PART XVI — UNIVERSAL DOCUMENT AUTOMATION

### 80\. Document action architecture

```text
src/actions/documents/
├── mod.rs
├── create_document.rs
├── import_document.rs
├── process_received_document.rs
├── request_document_extraction.rs
├── validate_document.rs
├── prepare_document_review.rs
├── submit_document_approval.rs
├── issue_approved_document.rs
├── distribute_document.rs
├── verify_document.rs
├── prepare_document_revision.rs
├── archive_eligible_document.rs
└── reconcile_document_operation.rs
```

### 81\. Document bindings

```text
src/documents/
├── mod.rs
├── document_action_context.rs
├── document_reference_binding.rs
├── document_revision_binding.rs
├── template_binding.rs
├── field_binding.rs
├── numbering_binding.rs
├── rendering_binding.rs
├── extraction_binding.rs
├── classification_binding.rs
├── signature_binding.rs
├── approval_binding.rs
├── financial_effect_binding.rs
├── delivery_binding.rs
├── retention_binding.rs
├── legal_hold_binding.rs
└── document_outcome_binding.rs
```

Automation Hands shall support automated operations for every applicable document family previously discussed.

Document definitions, templates, legal requirements and financial effects remain authoritative in their owning components.

### 82\. Sales and commercial documents

```text
Quotation
Estimate
Pro forma invoice
Sales order
Order confirmation
Sales agreement
Service agreement
Sales invoice
Commercial invoice
Tax invoice
Cash sale receipt
Payment receipt
Credit note
Debit note
Delivery note
Customer return note
Refund confirmation
Sales register
Customer statement
Sales reconciliation report
```

### 83\. Procurement documents

```text
Purchase requisition
Purchase request
Request for quotation
Request for proposal
Invitation to tender
Supplier quotation
Tender submission
Quotation comparison
Supplier evaluation
Purchase order
Purchase agreement
Supplier delivery note
Advance shipping notice
Expected receipt
Goods received note
Material receipt note
Service receipt certificate
Receiving inspection
Rejection note
Short delivery report
Excess delivery report
Purchase return note
Supplier invoice
Supplier credit note
Two-way matching report
Three-way matching report
Payment authorisation record
Procurement reconciliation report
```

### 84\. Accounting documents

```text
General journal
Journal voucher
Receipt voucher
Payment voucher
Adjustment voucher
Contra voucher
Transfer voucher
Opening balance statement
Accrual schedule
Prepayment schedule
Reclassification document
Correction document
Reversal document
Account reconciliation
General ledger report
Subsidiary ledger report
Trial balance
Adjusted trial balance
Period closing evidence
```

### 85\. Financial reporting documents

```text
Statement of financial position
Income statement
Statement of comprehensive income
Cash flow statement
Statement of changes in equity
Notes to financial statements
Consolidated financial statements
Segment report
Management accounts
Comparative financial report
Interim financial report
Annual financial report
Financial performance report
Financial ratio report
```

### 86\. Inventory and warehouse documents

```text
Inventory register
Stock register
Stock card
Bin card
Warehouse register
Storage location register
Warehouse location map
Stock movement report
Stock balance statement
Stock availability statement
Inventory position statement
Putaway instruction
Putaway confirmation
Storage assignment
Storage occupancy report
Stock ageing report
Stock reservation
Stock allocation
Backorder record
Pick list
Pick ticket
Picking confirmation
Packing list
Packing confirmation
Goods issue note
Dispatch note
```

### 87\. Inventory transfer documents

```text
Transfer requisition
Stock transfer order
Stock transfer note
Interwarehouse transfer
Interbranch transfer
Transfer dispatch note
Transfer receipt note
In-transit inventory report
Transfer discrepancy report
Transfer reconciliation
```

### 88\. Inventory counting and adjustment documents

```text
Stocktake plan
Full inventory count sheet
Cycle count sheet
Blind count sheet
Recount sheet
Count verification
Count discrepancy report
Stock adjustment request
Stock adjustment note
Inventory reconciliation
Batch reconciliation
Serial reconciliation
Inventory loss report
Shrinkage report
Unresolved inventory discrepancy
```

### 89\. Inventory quality and traceability documents

```text
Quality inspection checklist
Receiving quality report
Certificate of analysis
Certificate of conformity
Batch register
Lot register
Serial number register
Batch genealogy report
Traceability report
Stock condition report
Quarantine notice
Quarantine release
Nonconformance report
Defect report
Recall notice
Recall stock report
Recall reconciliation
Expiry report
Cold-chain log
Temperature excursion report
```

### 90\. Inventory ownership and custody documents

```text
Consignment agreement
Consignment stock register
Consignment receipt
Consignment consumption report
Consignment return
Customer-owned stock register
Supplier-owned stock register
Custody receipt
Custody handover
Warehouse receipt
Container contents record
Reusable packaging issue
Reusable packaging return
```

### 91\. Inventory valuation documents

```text
Inventory valuation statement
FIFO valuation report
Weighted-average valuation report
Specific identification valuation
Cost layer report
Cost of goods sold report
Landed cost statement
Inventory cost reconciliation
Net realisable value assessment
Inventory write-down evidence
Inventory write-down reversal
Gross profit report
Inventory turnover report
Financial control reconciliation
```

### 92\. Inventory loss and environmental documents

```text
Damage report
Spoilage report
Expiry disposal report
Disposal request
Disposal note
Destruction certificate
Waste transfer note
Recycling record
Salvage record
Material recovery report
Insurance evidence
Inventory insurance claim
Environmental consumption report
Waste and emissions report
```

### 93\. Inventory planning documents

```text
Inventory plan
Replenishment request
Reorder report
Material requirement plan
Stock shortage report
Expected stock report
Demand forecast
Safety stock analysis
Inventory optimisation report
Storage capacity report
```

### 94\. Manufacturing documents

```text
Bill of materials
Production order
Work order
Material requisition
Material reservation
Material issue note
Material return note
Material consumption report
Work-in-progress report
Finished goods receipt
Production output report
Joint product report
Byproduct report
Scrap report
Assembly record
Disassembly record
Repackaging record
Production cost statement
Production variance report
```

### 95\. Human resources documents

```text
Employment contract
Employee registration
Personnel record
Attendance register
Timesheet
Overtime record
Leave request
Leave approval
Training record
Performance record
Employment amendment
Disciplinary record
Termination record
Employment certificate
```

### 96\. Payroll documents

```text
Payroll register
Payslip
Earnings statement
Deduction schedule
Overtime statement
Benefits statement
Pension contribution statement
Statutory contribution report
Payroll approval
Payroll reconciliation
Payroll payment confirmation
Employee loan schedule
```

### 97\. Legal and contractual documents

```text
Contract
Agreement
Memorandum of understanding
Lease agreement
Guarantee
Indemnity
Licence agreement
Confidentiality agreement
Contract amendment
Contract renewal
Contract termination
Legal notice
Obligation register
Contract performance report
```

### 98\. Governance documents

```text
Constitution
Articles of association
Trust deed
Board resolution
Shareholder resolution
Meeting agenda
Meeting minutes
Membership register
Ownership register
Beneficial ownership record
Delegation of authority
Appointment document
Governance policy
Conflict of interest declaration
```

### 99\. Taxation and statutory documents

```text
Tax invoice
Tax return
Tax assessment
Tax declaration
Tax registration certificate
Tax clearance certificate
Withholding tax certificate
VAT statement
Income tax computation
Corporate tax computation
Customs duty assessment
Statutory contribution return
Tax reconciliation
Tax payment confirmation
```

### 100\. Banking and treasury documents

```text
Bank statement
Bank reconciliation
Deposit record
Withdrawal record
Transfer confirmation
Payment confirmation
Cash collection report
Cash count sheet
Cash position statement
Cash forecast
Loan agreement
Loan repayment schedule
Debt amortisation schedule
Interest calculation statement
Foreign exchange confirmation
Treasury reconciliation
```

### 101\. Asset and property documents

```text
Asset acquisition document
Asset register
Asset identification record
Asset transfer note
Asset custody record
Asset inspection
Maintenance record
Asset valuation
Depreciation schedule
Amortisation schedule
Impairment assessment
Revaluation report
Lease schedule
Property register
Asset disposal request
Asset disposal record
Asset reconciliation
```

### 102\. Budgeting and planning documents

```text
Budget proposal
Approved budget
Revised budget
Capital budget
Operating budget
Cash budget
Financial forecast
Scenario analysis
Budget allocation
Appropriation record
Budget variance report
Budget performance report
Resource plan
```

### 103\. Transport documents

```text
Transport service order
Passenger ticket
Return ticket
Season ticket
Travel pass
Reservation confirmation
Passenger manifest
Crew manifest
Trip sheet
Trip completion report
Vehicle assignment
Driver duty record
Fuel issue note
Fuel consumption report
Vehicle inspection
Maintenance work order
Roadworthiness evidence
Incident report
Breakdown report
Fare collection report
Driver remittance report
Transport reconciliation
```

### 104\. Freight, logistics and international trade documents

```text
Freight order
Cargo receipt
Consignment note
Waybill
Air waybill
Bill of lading
Freight manifest
Cargo manifest
Container manifest
Packing list
Shipment instruction
Cargo condition report
Custody transfer record
Proof of delivery
Failed delivery report
Customs declaration
Import declaration
Export declaration
Certificate of origin
Import permit
Export permit
Transit document
Freight invoice
Freight reconciliation
```

### 105\. Insurance and actuarial documents

```text
Insurance proposal
Insurance quotation
Insurance policy
Coverage certificate
Policy endorsement
Premium statement
Claim notification
Claim assessment
Claim settlement evidence
Reinsurance agreement
Reinsurance statement
Reserve valuation
Actuarial valuation report
Mortality assumption report
Longevity assumption report
Sensitivity analysis
Insurance liability report
Pension valuation report
Funding assessment
```

### 106\. Audit, risk and compliance documents

```text
Audit plan
Audit programme
Audit working paper
Audit evidence
Audit confirmation
Audit finding
Audit report
Corrective action record
Risk register
Risk assessment
Control assessment
Control testing report
Compliance register
Compliance assessment
Regulatory submission
Incident investigation
Remediation report
```

### 107\. Project documents

```text
Project proposal
Project charter
Project plan
Project budget
Project contract
Resource allocation
Project timesheet
Milestone certificate
Progress certificate
Variation order
Project invoice
Project cost report
Project completion certificate
Project reconciliation
```

### 108\. Government and public-sector documents

```text
Public budget
Appropriation document
Expenditure authorisation
Public procurement record
Public revenue statement
Grant allocation
Public asset register
Public expenditure report
Government financial statement
Statutory administrative record
```

### 109\. Nonprofit and community documents

```text
Donation receipt
Grant agreement
Grant allocation
Grant expenditure report
Restricted fund statement
Membership registration
Membership contribution
Community meeting minutes
Beneficiary record
Programme expenditure report
Donor report
Community financial statement
```

### 110\. Personal and household documents

```text
Personal receipt
Household bill
Purchase receipt
Rental agreement
Utility statement
Personal loan agreement
Income statement
Household contribution record
Personal asset record
Personal liability record
Insurance document
Personal financial statement
Household financial statement
```

### 111\. General administrative documents

```text
Letter
Memorandum
Notice
Application form
Registration form
Certificate
Declaration
Correspondence
Approval record
Acknowledgement
Administrative report
Custom document
```

### 112\. Universal document automation lifecycle

Authorised automation occurrence

Resolve document operation

Create, receive, scan or import

Extract and classify where applicable

Validate authoritative references

Obtain required approval or signature

Invoke Application operation

Establish financial commitment if applicable

Issue or distribute document

Return documentary evidence

### 113\. Document automation safeguards

| Document operation   | Mandatory safeguard                           |
| -------------------- | --------------------------------------------- |
| Generation           | Use authoritative templates and data          |
| Numbering            | Consume authoritative numbering mechanism     |
| OCR+ extraction      | Treat extracted data as candidate information |
| Approval             | Verify authorised approver                    |
| Signature            | Use approved signature authority              |
| Financial processing | Delegate to Application and Accounting        |
| Issuance             | Verify document state and revision            |
| Delivery             | Verify recipient and disclosure authority     |
| Archiving            | Respect retention and legal hold              |
| Repetition           | Prevent unintended duplicate documents        |
| External exchange    | Verify recipient and delivery evidence        |
| Custom documents     | Resolve through extensible document registry  |

No document type shall automatically imply that a financial posting is required.

### PART XVII — CALCULATIONS, WORKFLOW AND INTELLIGENCE

### 114\. Calculation bindings

```text
src/calculations/
├── mod.rs
├── calculation_action.rs
├── calculator_reference.rs
├── calculation_parameter_binding.rs
├── calculation_context_binding.rs
├── calculation_invocation.rs
├── calculation_result_binding.rs
├── model_revision_binding.rs
├── scenario_binding.rs
└── calculation_evidence.rs
```

Automation Hands shall invoke the Application calculation surface.

It shall not duplicate NPV, IRR, amortisation, depreciation, financial mathematics, actuarial mathematics, statistics or other calculations.

### 115\. Workflow bindings

```text
src/workflows/
├── mod.rs
├── workflow_action_binding.rs
├── workflow_instance_reference.rs
├── workflow_transition_binding.rs
├── workflow_approval_binding.rs
├── workflow_prerequisite_binding.rs
├── workflow_outcome_binding.rs
└── workflow_recovery_binding.rs
```

### 116\. Intelligence

```text
src/intelligence/
├── mod.rs
├── intelligence_action_binding.rs
├── analysis_request_binding.rs
├── recommendation_binding.rs
├── recommendation_evidence.rs
├── approved_recommendation_binding.rs
├── multimodal_result_binding.rs
└── intelligence_outcome_binding.rs
```

Intelligence may recommend an operation. Automation Hands shall execute it only when an applicable rule and authoritative security decision permit that operation.

Neither AI nor deterministic intelligence shall possess unrestricted authority to post financial transactions.

### PART XVIII — EVENTS AND NOTIFICATIONS

### 117\. Events

```text
src/events/
├── mod.rs
├── triggering_event_binding.rs
├── event_reference.rs
├── event_context_binding.rs
├── event_causation_binding.rs
├── operation_event_binding.rs
├── completion_event_binding.rs
├── event_cycle_protection_binding.rs
└── event_outcome_binding.rs
```

Automation shall own event-trigger semantics and loop prevention.

Automation Hands shall preserve event causation and invoke the appropriate operation without implementing a second event engine.

### 118\. Notification actions

```text
src/actions/notifications/
├── mod.rs
├── distribute_approved_notification.rs
├── distribute_operation_result.rs
├── distribute_approval_request.rs
├── distribute_report.rs
├── distribute_document.rs
└── resolve_delivery_outcome.rs
```

Notifications shall be generated through authorised user-configured rules and established operational requirements.

Automation Hands shall not introduce independent unsolicited financial nudges.

### PART XIX — OFFLINE, DISTRIBUTED AND FEDERATED EXECUTION

### 119\. Offline

```text
src/offline/
├── mod.rs
├── offline_action_context.rs
├── offline_eligibility_binding.rs
├── local_authority_binding.rs
├── local_execution_binding.rs
├── provisional_outcome_binding.rs
├── deferred_action_binding.rs
├── synchronisation_binding.rs
├── reconnect_reconciliation.rs
└── offline_verification.rs
```

| Action classification           | Offline behaviour          |
| ------------------------------- | -------------------------- |
| Locally authoritative           | Execute locally            |
| Valid delegated authority       | Execute within delegation  |
| Requires remote confirmation    | Defer                      |
| Requires online approval        | Await approval             |
| Provisional operation permitted | Record provisional outcome |
| Authority unavailable           | Refuse protected execution |
| External delivery required      | Preserve pending delivery  |

### 120\. Distributed

```text
src/distributed/
├── mod.rs
├── distributed_action_context.rs
├── worker_claim_binding.rs
├── execution_location_binding.rs
├── authority_location_binding.rs
├── partition_binding.rs
├── fencing_binding.rs
├── failover_binding.rs
├── uncertain_outcome_binding.rs
└── distributed_recovery.rs
```

Automation Hands shall support multiple workers without assuming that every worker has unrestricted authority over every Book.

A disconnected worker must not continue protected operations after its authoritative execution claim becomes invalid.

### 121\. Federation

```text
src/federation/
├── mod.rs
├── federated_action_context.rs
├── deployment_reference.rs
├── federated_authority_binding.rs
├── federated_operation_binding.rs
├── document_exchange_binding.rs
├── external_evidence_binding.rs
├── federated_outcome_binding.rs
└── federated_reconciliation.rs
```

Independent Vimbai installations shall retain their own authority, financial records, security policies and operational sovereignty.

Federated automation shall not imply unrestricted cross-deployment access.

### PART XX — EXTERNAL INTEGRATIONS

### 122\. Integration actions

```text
src/actions/integrations/
├── mod.rs
├── import_external_records.rs
├── process_external_observation.rs
├── export_approved_records.rs
├── submit_approved_document.rs
├── request_external_verification.rs
└── reconcile_external_operation.rs
```

### 123\. Integration bindings

```text
src/integrations/
├── mod.rs
├── provider_reference.rs
├── integration_capability_binding.rs
├── external_operation_identity.rs
├── external_submission_binding.rs
├── external_confirmation_binding.rs
├── external_failure_binding.rs
├── external_uncertainty_binding.rs
└── external_recovery_binding.rs
```

External providers may not offer idempotency guarantees.

Where an external outcome is uncertain, Automation Hands shall return that uncertainty through Application rather than blindly repeat a submission.

### PART XXI — PRIVACY, RESOURCES AND OBSERVABILITY

### 124\. Privacy

```text
src/privacy/
├── mod.rs
├── parameter_minimization.rs
├── sensitive_parameter_binding.rs
├── outcome_redaction.rs
├── receipt_redaction.rs
├── disclosure_binding.rs
├── retention_binding.rs
└── privacy_verification.rs
```

Passwords, credentials, private keys and unrestricted personal information shall not be embedded in automation parameters or diagnostic messages.

### 125\. Resources

```text
src/resources/
├── mod.rs
├── action_resource_descriptor.rs
├── workload_profile.rs
├── resource_budget_binding.rs
├── batch_size_binding.rs
├── bounded_processing.rs
├── streaming_binding.rs
├── cancellation_binding.rs
├── backpressure_binding.rs
└── resource_exhaustion.rs
```

Automation Hands shall support resource-constrained mobile devices and large institutional deployments.

Resource limits shall be configurable and enforced through authoritative infrastructure.

There shall be no arbitrary business ceilings on the number of Books, rules, assets, documents or supported occurrences.

### 126\. Observability

```text
src/observability/
├── mod.rs
├── action_observation.rs
├── execution_trace.rs
├── correlation_binding.rs
├── outcome_metrics.rs
├── failure_observation.rs
├── recovery_observation.rs
├── audit_evidence_binding.rs
└── diagnostic_redaction.rs
```

Required observations include action identity, duration, outcome classification, attempted and completed items, resource consumption, retry status and unresolved operations.

Sensitive financial values shall not be exposed unnecessarily.

### PART XXII — ERRORS AND COMPATIBILITY

### 127\. Structured errors

```text
src/error.rs
src/result.rs
```

| Error category          | Meaning                                  |
| ----------------------- | ---------------------------------------- |
| Unknown action          | No registered action                     |
| Unsupported revision    | Action revision unavailable              |
| Invalid parameters      | Input contract violation                 |
| Invalid context         | Required context absent or malformed     |
| Authority denied        | Security refusal                         |
| Approval required       | Additional approval necessary            |
| Dependency unavailable  | Required capability unavailable          |
| Prerequisite incomplete | Required operation not completed         |
| Conflicting replay      | Operation identity reused inconsistently |
| Resource exhausted      | Execution budget unavailable             |
| Domain rejection        | Authoritative business refusal           |
| Contract violation      | Unexpected authoritative response        |
| Uncertain outcome       | Commitment cannot yet be established     |
| Recovery required       | Interrupted operation needs resolution   |

Human-readable explanations shall remain available, preserving the existing principle that a refusal must explain what happened.

Machine behaviour must depend on structured classifications rather than English error-message matching.

### 128\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_engine_actions.rs
├── legacy_step_handler.rs
├── legacy_action_request.rs
├── legacy_action_catalogue.rs
├── legacy_json_parameters.rs
├── legacy_json_outcomes.rs
├── legacy_string_errors.rs
├── legacy_standard_rules.rs
├── legacy_installation.rs
└── compatibility_verification.rs
```

### 129\. Existing file migration

| Existing component         | Expanded destination                    |
| -------------------------- | --------------------------------------- |
| lib.rs                     | Public facade                           |
| EngineActions              | handlers/engine_actions.rs              |
| ACTIONS                    | registry/action_catalogue.rs            |
| StepHandler implementation | compatibility/legacy_step_handler.rs    |
| period_of()                | temporal/period_resolution.rs           |
| month_now()                | Authoritative calendar binding          |
| day_now()                  | Authoritative temporal binding          |
| post_depreciation()        | actions/assets/depreciation/            |
| close_period()             | actions/accounting/period_end/          |
| standard_rules()           | defaults/templates/                     |
| install_standard_rules()   | defaults/installation/                  |
| standard.rs                | Compatibility facade                    |
| Inline tests               | Preserve and expand corresponding tests |

### PART XXIII — CONFIGURATION AND TEMPLATES

### 130\. Configuration hierarchy

```text
configuration/
├── README.md
├── action-availability.schema.json
├── default-installation.schema.json
├── execution-requirements.schema.json
├── action-resource-profile.schema.json
├── action-compatibility.schema.json
└── examples/
    ├── local-execution.json
    ├── server-execution.json
    └── distributed-execution.json
```

These schemas shall describe Automation Hands binding configuration, not duplicate Book configuration or Runtime configuration.

### 131\. Default templates

```text
templates/
├── README.md
├── registry.json
│
├── accounting/
│   ├── monthly-period-closing.json
│   ├── recurring-accrual.json
│   └── recurring-prepayment.json
│
├── assets/
│   ├── monthly-depreciation.json
│   └── recurring-amortisation.json
│
├── invoicing/
│   └── recurring-invoice.json
│
├── payroll/
│   └── payroll-preparation.json
│
├── reporting/
│   └── scheduled-report.json
│
├── reconciliation/
│   └── scheduled-reconciliation.json
│
└── documents/
    └── scheduled-document-operation.json
```

The Automation domain's canonical rule schema shall be referenced rather than copied.

Templates shall be data-driven and versioned.

### 132\. Localisation

```text
locales/
├── README.md
├── action-labels/
├── action-descriptions/
├── outcome-messages/
├── refusal-messages/
└── template-descriptions/
```

Action identities must remain independent of human language.

### PART XXIV — MANDATORY ENGINEERING INVARIANTS

### 133\. Automation Hands invariants

| ID     | Mandatory invariant                                              |
| ------ | ---------------------------------------------------------------- |
| AH-001 | Safe Rust only                                                   |
| AH-002 | No duplicate Automation engine                                   |
| AH-003 | No duplicate Ledger Core                                         |
| AH-004 | No duplicate Accounting engine                                   |
| AH-005 | No duplicate domain calculations                                 |
| AH-006 | No duplicate Runtime scheduler                                   |
| AH-007 | No duplicate Database engine                                     |
| AH-008 | No duplicate security evaluator                                  |
| AH-009 | Stable action identity                                           |
| AH-010 | Explicit action revision                                         |
| AH-011 | Single authoritative action registry                             |
| AH-012 | Catalogue and dispatch consistency                               |
| AH-013 | Unsupported actions explicitly refused                           |
| AH-014 | Typed parameter validation                                       |
| AH-015 | Missing and malformed parameters distinguished                   |
| AH-016 | Verified Book scope                                              |
| AH-017 | Verified organisation scope                                      |
| AH-018 | Verified execution actor                                         |
| AH-019 | Verified delegated authority                                     |
| AH-020 | Revoked authority enforced                                       |
| AH-021 | Expired authority enforced                                       |
| AH-022 | Required approval enforced                                       |
| AH-023 | Entitlement enforcement                                          |
| AH-024 | No privilege escalation                                          |
| AH-025 | Stable occurrence identity                                       |
| AH-026 | Stable child-operation identity                                  |
| AH-027 | Canonical operation identity encoding                            |
| AH-028 | No conflicting identity reuse                                    |
| AH-029 | Business-effect uniqueness preserved                             |
| AH-030 | Scheduled and actual execution time distinguished                |
| AH-031 | Effective accounting period preserved                            |
| AH-032 | Authoritative calendar validation                                |
| AH-033 | No duplicate depreciation                                        |
| AH-034 | No duplicate period closing                                      |
| AH-035 | Closing prerequisites verified                                   |
| AH-036 | No fabricated completion                                         |
| AH-037 | No silent skip                                                   |
| AH-038 | Valid no-work outcome distinguished                              |
| AH-039 | Partial completion represented                                   |
| AH-040 | Uncertain commitment represented                                 |
| AH-041 | Authoritative commitment receipts                                |
| AH-042 | No blind financial retry                                         |
| AH-043 | Durable recovery binding                                         |
| AH-044 | Bounded batch processing                                         |
| AH-045 | Stable batch population semantics                                |
| AH-046 | Completed items not unintentionally repeated                     |
| AH-047 | Atomic default installation binding                              |
| AH-048 | Stable default template identity                                 |
| AH-049 | User customisation preserved                                     |
| AH-050 | User-disabled rules preserved                                    |
| AH-051 | No automatic restoration of intentionally deleted rules          |
| AH-052 | Configuration revisions preserved                                |
| AH-053 | No hardcoded industry profiles                                   |
| AH-054 | No hardcoded commercial prices                                   |
| AH-055 | No custody of user funds                                         |
| AH-056 | Authoritative document definitions                               |
| AH-057 | No unauthorised document signature                               |
| AH-058 | No automatic posting from unverified OCR                         |
| AH-059 | No independent actuarial algorithms                              |
| AH-060 | Continuous reporting supported                                   |
| AH-061 | Offline authority enforced                                       |
| AH-062 | Distributed execution claims respected                           |
| AH-063 | Federated sovereignty preserved                                  |
| AH-064 | Tenant isolation                                                 |
| AH-065 | Book isolation                                                   |
| AH-066 | Privacy-preserving diagnostics                                   |
| AH-067 | Structured error semantics                                       |
| AH-068 | Human-readable refusal explanations                              |
| AH-069 | Backward compatibility                                           |
| AH-070 | No circular crate dependencies                                   |
| AH-071 | Explicit capability availability                                 |
| AH-072 | No production placeholders                                       |
| AH-073 | Requirement-to-test traceability                                 |
| AH-074 | Independently verifiable outcomes                                |
| AH-075 | Self-hosting compatibility                                       |
| AH-076 | Resource-aware execution                                         |
| AH-077 | Cancellation preserves committed effects                         |
| AH-078 | External uncertainty explicitly resolved                         |
| AH-079 | No duplicate authoritative financial storage                     |
| AH-080 | Shared Application use cases for manual and automatic operations |

### PART XXV — DESIGN DOCUMENTATION

### 134\. Master documents

```text
automation-hands/
├── AGENTS.md
├── README.md
├── AUTOMATION-HANDS-DESIGN.md
├── AUTOMATION-HANDS-CONTRACT.md
└── CHANGELOG.md
```

### 135\. Machine-readable contracts

```text
contracts/
├── README.md
├── action-descriptor.schema.json
├── action-parameter.schema.json
├── action-outcome.schema.json
├── action-receipt.schema.json
├── action-registry.schema.json
├── default-template-reference.schema.json
├── default-installation.schema.json
├── action-availability.schema.json
├── requirements-registry.json
├── ownership-registry.json
│
├── actions/
├── descriptors/
├── parameters/
├── outcomes/
├── receipts/
├── defaults/
└── conformance/
```

Published contracts must be reconciled with the repository's root contract hierarchy.

### 136\. Normative specifications

```text
specifications/
├── ACTION-SEMANTIC-CONTRACT.md
├── ACTION-IDENTITY-CONTRACT.md
├── ACTION-REVISION-CONTRACT.md
├── ACTION-REGISTRATION.md
├── ACTION-DISCOVERY.md
├── ACTION-DISPATCH.md
├── ACTION-PARAMETERS.md
├── ACTION-CONTEXT.md
├── ACTION-AUTHORITY.md
├── ACTION-PREREQUISITES.md
├── ACTION-EXECUTION.md
├── ACTION-OUTCOMES.md
├── ACTION-RECEIPTS.md
├── OCCURRENCE-BINDING.md
├── TEMPORAL-BINDING.md
├── DEFAULT-RULE-INSTALLATION.md
├── DEFAULT-RULE-MIGRATION.md
├── DEPRECIATION-ACTION.md
├── PERIOD-CLOSING-ACTION.md
├── PERIOD-END-DEPENDENCIES.md
├── BATCH-EXECUTION-BINDING.md
├── IDEMPOTENCY-BINDING.md
├── CONCURRENCY-BINDING.md
├── RECOVERY-BINDING.md
├── RECONCILIATION-BINDING.md
├── DOCUMENT-ACTIONS.md
├── CALCULATION-ACTIONS.md
├── ACTUARIAL-ACTIONS.md
├── SECURITY-INTEGRATION.md
├── ENTITLEMENT-INTEGRATION.md
├── OFFLINE-ACTIONS.md
├── DISTRIBUTED-ACTIONS.md
├── FEDERATED-ACTIONS.md
├── EXTERNAL-ACTIONS.md
├── RESOURCE-PROTECTION.md
└── COMPATIBILITY-CONTRACT.md
```

### 137\. Supporting design documents

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── ACTION_REGISTRY.md
├── ACTION_CATALOGUE.md
├── ACTION_DESCRIPTORS.md
├── ACTION_PARAMETERS.md
├── ACTION_DISPATCH.md
├── HANDLER_ARCHITECTURE.md
├── EXECUTION_CONTEXT.md
├── DEFAULT_AUTOMATION_RULES.md
├── DEFAULT_INSTALLATION.md
├── USER_CUSTOMISATION.md
├── OCCURRENCE_IDENTITY.md
├── TEMPORAL_SEMANTICS.md
├── DEPRECIATION_AUTOMATION.md
├── PERIOD_CLOSING_AUTOMATION.md
├── PERIOD_END_COORDINATION.md
├── CONTINUOUS_REPORTING.md
├── FINANCIAL_ACTIONS.md
├── COMMERCIAL_ACTIONS.md
├── ORGANISATIONAL_ACTIONS.md
├── ACTUARIAL_ACTIONS.md
├── DOCUMENT_ACTIONS.md
├── DOCUMENT_CATALOGUE.md
├── AUTHORITY.md
├── SECURITY_INTEGRATION.md
├── IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── ENTITLEMENT_INTEGRATION.md
├── PREREQUISITES.md
├── EXECUTION.md
├── STRUCTURED_OUTCOMES.md
├── RECEIPTS.md
├── BATCH_PROCESSING.md
├── CHECKPOINT_BINDING.md
├── IDEMPOTENCY.md
├── CONCURRENCY.md
├── RECOVERY.md
├── RECONCILIATION.md
├── WORKFLOW_INTEGRATION.md
├── EVENT_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── OFFLINE_EXECUTION.md
├── DISTRIBUTED_EXECUTION.md
├── FEDERATION.md
├── PRIVACY.md
├── OBSERVABILITY.md
├── RESOURCE_MANAGEMENT.md
├── SCALABILITY.md
├── PERFORMANCE.md
├── MIGRATION.md
├── COMPATIBILITY.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md
```

### 138\. Common integration documents

```text
docs/integration/common/
├── COMMON_INTEGRATION.md
├── MONEY_INTEGRATION.md
├── CURRENCY_INTEGRATION.md
├── UNITS_INTEGRATION.md
├── CALENDAR_INTEGRATION.md
├── JURISDICTION_INTEGRATION.md
├── STANDARDS_INTEGRATION.md
├── CLASSIFICATION_INTEGRATION.md
├── FINANCIAL_INSTRUMENTS_INTEGRATION.md
├── COMMODITIES_INTEGRATION.md
├── MARKET_DATA_INTEGRATION.md
├── VALUATION_INTEGRATION.md
├── FINANCIAL_MATH_INTEGRATION.md
├── ACTUARIAL_INTEGRATION.md
├── STATISTICS_INTEGRATION.md
├── ECONOMIC_EVENTS_INTEGRATION.md
└── CONTRACTS_INTEGRATION.md
```

### 139\. Application and kernel integration documents

```text
docs/integration/application/
├── APPLICATION_INTEGRATION.md
├── USE_CASE_BINDING.md
├── OPERATION_REGISTRY_BINDING.md
├── TRANSACTION_COORDINATION_BINDING.md
├── CALCULATION_SURFACE_BINDING.md
└── OPERATION_RECOVERY_BINDING.md

docs/integration/kernel/
├── LEDGER_CORE_INTEGRATION.md
└── LEDGER_SERVICES_INTEGRATION.md
```

These describe direct or transitive guarantees required by automation actions. They do not require Automation Hands to depend directly on every listed crate.

### 140\. Domain integration documents

```text
docs/integration/domains/
├── AUTOMATION_INTEGRATION.md
├── ACCOUNTING_INTEGRATION.md
├── ASSETS_INTEGRATION.md
├── LIABILITIES_INTEGRATION.md
├── EQUITY_INTEGRATION.md
├── OWNERSHIP_INTEGRATION.md
├── FINANCE_INTEGRATION.md
├── BANKING_INTEGRATION.md
├── PAYMENTS_INTEGRATION.md
├── RECEIVABLES_INTEGRATION.md
├── PAYABLES_INTEGRATION.md
├── INVOICING_INTEGRATION.md
├── TREASURY_INTEGRATION.md
├── INVESTMENT_INTEGRATION.md
├── TAXATION_INTEGRATION.md
├── PAYROLL_INTEGRATION.md
├── COSTING_INTEGRATION.md
├── BUDGETING_INTEGRATION.md
├── INSURANCE_INTEGRATION.md
├── PENSIONS_INTEGRATION.md
├── RISK_INTEGRATION.md
├── REPORTING_INTEGRATION.md
├── ANALYTICS_INTEGRATION.md
├── ENVIRONMENTAL_INTEGRATION.md
├── CATALOGUE_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── MANUFACTURING_INTEGRATION.md
├── TRANSPORT_INTEGRATION.md
├── NPO_INTEGRATION.md
├── PARTNERSHIPS_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── DATA_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── WORKFLOW_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
└── MULTIMODAL_INTEGRATION.md
```

### 141\. Platform integration documents

```text
docs/integration/platform/
├── PLATFORM_IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── RBAC_INTEGRATION.md
├── ABAC_INTEGRATION.md
├── EVENTS_INTEGRATION.md
├── NOTIFICATIONS_INTEGRATION.md
├── ALERTS_INTEGRATION.md
├── WEBHOOKS_INTEGRATION.md
├── CACHE_INTEGRATION.md
├── OFFLINE_SYNC_INTEGRATION.md
├── MONETIZATION_INTEGRATION.md
├── ADMIN_INTEGRATION.md
└── INTEGRATIONS_CONTRACT.md
```

### 142\. Infrastructure integration documents

```text
docs/integration/infrastructure/
├── DATABASE_INTEGRATION.md
├── SQLITE_CONFORMANCE.md
├── POSTGRESQL_CONFORMANCE.md
├── RUNTIME_INTEGRATION.md
├── WORKER_INTEGRATION.md
├── LOCAL_RUNTIME_INTEGRATION.md
├── API_SERVER_INTEGRATION.md
├── SYNC_SERVER_INTEGRATION.md
├── GATEWAY_INTEGRATION.md
├── WIRE_INTEGRATION.md
└── SELF_HOSTING_INTEGRATION.md
```

### 143\. Document-family specifications

```text
docs/documents/
├── UNIVERSAL_DOCUMENT_AUTOMATION.md
├── DOCUMENT_ACTION_REGISTRY.md
├── DOCUMENT_AUTHORITY.md
├── DOCUMENT_FINANCIAL_EFFECTS.md
├── DOCUMENT_IDEMPOTENCY.md
├── DOCUMENT_RECOVERY.md
│
├── commercial/
│   ├── SALES_DOCUMENTS.md
│   ├── PROCUREMENT_DOCUMENTS.md
│   ├── INVOICING_DOCUMENTS.md
│   └── CONTRACT_DOCUMENTS.md
│
├── financial/
│   ├── ACCOUNTING_DOCUMENTS.md
│   ├── FINANCIAL_STATEMENTS.md
│   ├── BANKING_DOCUMENTS.md
│   ├── TREASURY_DOCUMENTS.md
│   ├── TAX_DOCUMENTS.md
│   ├── ASSET_DOCUMENTS.md
│   ├── PAYROLL_DOCUMENTS.md
│   ├── BUDGET_DOCUMENTS.md
│   ├── INSURANCE_DOCUMENTS.md
│   └── ACTUARIAL_DOCUMENTS.md
│
├── operational/
│   ├── INVENTORY_DOCUMENTS.md
│   ├── WAREHOUSE_DOCUMENTS.md
│   ├── STOCK_TRANSFER_DOCUMENTS.md
│   ├── STOCK_COUNT_DOCUMENTS.md
│   ├── STOCK_QUALITY_DOCUMENTS.md
│   ├── STOCK_CUSTODY_DOCUMENTS.md
│   ├── STOCK_VALUATION_DOCUMENTS.md
│   ├── STOCK_LOSS_DOCUMENTS.md
│   ├── STOCK_PLANNING_DOCUMENTS.md
│   ├── MANUFACTURING_DOCUMENTS.md
│   ├── TRANSPORT_DOCUMENTS.md
│   ├── FREIGHT_DOCUMENTS.md
│   ├── LOGISTICS_DOCUMENTS.md
│   ├── INTERNATIONAL_TRADE_DOCUMENTS.md
│   ├── PROJECT_DOCUMENTS.md
│   └── ENVIRONMENTAL_DOCUMENTS.md
│
└── organisational/
    ├── HUMAN_RESOURCES_DOCUMENTS.md
    ├── GOVERNANCE_DOCUMENTS.md
    ├── LEGAL_DOCUMENTS.md
    ├── AUDIT_DOCUMENTS.md
    ├── RISK_DOCUMENTS.md
    ├── COMPLIANCE_DOCUMENTS.md
    ├── GOVERNMENT_DOCUMENTS.md
    ├── NONPROFIT_DOCUMENTS.md
    ├── COMMUNITY_DOCUMENTS.md
    ├── PERSONAL_DOCUMENTS.md
    ├── HOUSEHOLD_DOCUMENTS.md
    └── ADMINISTRATIVE_DOCUMENTS.md
```

### 144\. Architecture documentation

```text
docs/architecture/
├── overview.md
├── dependency-model.md
├── ownership-model.md
├── action-model.md
├── handler-model.md
├── registration-model.md
├── dispatch-model.md
├── context-model.md
├── authority-model.md
├── occurrence-model.md
├── temporal-model.md
├── default-installation-model.md
├── prerequisite-model.md
├── execution-model.md
├── outcome-model.md
├── receipt-model.md
├── batch-model.md
├── idempotency-model.md
├── concurrency-model.md
├── recovery-model.md
├── document-automation-model.md
├── period-end-model.md
├── offline-model.md
├── distributed-model.md
├── federation-model.md
└── verification-model.md
```

### 145\. Subsystem documentation

```text
docs/subsystems/
├── foundation/
├── contracts/
├── context/
├── registry/
├── descriptors/
├── parameters/
├── dispatch/
├── handlers/
├── actions/
├── defaults/
├── occurrences/
├── temporal/
├── authority/
├── security/
├── entitlements/
├── prerequisites/
├── execution/
├── outcomes/
├── receipts/
├── batches/
├── checkpoints/
├── idempotency/
├── concurrency/
├── recovery/
├── reconciliation/
├── documents/
├── calculations/
├── workflows/
├── events/
├── intelligence/
├── offline/
├── distributed/
├── federation/
├── integrations/
├── privacy/
├── resources/
├── observability/
├── compatibility/
└── verification/
```

Every approved subsystem and nested directory shall have corresponding documentation.

### 146\. Per-file design documentation

```text
docs/components/
├── Cargo.toml.md
├── lib.md
├── standard.md
├── error.md
├── result.md
│
├── handlers/
│   ├── mod.md
│   ├── engine_actions.md
│   └── application_handler.md
│
├── actions/
│   ├── assets/
│   │   └── depreciation/
│   │       ├── post_depreciation.md
│   │       ├── depreciation_batch_binding.md
│   │       └── depreciation_recovery.md
│   │
│   └── accounting/
│       └── period_end/
│           ├── close_period.md
│           ├── verify_prerequisites.md
│           └── closing_outcome.md
│
└── ...mirror every approved source component
```

Every substantive file shall have a component specification covering:

```text
DOCUMENT_ID
COMPONENT_PATH
BASELINE_COMMIT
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
INVARIANTS
DATA_TYPES
ALGORITHMS
STATE_MODEL
STATE_TRANSITIONS
AUTHORITY_REQUIREMENTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
VALIDATION
PERSISTENCE_REQUIREMENTS
TRANSACTION_BOUNDARIES
ATOMICITY
CONSISTENCY
ISOLATION
DURABILITY
DETERMINISM
IDEMPOTENCY
CONCURRENCY
CANCELLATION
RESOURCE_REQUIREMENTS
SCALABILITY
OFFLINE_BEHAVIOUR
DISTRIBUTED_BEHAVIOUR
FAILURE_SEMANTICS
RECOVERY
OBSERVABILITY
COMPATIBILITY
MIGRATION_REQUIREMENTS
TEST_REQUIREMENTS
ACCEPTANCE_CRITERIA
FREEZE_CRITERIA
TRACEABILITY_MATRIX
```

Documentation shall reference shared normative requirements rather than repeat entire specifications unnecessarily.

### PART XXVI — TESTING AND VERIFICATION

### 147\. Existing tests

The inspected source contains eleven test functions.

| File            | Existing tests |
| --------------- | -------------- |
| src/lib.rs      | 8              |
| src/standard.rs | 3              |
| Total           | 11             |

They cover depreciation, repeated depreciation, empty registers, previous-month resolution, malformed period rejection, repeated closing, future-period refusal, unsupported actions, default installation, preservation of disabled rules and Book isolation.

These tests shall be preserved.

### 148\. Expanded test hierarchy

```text
tests/
├── support/
├── unit/
├── contracts/
├── registry/
├── descriptors/
├── parameters/
├── dispatch/
├── handlers/
├── context/
├── defaults/
├── occurrences/
├── temporal/
├── accounting/
├── depreciation/
├── period_end/
├── financial_actions/
├── commercial_actions/
├── organisational_actions/
├── actuarial_actions/
├── documents/
├── calculations/
├── authority/
├── security/
├── entitlements/
├── prerequisites/
├── execution/
├── outcomes/
├── receipts/
├── batches/
├── checkpoints/
├── idempotency/
├── concurrency/
├── recovery/
├── reconciliation/
├── workflows/
├── events/
├── intelligence/
├── offline/
├── distributed/
├── federation/
├── integrations/
├── privacy/
├── compatibility/
├── property_based/
├── fuzzing/
├── fault_injection/
├── security_adversarial/
├── end_to_end/
└── scale/
```

### 149\. Critical acceptance scenarios

| Scenario                                  | Required result                          |
| ----------------------------------------- | ---------------------------------------- |
| Unknown action                            | Explicit refusal                         |
| Unavailable domain                        | Action unavailable                       |
| Malformed parameter                       | Validation failure                       |
| Empty asset register                      | Valid no-work result                     |
| Malformed asset response                  | Contract violation                       |
| Missing asset identifier                  | Explicit rejection                       |
| Duplicate depreciation occurrence         | No duplicate effect                      |
| Different rules request same depreciation | Domain uniqueness preserved              |
| Delayed monthly occurrence                | Original period preserved                |
| Crash after commitment                    | Original commitment recovered            |
| Partial asset batch                       | Established effects preserved            |
| Concurrent default installation           | One intended installation                |
| User renames default rule                 | No duplicate installation                |
| User disables default rule                | Remains disabled                         |
| User intentionally deletes rule           | Not silently recreated                   |
| Closing before depreciation completes     | Pending prerequisite                     |
| Concurrent posting during closing         | Authoritative transaction rules enforced |
| Revoked delegated authority               | Protected action refused                 |
| Cross-Book action                         | Verified scope required                  |
| Missing approval                          | Pending approval                         |
| Expired entitlement                       | Authoritative entitlement outcome        |
| OCR contains incorrect amount             | No unauthorised posting                  |
| Repeated recurring invoice                | No duplicate intended invoice            |
| External submission times out             | Uncertain outcome                        |
| Offline authority exceeded                | Refused or deferred                      |
| Worker loses execution claim              | Stale execution fenced                   |
| Document delivery fails after posting     | Posting preserved, delivery recoverable  |
| Cancel after commitment                   | Committed effects preserved              |
| New document type                         | Registry-driven extension                |
| New action                                | No fundamental redesign                  |
| New Book type                             | No fundamental redesign                  |

### 150\. Fault injection

```text
tests/fault_injection/
├── crash_before_invocation.rs
├── crash_during_invocation.rs
├── crash_after_commitment.rs
├── commitment_response_lost.rs
├── partial_depreciation_batch.rs
├── malformed_domain_response.rs
├── default_installation_race.rs
├── duplicate_occurrence.rs
├── delayed_occurrence.rs
├── concurrent_period_close.rs
├── prerequisite_failure.rs
├── revoked_authority.rs
├── expired_authority.rs
├── stale_worker_claim.rs
├── database_unavailable.rs
├── runtime_unavailable.rs
├── event_delivery_failure.rs
├── document_delivery_failure.rs
├── external_provider_timeout.rs
├── network_partition.rs
├── offline_reconnection.rs
└── recovery_interruption.rs
```

### 151\. Benchmarks

```text
benches/
├── action_resolution.rs
├── action_dispatch.rs
├── parameter_validation.rs
├── context_binding.rs
├── authority_binding.rs
├── application_invocation.rs
├── outcome_mapping.rs
├── default_installation.rs
├── depreciation_batch.rs
├── concurrent_occurrences.rs
├── document_action_binding.rs
├── recovery_binding.rs
└── resource_consumption.rs
```

Performance targets shall be established from reproducible benchmarks, not invented throughput claims.

### 152\. Fixtures

```text
fixtures/
├── action_descriptors/
├── action_parameters/
├── action_requests/
├── action_outcomes/
├── action_receipts/
├── automation_rules/
├── default_templates/
├── rule_revisions/
├── occurrence_contexts/
├── calendar_contexts/
├── authority_evidence/
├── book_configurations/
├── asset_registers/
├── depreciation_batches/
├── period_end_operations/
├── financial_operations/
├── document_operations/
├── actuarial_requests/
├── interrupted_operations/
├── offline_operations/
├── distributed_operations/
├── external_outcomes/
└── conformance_vectors/
```

### 153\. Examples

```text
examples/
├── register_action.rs
├── resolve_action.rs
├── execute_depreciation.rs
├── execute_period_close.rs
├── install_default_rules.rs
├── execute_recurring_invoice.rs
├── prepare_payroll.rs
├── prepare_financial_report.rs
├── process_document.rs
├── execute_offline_action.rs
├── recover_interrupted_action.rs
└── resolve_uncertain_outcome.rs
```

Examples must compile against actual approved interfaces.

### PART XXVII — OPERATIONS AND EVIDENCE

### 154\. Operational documentation

```text
docs/operations/
├── action-registration.md
├── action-configuration.md
├── default-rule-installation.md
├── rule-customisation.md
├── delegated-authority.md
├── depreciation-operations.md
├── period-end-operations.md
├── recurring-invoice-operations.md
├── document-automation.md
├── batch-processing.md
├── failed-action-resolution.md
├── partial-action-recovery.md
├── uncertain-outcome-resolution.md
├── offline-execution.md
├── distributed-execution.md
├── federation.md
├── resource-management.md
└── troubleshooting.md
```

### 155\. Engineering evidence

```text
docs/evidence/
├── repository-baseline.md
├── architectural-decisions.md
├── dependency-inventory.md
├── consumer-inventory.md
├── existing-action-inventory.md
├── target-action-inventory.md
├── contract-reconciliation.md
├── compatibility-evidence.md
│
├── financial-integrity/
├── authority/
├── security/
├── concurrency/
├── idempotency/
├── recovery/
├── integration/
├── migration/
├── benchmarks/
└── readiness/
```

### PART XXVIII — IMPLEMENTATION ROADMAP

### 156\. Ordered implementation phases

| Phase | Required work                                      |
| ----- | -------------------------------------------------- |
| 1     | Complete repository governance discovery           |
| 2     | Reconcile Automation and Application contracts     |
| 3     | Audit all existing consumers                       |
| 4     | Establish master design and normative contract     |
| 5     | Preserve existing tests and public interfaces      |
| 6     | Introduce structured action descriptors            |
| 7     | Introduce authoritative action registry            |
| 8     | Introduce typed parameter validation               |
| 9     | Establish verified execution context               |
| 10    | Establish delegated authority binding              |
| 11    | Establish stable occurrence identities             |
| 12    | Correct temporal resolution                        |
| 13    | Replace string-based outcome classification        |
| 14    | Correct malformed asset response handling          |
| 15    | Establish depreciation batch semantics             |
| 16    | Establish durable outcome resolution               |
| 17    | Correct default rule installation identity         |
| 18    | Establish atomic installation contract             |
| 19    | Preserve user customisations and disabled rules    |
| 20    | Establish period-end prerequisite coordination     |
| 21    | Establish shared Application invocation            |
| 22    | Establish continuous reporting actions             |
| 23    | Establish recurring financial operations           |
| 24    | Establish universal document action bindings       |
| 25    | Establish procurement and sales actions            |
| 26    | Establish inventory and manufacturing actions      |
| 27    | Establish transport and logistics actions          |
| 28    | Establish actuarial action bindings                |
| 29    | Establish Workflow and Events integration          |
| 30    | Establish Intelligence and Multimodal bindings     |
| 31    | Establish offline execution contracts              |
| 32    | Establish distributed execution contracts          |
| 33    | Establish federation contracts                     |
| 34    | Establish resource-aware processing                |
| 35    | Complete per-file design documentation             |
| 36    | Complete fault-injection and security verification |
| 37    | Complete cross-component conformance               |
| 38    | Complete D4 assessment                             |
| 39    | Implement approved remaining specifications        |
| 40    | Complete production-readiness verification         |

The immediate priority is strengthening the two existing executable actions before expanding the catalogue.

### PART XXIX — READINESS ASSESSMENT

### 157\. D4 design gates

### Automation Hands — D4 review

0 / 23

### 0%

Complete repository discovery

Reconcile architectural decisions

Audit existing consumers

Preserve existing public interfaces

Approve responsibility boundaries

Approve action registry contract

Approve typed parameter contracts

Approve structured outcome contracts

Approve authority and security contracts

Approve occurrence identity semantics

Approve temporal semantics

Approve default installation semantics

Approve depreciation batch semantics

Approve period-closing prerequisites

Approve idempotency requirements

Approve recovery requirements

Approve Application integration

Approve document automation contracts

Approve offline and distributed semantics

Approve federation semantics

Complete per-file specifications

Complete requirement-to-test traceability

Independent design review

Interactive manual review tracker. This is not a measured repository readiness score.

### 158\. Production-readiness gates

Production approval shall require passing compilation, preserved compatibility, passing tests, verified security enforcement, concurrent execution correctness, financial integrity, crash recovery, backend conformance, offline verification and measured resource behaviour.

D4 design approval alone does not establish production readiness.

### 159\. Repository verification and limitations

| Item                                   | Status                             |
| -------------------------------------- | ---------------------------------- |
| Repository accessed again              | Verified                           |
| Commit pinned                          | Verified                           |
| Automation Hands directory inventory   | Complete                           |
| Cargo manifest                         | Read completely                    |
| src/lib.rs                             | Read completely                    |
| src/standard.rs                        | Read completely                    |
| Automation handler.rs                  | Read completely                    |
| Parent Application lib.rs              | Read completely                    |
| Existing test inventory                | Verified                           |
| Existing action inventory              | Verified                           |
| Existing default rule behaviour        | Verified                           |
| Expanded master design                 | Provided                           |
| Previously discussed document families | Incorporated                       |
| Full repository consumer audit         | Outstanding                        |
| Full AGENTS.md and ADR reconciliation  | Outstanding                        |
| Open PR and branch reconciliation      | Outstanding                        |
| Unpublished Security contracts         | Not independently verified         |
| Individual supporting documents        | Specified, not separately authored |
| Compilation and test execution         | Not performed                      |
| Repository modifications               | None                               |
| D4 certification                       | Outstanding                        |

The expanded directory structure, additional action families and supporting documents are proposed architecture. They are not claims that these implementations already exist.

The complete existing Automation Hands crate was inspected, but the broader dependency and consumer audit remains necessary before freezing the design.

### PART XXX — ULTIMATE AUTOMATION HANDS ARCHITECTURE

### 160\. Universal autonomous operation binding

Individuals

Households

Companies

Governments

Institutions

Independent deployments

Vimbai AutomationApproved rules and occurrences

### AUTOMATION HANDS

Universal authorised action binding

Autonomous

Secure

Deterministic

Idempotent

Concurrent

Recoverable

Extensible

Traceable

Offline-first

Distributed

Federated

Resource-aware

Verifiable

Configurable

Resilient

Application use cases

Accounting

Ledger Core

Security

Financial domains

Operational domains

Calculations

Documents

Runtime

Database

### 161\. Final architectural principle

| Component        | Fundamental purpose                            |
| ---------------- | ---------------------------------------------- |
| Intelligence     | Determines what may be useful                  |
| Automation       | Determines what an approved rule requires      |
| Workflow         | Determines applicable process transitions      |
| Security         | Determines what is permitted                   |
| Automation Hands | Invokes the authorised operation               |
| Application      | Coordinates the complete business operation    |
| Domains          | Establish business meaning                     |
| Calculations     | Establish mathematical results                 |
| Accounting       | Establishes financial treatment                |
| Ledger Core      | Establishes authoritative financial commitment |
| Runtime          | Provides execution resources                   |
| Database         | Provides durable persistence                   |
| Documents        | Establishes documentary information            |
| Events           | Communicates authoritative outcomes            |

Automation Hands shall be Vimbai's hands, not its brain, ledger, scheduler or security authority.

It shall enable Vimbai to perform approved financial, operational, administrative and documentary work without requiring users to remember every recurring obligation.

A personal Book may automatically prepare a recurring expense operation. A transport operator may automatically reconcile completed trips. A multinational company may automatically prepare thousands of depreciation operations. A government may automatically prepare periodic financial reports.

All shall use the same extensible action-binding architecture, the same authoritative Application operations and the same financial integrity guarantees, without duplicating Ledger Core or other crates.

That is the intended responsibility of `crates/application/automation-hands/`.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns effect binding and authorized application integration.

# Does not own

This file does not own identity authentication, actor permissions, custody or authoritative posting.

# Invariants

Observed pinned source `rust/crates/application/automation-hands/src/standard.rs:31` (`pub fn standard_rules(now: f64) -> Vec<Value> {`): The current automation-hands library exposes a standard rule-description collection independently of actual workers.

Revision 40 source observation at 2187ba166dcc (blob ecfce4c80c06048a624697c864f0b62e4187d201): Dedicated crate design describes separating automated decisions from execution bindings.
Proposed protected behavior: Bind action kind to code-owned typed operation, not arbitrary caller endpoints; preserve independent owner authorization and result receipts.

Reconciliation rule: Retain rule-description identity and catalogue edition separately from an observed activation, run result or business effect; a returned description is metadata only.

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

File-specific proposed acceptance (NotRun): Construct a synthetic rule catalogue with one descriptor and no observed activation or run; display descriptor and mark activation/execution unverified, never execute it.

Proposed acceptance IDs RQ02, RQ07, RQ08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]