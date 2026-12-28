**Status:** design specification. It is not evidence that anything described here is implemented. Start with "How the two halves fit together" at the end: it lists the page for every folder and the files not to build.

VIMBAI APPLICATION — COMPREHENSIVE DESIGN DOCUMENT

Target: rust/crates/application/ Design readiness target: D4 Language: Safe Rust Architectural responsibility: End-to-end application orchestration.

The Application crate must connect Vimbai's independent financial, operational, security and platform capabilities into complete business operations. It must not become another accounting engine, Ledger Core, workflow engine, database engine or Runtime.

This revised design will retain the existing calculation surface and Automation Hands architecture, incorporate the document lifecycle requirements discussed throughout this conversation, and distinguish existing implementation from proposed expansion.

1. Repository baseline

The Repository Manager has returned the actual Application directory at commit:

48ab21e9d90e95319e928a5acb5cec483eaeae8c

This is unchanged from the previous inspection.

1.1 Existing structure

rust/crates/application/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   └── realtime.rs
└── automation-hands/
    ├── Cargo.toml
    └── src/
        ├── lib.rs
        └── standard.rs

Existing file	Size

Cargo.toml	547 bytes
src/lib.rs	1,232 bytes
src/realtime.rs	3,265 bytes
automation-hands/Cargo.toml	682 bytes
automation-hands/src/lib.rs	16,324 bytes
automation-hands/src/standard.rs	8,367 bytes


There is still no standalone Application design document in this directory. The existing architectural documentation is embedded in the Rust source.

The proposed master specification shall be named APPLICATION-DESIGN.md.

2. Existing implementation and preservation requirements

2.1 Application package

The actual Cargo package is:

[package]
name = "vimbai_calculation_surface"
version = "0.1.0"
edition = "2021"

Its existing dependencies are:

serde_json
vimbai_assets
vimbai_capital_valuation
vimbai_service_finance
vimbai_service_treasury
vimbai_store

The package identity shall be preserved until its consumers have been reconciled and any proposed renaming has been approved.

2.2 Existing calculation surface

The existing src/realtime.rs implements four delegation interfaces.

Existing function	Authoritative calculation owner

npv()	Finance discounting
irr()	Capital valuation
depreciation_schedule()	Assets
amortize()	Treasury debt management


The existing source explicitly states that this layer is a doorway to calculations, not another calculator.

That principle shall be extended throughout the Application crate:

Application coordinates capabilities; it does not duplicate their implementations.

2.3 Existing service identities

The existing src/lib.rs documents:

- realtime-calculation-engine
- calculation-api
- calculator-catalogue
- /calc
- /calculators

The calculator catalogue and calculator execution shall continue to use one authoritative registration mechanism.

2.4 Existing Automation Hands

The nested package is:

vimbai_automation_hands

Its existing dependencies include Automation, Accounting, Assets, Common and Database.

The previous inspection of its implementation at the same commit established two existing automation actions:

post_depreciation
close_period

Both shall be preserved and strengthened.

The existing implementation needs structured outcomes, concurrency-safe rule installation, durable occurrence identities, authoritative time representations and explicit dependency coordination between depreciation and period closing.


---

PART I — APPLICATION ARCHITECTURE

3. Institutional purpose

Vimbai Application shall become a universal, secure, deterministic, resilient and extensible application orchestration infrastructure capable of coordinating financial and operational activities across independent Books, organisations and deployments.

It shall support:

- Individuals and households.
- Sole traders and partnerships.
- Small and multinational companies.
- Communities and nonprofit organisations.
- Governments and public institutions.
- Financial institutions.
- International organisations.
- Independently hosted Vimbai installations.
- Offline and distributed operating environments.

The architecture shall not require separate application engines for each industry or Book type.

4. Architectural position

Gateway and application hosts

APPLICATION

End-to-end business-operation coordination

Persistence and execution infrastructure

5. Fundamental capabilities

Capability	Required responsibility

Orchestration	Coordinate complete business operations
Composition	Combine authoritative capabilities
Atomicity	Establish supported transaction boundaries
Consistency	Preserve cross-component invariants
Isolation	Respect Book, organisation and transaction boundaries
Durability	Require authoritative commitment evidence
Determinism	Preserve operation inputs and applicable revisions
Idempotency	Coordinate safe operation repetition
Concurrency	Coordinate competing operations
Resilience	Recover incomplete operations
Security	Enforce authoritative security decisions
Traceability	Connect source evidence to outcomes
Scalability	Partition and bound workloads
Offline-first	Coordinate authorised local operations
Federation	Coordinate independent deployments
Interoperability	Provide consistent operations across interfaces
Extensibility	Introduce capabilities without fundamental redesign
Autonomy	Coordinate approved automatic operations
Continuous reporting	Make committed information available without waiting for period closing


6. Responsibility ownership

Component	Authoritative responsibility

Application	Complete use cases and cross-component coordination
Ledger Core	Ledger commitment and financial invariants
Ledger Services	Ledger-derived services
Accounting	Recognition, measurement and accounting treatment
Common	Universal types and primitives
Calculations	Mathematical algorithms
Database	Persistence and transaction mechanisms
Runtime	Scheduling and execution resources
Security	Security policy and decisions
RBAC	Role-based authority
ABAC	Attribute-based authority
Identity	Identity and authentication evidence
Tenancy	Organisation and Book scope
Books	Book lifecycle and configuration
Documents	Document lifecycle and content
Workflow	Workflow definitions and transitions
Automation	Automation rules and semantics
Automation Hands	Bind automation actions to use cases
Intelligence	Inference, analysis and recommendations
Multimodal	Information extraction and interpretation
Events	Event infrastructure and delivery
Offline Sync	Replication and synchronisation
Monetization	Commercial entitlement decisions
Integrations	External connectivity
Gateway	Request dispatch
Wire	Canonical representations


Previously discussed components not yet implemented shall remain explicitly identified as pending dependencies.


---

PART II — COMPLETE DIRECTORY ARCHITECTURE

7. Expanded root structure

rust/crates/application/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── APPLICATION-DESIGN.md
├── APPLICATION-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── realtime.rs
│   ├── error.rs
│   ├── result.rs
│   ├── foundation/
│   ├── context/
│   ├── contracts/
│   ├── registry/
│   ├── commands/
│   ├── queries/
│   ├── use_cases/
│   ├── orchestration/
│   ├── coordination/
│   ├── transactions/
│   ├── consistency/
│   ├── execution/
│   ├── operations/
│   ├── lifecycle/
│   ├── calculations/
│   ├── financial/
│   ├── commercial/
│   ├── organisational/
│   ├── documents/
│   ├── workflows/
│   ├── automation/
│   ├── intelligence/
│   ├── security/
│   ├── identity/
│   ├── tenancy/
│   ├── books/
│   ├── entitlements/
│   ├── concurrency/
│   ├── idempotency/
│   ├── events/
│   ├── reconciliation/
│   ├── recovery/
│   ├── offline/
│   ├── distributed/
│   ├── federation/
│   ├── integrations/
│   ├── migration/
│   ├── privacy/
│   ├── observability/
│   ├── resources/
│   ├── compatibility/
│   └── verification/
│
├── automation-hands/
├── contracts/
├── specifications/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/

The following sections expand the proposed subsystems. They describe logical responsibilities; implementation shall consolidate overlapping modules where appropriate rather than create unnecessary wrappers or empty files.


---

PART III — APPLICATION FOUNDATION

8. Foundation

src/foundation/
├── mod.rs
├── application.rs
├── application_service.rs
├── capability.rs
├── capability_reference.rs
├── operation_reference.rs
├── operation_identity.rs
├── operation_revision.rs
├── operation_descriptor.rs
├── execution_reference.rs
├── correlation.rs
├── causation.rs
├── provenance.rs
├── clock_binding.rs
├── invariants.rs
└── prelude.rs

Application-specific primitives shall describe operations, capabilities, execution references and coordination evidence.

Universal primitives such as Money, Currency, Quantity, Calendar, identifiers and timestamps must be consumed from their authoritative common components.

9. Application context

src/context/
├── mod.rs
├── application_context.rs
├── operation_context.rs
├── execution_context.rs
├── request_context.rs
├── authority_context.rs
├── correlation_context.rs
│
├── scope/
│   ├── mod.rs
│   ├── user_scope.rs
│   ├── organisation_scope.rs
│   ├── book_scope.rs
│   ├── deployment_scope.rs
│   └── verified_scope.rs
│
├── temporal/
│   ├── mod.rs
│   ├── effective_time.rs
│   ├── recorded_time.rs
│   ├── scheduled_time.rs
│   ├── execution_time.rs
│   └── calendar_binding.rs
│
├── evidence/
│   ├── mod.rs
│   ├── identity_evidence.rs
│   ├── authority_evidence.rs
│   ├── configuration_evidence.rs
│   ├── policy_revision.rs
│   └── evidence_validation.rs
│
└── propagation/
    ├── mod.rs
    ├── context_builder.rs
    ├── context_validation.rs
    ├── child_context.rs
    └── restricted_context.rs

Client-supplied identities, roles and Book identifiers shall not constitute proof of authority.

Scheduled time, actual execution time and effective accounting time shall remain distinct.

10. Contracts

src/contracts/
├── mod.rs
├── command_contract.rs
├── query_contract.rs
├── operation_contract.rs
├── execution_contract.rs
├── outcome_contract.rs
├── capability_contract.rs
├── transaction_contract.rs
├── recovery_contract.rs
├── authority_contract.rs
│
├── ports/
│   ├── mod.rs
│   ├── domain_port.rs
│   ├── calculation_port.rs
│   ├── ledger_port.rs
│   ├── persistence_port.rs
│   ├── security_port.rs
│   ├── runtime_port.rs
│   ├── event_port.rs
│   └── external_operation_port.rs
│
└── validation/
    ├── mod.rs
    ├── contract_validation.rs
    └── compatibility_validation.rs

Ports shall represent genuine architectural boundaries. They must not reproduce entire domain APIs.

11. Operation registry

src/registry/
├── mod.rs
├── operation_registry.rs
├── command_registry.rs
├── query_registry.rs
├── capability_registry.rs
├── registration.rs
├── resolution.rs
├── registry_snapshot.rs
├── registry_validation.rs
│
├── metadata/
│   ├── mod.rs
│   ├── operation_metadata.rs
│   ├── scope_requirements.rs
│   ├── authority_requirements.rs
│   ├── execution_requirements.rs
│   └── financial_effect.rs
│
└── compatibility/
    ├── mod.rs
    ├── operation_alias.rs
    ├── revision_resolution.rs
    └── deprecated_operation.rs

Each registered operation shall establish its identity, revision, input and output contracts, required authority, dependencies, transaction semantics, financial effect, recovery requirements and compatibility rules.

Adding new capabilities must not require rewriting the registry infrastructure.


---

PART IV — COMMANDS, QUERIES AND USE CASES

12. Commands

src/commands/
├── mod.rs
├── command.rs
├── command_envelope.rs
├── command_handler.rs
├── command_dispatch.rs
├── command_validation.rs
├── command_authorization.rs
├── command_execution.rs
├── command_outcome.rs
├── command_receipt.rs
├── command_rejection.rs
└── command_recovery.rs

Commands coordinate authorised changes to state.

A command shall not bypass the authoritative domain merely because Application has access to persistence interfaces.

13. Queries

src/queries/
├── mod.rs
├── query.rs
├── query_envelope.rs
├── query_handler.rs
├── query_dispatch.rs
├── query_authorization.rs
├── query_execution.rs
├── query_result.rs
│
├── consistency/
│   ├── mod.rs
│   ├── snapshot_binding.rs
│   ├── checkpoint_binding.rs
│   ├── freshness_binding.rs
│   └── completeness_binding.rs
│
├── pagination/
│   ├── mod.rs
│   ├── cursor_binding.rs
│   ├── continuation.rs
│   └── bounded_results.rs
│
└── streaming/
    ├── mod.rs
    ├── query_stream.rs
    └── result_stream.rs

Queries shall not silently produce financial mutations.

Reports shall expose their effective period, authoritative checkpoint and completeness.

14. Universal use cases

src/use_cases/
├── mod.rs
├── use_case.rs
├── use_case_descriptor.rs
├── use_case_handler.rs
├── use_case_context.rs
├── use_case_plan.rs
├── use_case_execution.rs
├── use_case_outcome.rs
├── use_case_verification.rs
│
├── composition/
│   ├── mod.rs
│   ├── sequential.rs
│   ├── conditional.rs
│   ├── parallel.rs
│   └── dependent.rs
│
└── lifecycle/
    ├── mod.rs
    ├── preparation.rs
    ├── validation.rs
    ├── authorization.rs
    ├── commitment.rs
    └── completion.rs

A use case shall represent a complete business objective, not merely an individual database operation.


---

PART V — ORCHESTRATION AND COORDINATION

15. Orchestration

src/orchestration/
├── mod.rs
├── orchestrator.rs
├── orchestration_plan.rs
├── orchestration_step.rs
├── orchestration_result.rs
│
├── planning/
│   ├── mod.rs
│   ├── capability_resolution.rs
│   ├── dependency_resolution.rs
│   ├── prerequisite_resolution.rs
│   └── execution_plan.rs
│
├── execution/
│   ├── mod.rs
│   ├── step_execution.rs
│   ├── conditional_execution.rs
│   ├── parallel_execution.rs
│   └── completion_verification.rs
│
├── checkpoints/
│   ├── mod.rs
│   ├── checkpoint.rs
│   ├── checkpoint_binding.rs
│   └── checkpoint_recovery.rs
│
└── outcomes/
    ├── mod.rs
    ├── completed.rs
    ├── rejected.rs
    ├── pending.rs
    ├── partially_completed.rs
    └── uncertain.rs

16. Coordination

src/coordination/
├── mod.rs
├── coordinator.rs
├── dependency_graph.rs
├── prerequisite.rs
├── completion_condition.rs
├── operation_dependency.rs
│
├── sequencing/
│   ├── mod.rs
│   ├── ordered_operations.rs
│   ├── dependency_order.rs
│   └── completion_barrier.rs
│
├── compensation/
│   ├── mod.rs
│   ├── compensation_plan.rs
│   ├── compensation_binding.rs
│   └── compensation_outcome.rs
│
└── verification/
    ├── mod.rs
    ├── dependency_verification.rs
    └── completion_verification.rs

Application shall coordinate operation dependencies, including dependencies across multiple domains.

A compensation operation must use the appropriate authoritative correction mechanism. Committed ledger entries must never be deleted to simulate rollback.

17. Transaction coordination

src/transactions/
├── mod.rs
├── transaction_context.rs
├── transaction_boundary.rs
├── transaction_coordinator.rs
├── transaction_requirements.rs
├── transaction_outcome.rs
│
├── atomic/
│   ├── mod.rs
│   ├── atomic_operation.rs
│   ├── unit_of_work_binding.rs
│   ├── commitment_binding.rs
│   └── rollback_binding.rs
│
├── multi_step/
│   ├── mod.rs
│   ├── operation_plan.rs
│   ├── durable_progress.rs
│   ├── completion_tracking.rs
│   └── compensation_binding.rs
│
├── financial/
│   ├── mod.rs
│   ├── accounting_instruction_binding.rs
│   ├── ledger_commitment_binding.rs
│   ├── financial_receipt.rs
│   └── commitment_verification.rs
│
└── uncertainty/
    ├── mod.rs
    ├── uncertain_commitment.rs
    ├── outcome_resolution.rs
    └── recovery_binding.rs

Execution condition	Required behaviour

Shared transactional resource	Use supported atomic transaction
Independent transactional resources	Durable multi-step coordination
External provider	Durable intent and outcome reconciliation
Failed uncommitted operation	Roll back where supported
Failed operation after commitment	Recover or perform authoritative correction
Unknown commitment outcome	Resolve original operation identity


Application must not claim atomicity that the underlying persistence and domain contracts cannot provide.

18. Consistency

src/consistency/
├── mod.rs
├── consistency_requirement.rs
├── consistency_verification.rs
├── cross_component_invariant.rs
│
├── financial/
│   ├── mod.rs
│   ├── commitment_consistency.rs
│   ├── recognition_consistency.rs
│   └── reporting_consistency.rs
│
├── references/
│   ├── mod.rs
│   ├── reference_validation.rs
│   ├── revision_validation.rs
│   └── scope_consistency.rs
│
└── reconciliation/
    ├── mod.rs
    ├── consistency_gap.rs
    └── reconciliation_binding.rs

An invoice, payroll run or asset acquisition shall not be represented as financially committed without authoritative commitment evidence.


---

PART VI — EXECUTION AND OPERATION LIFECYCLE

19. Execution

src/execution/
├── mod.rs
├── executor.rs
├── execution_request.rs
├── execution_plan.rs
├── execution_result.rs
│
├── interactive/
│   ├── mod.rs
│   ├── immediate_execution.rs
│   └── interactive_outcome.rs
│
├── background/
│   ├── mod.rs
│   ├── workload_submission.rs
│   ├── workload_reference.rs
│   └── workload_completion.rs
│
├── batch/
│   ├── mod.rs
│   ├── batch_operation.rs
│   ├── batch_partition.rs
│   ├── batch_progress.rs
│   └── batch_outcome.rs
│
└── runtime_binding/
    ├── mod.rs
    ├── execution_submission.rs
    ├── cancellation_binding.rs
    ├── deadline_binding.rs
    └── execution_status.rs

Runtime owns execution resources. Application owns the business meaning and completion requirements of the submitted work.

20. Operations

src/operations/
├── mod.rs
├── operation.rs
├── operation_status.rs
├── operation_outcome.rs
├── operation_receipt.rs
├── operation_failure.rs
├── operation_progress.rs
├── operation_completion.rs
└── operation_evidence.rs

21. Lifecycle

src/lifecycle/
├── mod.rs
├── operation_state.rs
├── operation_transition.rs
├── operation_lifecycle.rs
├── acceptance.rs
├── preparation.rs
├── execution.rs
├── commitment.rs
├── completion.rs
├── cancellation.rs
├── failure.rs
└── recovery.rs


---

Alternative outcomes

An operation can have a committed financial effect while still awaiting nonfinancial completion, such as document delivery.

These states must remain distinguishable.


---

PART VII — EXISTING CALCULATION SURFACE EXPANSION

22. Calculation architecture

src/calculations/
├── mod.rs
├── calculation_request.rs
├── calculation_context.rs
├── calculation_result.rs
├── calculation_dispatch.rs
├── calculator_registry.rs
├── calculator_descriptor.rs
├── calculator_catalogue.rs
│
├── realtime/
│   ├── mod.rs
│   ├── npv.rs
│   ├── irr.rs
│   ├── depreciation.rs
│   └── amortisation.rs
│
├── composition/
│   ├── mod.rs
│   ├── calculation_plan.rs
│   ├── dependent_calculations.rs
│   ├── scenario_execution.rs
│   └── result_composition.rs
│
├── execution/
│   ├── mod.rs
│   ├── stateless.rs
│   ├── book_scoped.rs
│   ├── historical.rs
│   ├── forecast.rs
│   ├── batch.rs
│   └── streaming.rs
│
├── verification/
│   ├── mod.rs
│   ├── calculator_conformance.rs
│   ├── representation_verification.rs
│   └── reproducibility.rs
│
└── compatibility/
    ├── mod.rs
    ├── legacy_json.rs
    └── realtime_facade.rs

The existing src/realtime.rs shall remain available as a compatibility facade.

23. Calculation coverage

Application shall coordinate authoritative calculations covering:

Family	Examples

Financial mathematics	Interest, discounting, annuities
Capital valuation	NPV, IRR, investment appraisal
Actuarial	Mortality, longevity, pension and insurance valuation
Statistics	Distributions, estimation and statistical analysis
Risk	Exposure, sensitivity and scenarios
Treasury	Debt schedules, liquidity and interest
Foreign exchange	Currency conversion and approved rate application
Assets	Depreciation, impairment and valuation
Costing	Allocation, production and service costs
Taxation	Applicable statutory calculations
Budgeting	Forecasts and scenarios
Reporting	Financial and operational measures
Environmental	Applicable activity and impact calculations


No underlying formula shall be copied into Application.

Stateless calculations need not acquire artificial Book scope, but still require applicable interface security and resource controls.


---

PART VIII — FINANCIAL USE CASES

24. Financial hierarchy

src/financial/
├── mod.rs
├── transaction_recording/
├── accounting/
├── ledger/
├── assets/
├── liabilities/
├── equity/
├── ownership/
├── finance/
├── receivables/
├── payables/
├── invoicing/
├── banking/
├── payments/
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
├── consolidation/
├── reporting/
└── period_end/

25. End-to-end transaction recording

src/financial/transaction_recording/
├── mod.rs
├── record_transaction.rs
├── transaction_submission.rs
├── source_document_binding.rs
├── counterparty_binding.rs
├── economic_event_binding.rs
├── recognition_binding.rs
├── classification_binding.rs
├── tax_treatment_binding.rs
├── accounting_instruction.rs
├── posting_coordination.rs
├── commitment_receipt.rs
├── transaction_completion.rs
├── correction_coordination.rs
└── reversal_coordination.rs

26. Accounting

src/financial/accounting/
├── mod.rs
├── recognise_transaction.rs
├── journal_submission.rs
├── adjustment_coordination.rs
├── accrual_coordination.rs
├── prepayment_coordination.rs
├── correction_coordination.rs
├── reversal_coordination.rs
├── reclassification_coordination.rs
├── opening_balance_coordination.rs
├── accounting_policy_binding.rs
├── accounting_standard_binding.rs
├── account_resolution_binding.rs
└── recognition_completion.rs

Accounting principles, IFRS, IPSAS and applicable national accounting treatment shall remain with Accounting and its authoritative standards dependencies.

27. Ledger integration

src/financial/ledger/
├── mod.rs
├── ledger_contract.rs
├── posting_request_binding.rs
├── posting_coordination.rs
├── posting_authority_binding.rs
├── commitment_receipt_binding.rs
├── commitment_status_binding.rs
├── reversal_binding.rs
├── verification_binding.rs
├── ledger_query_binding.rs
└── recovery_binding.rs

Application shall not contain a second ledger, balance engine, double-entry validator, hash chain or financial commitment implementation.

28. Assets

src/financial/assets/
├── mod.rs
├── acquisition.rs
├── capitalisation.rs
├── depreciation.rs
├── amortisation.rs
├── impairment.rs
├── revaluation.rs
├── transfer.rs
├── disposal.rs
├── lease_coordination.rs
├── asset_document_binding.rs
├── payable_binding.rs
├── accounting_binding.rs
└── asset_operation_completion.rs

29. Liabilities

src/financial/liabilities/
├── mod.rs
├── liability_recognition.rs
├── liability_measurement_binding.rs
├── liability_adjustment.rs
├── debt_restructuring.rs
├── provision_coordination.rs
├── contingent_liability_binding.rs
├── settlement_observation.rs
└── liability_derecognition.rs

30. Equity and ownership

src/financial/equity/
├── mod.rs
├── capital_contribution.rs
├── capital_reduction.rs
├── distribution_coordination.rs
├── retained_earnings_binding.rs
├── equity_instrument_binding.rs
└── equity_reconciliation.rs

src/financial/ownership/
├── mod.rs
├── ownership_registration.rs
├── ownership_change.rs
├── ownership_evidence_binding.rs
├── beneficial_ownership_binding.rs
└── financial_effect_binding.rs

31. Finance

src/financial/finance/
├── mod.rs
├── financing_operation.rs
├── capital_structure_binding.rs
├── financing_cost_binding.rs
├── investment_appraisal_binding.rs
├── financial_scenario.rs
└── financial_decision_evidence.rs

32. Receivables

src/financial/receivables/
├── mod.rs
├── receivable_recognition.rs
├── receivable_allocation.rs
├── receivable_adjustment.rs
├── ageing_query_binding.rs
├── impairment_coordination.rs
├── write_off_coordination.rs
└── receivable_reconciliation.rs

33. Payables

src/financial/payables/
├── mod.rs
├── payable_recognition.rs
├── supplier_invoice_binding.rs
├── payable_adjustment.rs
├── credit_note_binding.rs
├── settlement_observation.rs
├── payable_allocation.rs
├── ageing_query_binding.rs
└── payable_reconciliation.rs

34. Invoicing

src/financial/invoicing/
├── mod.rs
├── invoice_preparation.rs
├── invoice_validation.rs
├── invoice_approval.rs
├── invoice_issuance.rs
├── tax_binding.rs
├── receivable_binding.rs
├── credit_note_coordination.rs
├── debit_note_coordination.rs
├── document_delivery.rs
└── invoice_completion.rs

Issuing an invoice shall not automatically imply revenue recognition when the applicable accounting treatment establishes otherwise.

35. Banking

src/financial/banking/
├── mod.rs
├── statement_import.rs
├── transaction_observation.rs
├── deposit_recording.rs
├── withdrawal_recording.rs
├── transfer_recording.rs
├── bank_charge_recognition.rs
├── interest_recognition.rs
├── statement_reconciliation.rs
└── banking_completion.rs

36. Payments

src/financial/payments/
├── mod.rs
├── payment_observation.rs
├── payment_reference_binding.rs
├── receipt_confirmation.rs
├── payment_allocation.rs
├── refund_observation.rs
├── settlement_evidence_binding.rs
├── cash_collection_recording.rs
├── pos_reconciliation.rs
└── payment_completion.rs

Vimbai shall record and reconcile payments without becoming the custodian or transmitter of user funds.

37. Treasury

src/financial/treasury/
├── mod.rs
├── cash_position_query.rs
├── liquidity_coordination.rs
├── debt_recognition.rs
├── debt_schedule_binding.rs
├── interest_accrual.rs
├── debt_payment_observation.rs
├── foreign_exchange_binding.rs
├── treasury_risk_binding.rs
└── treasury_reconciliation.rs

38. Investment

src/financial/investment/
├── mod.rs
├── investment_acquisition.rs
├── instrument_reference_binding.rs
├── portfolio_operation.rs
├── valuation_binding.rs
├── income_recognition.rs
├── impairment_binding.rs
├── investment_disposal.rs
├── risk_binding.rs
└── investment_reconciliation.rs

39. Taxation

src/financial/taxation/
├── mod.rs
├── tax_context_binding.rs
├── jurisdiction_binding.rs
├── tax_treatment_binding.rs
├── tax_calculation_binding.rs
├── tax_recognition.rs
├── tax_return_preparation.rs
├── tax_return_review.rs
├── tax_submission_binding.rs
├── tax_payment_observation.rs
├── tax_adjustment.rs
└── tax_reconciliation.rs

40. Payroll

src/financial/payroll/
├── mod.rs
├── payroll_preparation.rs
├── employment_reference_binding.rs
├── attendance_binding.rs
├── timesheet_binding.rs
├── earnings_binding.rs
├── deductions_binding.rs
├── benefits_binding.rs
├── payroll_calculation_binding.rs
├── payroll_review.rs
├── payroll_approval.rs
├── payroll_commitment.rs
├── payslip_coordination.rs
├── statutory_liability_binding.rs
├── payment_observation.rs
├── payroll_correction.rs
└── payroll_completion.rs

41. Costing

src/financial/costing/
├── mod.rs
├── cost_collection.rs
├── cost_object_binding.rs
├── cost_driver_binding.rs
├── cost_allocation_coordination.rs
├── job_costing_coordination.rs
├── process_costing_coordination.rs
├── product_costing_coordination.rs
├── service_costing_coordination.rs
├── variance_binding.rs
└── costing_completion.rs

42. Budgeting

src/financial/budgeting/
├── mod.rs
├── budget_preparation.rs
├── budget_review.rs
├── budget_approval.rs
├── budget_revision.rs
├── commitment_control_binding.rs
├── budget_actual_comparison.rs
├── forecast_coordination.rs
├── scenario_coordination.rs
└── budget_completion.rs

43. Insurance

src/financial/insurance/
├── mod.rs
├── policy_recognition.rs
├── premium_binding.rs
├── coverage_binding.rs
├── claim_coordination.rs
├── reserve_binding.rs
├── reinsurance_binding.rs
├── settlement_observation.rs
└── insurance_reporting_binding.rs

44. Pensions

src/financial/pensions/
├── mod.rs
├── membership_binding.rs
├── contribution_coordination.rs
├── benefit_coordination.rs
├── pension_obligation_binding.rs
├── actuarial_valuation_binding.rs
├── funding_coordination.rs
└── pension_reporting_binding.rs

45. Actuarial operations

src/financial/actuarial/
├── mod.rs
├── actuarial_request.rs
├── model_reference.rs
├── assumption_snapshot.rs
├── valuation_context.rs
├── mortality_binding.rs
├── longevity_binding.rs
├── probability_binding.rs
├── discounting_binding.rs
├── projection_coordination.rs
├── sensitivity_coordination.rs
├── scenario_coordination.rs
├── liability_measurement_binding.rs
├── actuarial_review.rs
├── actuarial_result_binding.rs
└── actuarial_reporting.rs

Every actuarial operation shall preserve the model identity, assumption revisions, valuation date, input evidence and output provenance.

46. Risk

src/financial/risk/
├── mod.rs
├── risk_assessment_binding.rs
├── exposure_coordination.rs
├── scenario_coordination.rs
├── sensitivity_binding.rs
├── stress_testing_binding.rs
├── mitigation_operation.rs
└── risk_evidence.rs

47. Consolidation

src/financial/consolidation/
├── mod.rs
├── consolidation_request.rs
├── reporting_scope_binding.rs
├── ownership_binding.rs
├── currency_translation_binding.rs
├── intercompany_matching.rs
├── elimination_binding.rs
├── noncontrolling_interest_binding.rs
├── consolidation_adjustment.rs
└── consolidation_completion.rs

Consolidation adjustments must not silently alter the source Books' committed ledgers.


---

PART IX — COMMERCIAL AND OPERATIONAL USE CASES

48. Commercial hierarchy

src/commercial/
├── mod.rs
├── sales/
├── procurement/
├── catalogue/
├── inventory/
├── manufacturing/
├── transport/
├── logistics/
├── contracts/
├── projects/
├── services/
├── property/
└── environmental/

49. Sales

src/commercial/sales/
├── mod.rs
├── quotation_coordination.rs
├── quotation_acceptance.rs
├── sales_order_coordination.rs
├── fulfilment_coordination.rs
├── delivery_confirmation.rs
├── invoice_coordination.rs
├── receivable_coordination.rs
├── receipt_observation.rs
├── receipt_allocation.rs
├── credit_note_coordination.rs
├── sales_return.rs
├── refund_observation.rs
└── sales_completion.rs

50. Procurement

src/commercial/procurement/
├── mod.rs
├── requisition.rs
├── requisition_approval.rs
├── request_for_quotation.rs
├── supplier_quotation.rs
├── quotation_evaluation_binding.rs
├── purchase_order.rs
├── purchase_order_approval.rs
├── goods_receipt.rs
├── service_receipt.rs
├── supplier_invoice.rs
│
├── matching/
│   ├── mod.rs
│   ├── matching_coordination.rs
│   ├── two_way_matching_binding.rs
│   ├── three_way_matching_binding.rs
│   ├── discrepancy_resolution.rs
│   └── approval_binding.rs
│
├── settlement/
│   ├── mod.rs
│   ├── payment_authorization_record.rs
│   ├── external_payment_observation.rs
│   └── payable_reconciliation.rs
│
└── completion/
    ├── mod.rs
    ├── procurement_completion.rs
    └── procurement_evidence.rs

51. Catalogue

src/commercial/catalogue/
├── mod.rs
├── offering_reference.rs
├── product_selection.rs
├── service_selection.rs
├── price_snapshot_binding.rs
├── quotation_binding.rs
├── availability_binding.rs
└── catalogue_operation_binding.rs

52. Inventory

src/commercial/inventory/
├── mod.rs
│
├── receiving/
│   ├── mod.rs
│   ├── expected_receipt.rs
│   ├── goods_receipt.rs
│   ├── inspection_binding.rs
│   └── receipt_discrepancy.rs
│
├── fulfilment/
│   ├── mod.rs
│   ├── reservation_binding.rs
│   ├── allocation_binding.rs
│   ├── picking_binding.rs
│   ├── packing_binding.rs
│   ├── goods_issue.rs
│   └── dispatch_binding.rs
│
├── transfers/
│   ├── mod.rs
│   ├── stock_transfer.rs
│   ├── transfer_dispatch.rs
│   ├── transfer_receipt.rs
│   └── transfer_reconciliation.rs
│
├── control/
│   ├── mod.rs
│   ├── stocktake_coordination.rs
│   ├── stock_adjustment.rs
│   ├── loss_coordination.rs
│   ├── quarantine_binding.rs
│   └── recall_coordination.rs
│
├── financial/
│   ├── mod.rs
│   ├── inventory_valuation_binding.rs
│   ├── cost_recognition_binding.rs
│   ├── landed_cost_binding.rs
│   ├── write_down_binding.rs
│   └── inventory_reconciliation.rs
│
└── documents/
    ├── mod.rs
    ├── stock_document_binding.rs
    ├── movement_document_binding.rs
    └── inventory_evidence.rs

Inventory owns stock quantities, stock movements, reservations, batches, serials, custody and inventory valuation responsibilities established by its authoritative contracts.

Application shall coordinate their financial and documentary consequences.

53. Manufacturing

src/commercial/manufacturing/
├── mod.rs
├── production_order_binding.rs
├── bill_of_materials_binding.rs
├── material_requirement_binding.rs
├── material_issue.rs
├── material_return.rs
├── production_progress_binding.rs
├── work_in_progress_binding.rs
├── production_completion.rs
├── finished_goods_receipt.rs
├── joint_product_binding.rs
├── byproduct_binding.rs
├── scrap_binding.rs
├── production_cost_binding.rs
└── manufacturing_reconciliation.rs

54. Transport

src/commercial/transport/
├── mod.rs
│
├── passenger/
│   ├── mod.rs
│   ├── reservation_binding.rs
│   ├── ticketing_binding.rs
│   ├── passenger_service_binding.rs
│   └── fare_observation.rs
│
├── freight/
│   ├── mod.rs
│   ├── freight_order_binding.rs
│   ├── cargo_receipt_binding.rs
│   ├── custody_binding.rs
│   ├── manifest_binding.rs
│   └── delivery_confirmation.rs
│
├── operations/
│   ├── mod.rs
│   ├── trip_coordination.rs
│   ├── vehicle_assignment_binding.rs
│   ├── fuel_consumption_binding.rs
│   ├── maintenance_binding.rs
│   └── disruption_binding.rs
│
├── financial/
│   ├── mod.rs
│   ├── driver_payroll_binding.rs
│   ├── transport_cost_binding.rs
│   ├── transport_revenue_binding.rs
│   ├── invoice_binding.rs
│   └── remittance_reconciliation.rs
│
└── documents/
    ├── mod.rs
    ├── ticket_document_binding.rs
    ├── waybill_binding.rs
    ├── manifest_document_binding.rs
    └── proof_of_delivery_binding.rs

55. Logistics

src/commercial/logistics/
├── mod.rs
├── shipment_coordination.rs
├── shipment_leg_binding.rs
├── consolidation_binding.rs
├── custody_transfer.rs
├── delivery_coordination.rs
├── customs_document_binding.rs
├── freight_cost_binding.rs
└── shipment_reconciliation.rs

56. Contracts

src/commercial/contracts/
├── mod.rs
├── contract_preparation.rs
├── contract_review.rs
├── contract_approval.rs
├── signature_binding.rs
├── obligation_binding.rs
├── performance_evidence.rs
├── contract_amendment.rs
├── contract_completion.rs
└── financial_effect_binding.rs

57. Projects

src/commercial/projects/
├── mod.rs
├── project_initialization.rs
├── project_budget_binding.rs
├── project_cost_binding.rs
├── resource_binding.rs
├── milestone_binding.rs
├── progress_certificate.rs
├── project_invoice_binding.rs
└── project_completion.rs

58. Services and property

src/commercial/services/
├── mod.rs
├── service_order_binding.rs
├── service_delivery_binding.rs
├── service_acceptance.rs
├── service_cost_binding.rs
└── service_invoice_binding.rs

src/commercial/property/
├── mod.rs
├── property_reference_binding.rs
├── lease_binding.rs
├── rental_recognition.rs
├── maintenance_binding.rs
├── property_valuation_binding.rs
└── property_disposal_binding.rs

59. Environmental operations

src/commercial/environmental/
├── mod.rs
├── activity_observation.rs
├── resource_consumption_binding.rs
├── emissions_calculation_binding.rs
├── waste_record_binding.rs
├── environmental_obligation_binding.rs
├── environmental_cost_binding.rs
└── environmental_reporting_binding.rs

Future commercial and operational bindings shall only become executable when their owning capabilities exist and have approved contracts.


---

PART X — ORGANISATIONAL OPERATIONS

60. Organisational architecture

src/organisational/
├── mod.rs
│
├── organisations/
│   ├── mod.rs
│   ├── organisation_creation.rs
│   ├── organisation_configuration.rs
│   ├── membership_binding.rs
│   └── organisation_lifecycle_binding.rs
│
├── governance/
│   ├── mod.rs
│   ├── resolution_binding.rs
│   ├── approval_coordination.rs
│   ├── delegation_binding.rs
│   └── governance_evidence.rs
│
├── human_resources/
│   ├── mod.rs
│   ├── employment_binding.rs
│   ├── attendance_binding.rs
│   ├── leave_binding.rs
│   ├── payroll_binding.rs
│   └── employment_completion.rs
│
├── nonprofit/
│   ├── mod.rs
│   ├── donation_recognition.rs
│   ├── grant_coordination.rs
│   ├── restricted_fund_binding.rs
│   └── grant_reporting.rs
│
├── partnerships/
│   ├── mod.rs
│   ├── partner_reference_binding.rs
│   ├── contribution_coordination.rs
│   └── distribution_coordination.rs
│
├── compliance/
│   ├── mod.rs
│   ├── obligation_binding.rs
│   ├── evidence_collection.rs
│   ├── submission_coordination.rs
│   └── compliance_completion.rs
│
└── audit/
    ├── mod.rs
    ├── audit_request_binding.rs
    ├── evidence_coordination.rs
    ├── finding_binding.rs
    ├── corrective_operation.rs
    └── audit_completion.rs

Organisational operations shall be driven by approved configuration and authoritative capabilities rather than hardcoded industry profiles.


---

PART XI — UNIVERSAL DOCUMENT OPERATIONS

61. Document orchestration architecture

src/documents/
├── mod.rs
├── document_operation.rs
├── document_context.rs
├── document_reference.rs
│
├── ingestion/
│   ├── mod.rs
│   ├── create_document.rs
│   ├── import_document.rs
│   ├── receive_document.rs
│   ├── scan_document.rs
│   ├── multimodal_ingestion.rs
│   └── bulk_ingestion.rs
│
├── preparation/
│   ├── mod.rs
│   ├── template_binding.rs
│   ├── field_binding.rs
│   ├── numbering_binding.rs
│   ├── rendering_binding.rs
│   └── language_binding.rs
│
├── processing/
│   ├── mod.rs
│   ├── classification_binding.rs
│   ├── extraction_binding.rs
│   ├── validation_binding.rs
│   ├── duplicate_detection_binding.rs
│   ├── domain_resolution.rs
│   └── document_matching.rs
│
├── approval/
│   ├── mod.rs
│   ├── review_coordination.rs
│   ├── authorization_binding.rs
│   ├── signature_binding.rs
│   ├── rejection_coordination.rs
│   └── approval_completion.rs
│
├── financial_effect/
│   ├── mod.rs
│   ├── financial_effect_resolution.rs
│   ├── recognition_binding.rs
│   ├── posting_coordination.rs
│   ├── commitment_linkage.rs
│   └── financial_reconciliation.rs
│
├── distribution/
│   ├── mod.rs
│   ├── document_delivery_binding.rs
│   ├── document_exchange.rs
│   ├── receipt_binding.rs
│   └── delivery_recovery.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── revision_coordination.rs
│   ├── supersession_binding.rs
│   ├── retention_binding.rs
│   ├── archive_binding.rs
│   └── legal_hold_binding.rs
│
├── relationships/
│   ├── mod.rs
│   ├── source_document_link.rs
│   ├── operation_document_link.rs
│   ├── ledger_evidence_link.rs
│   └── related_document_binding.rs
│
└── verification/
    ├── mod.rs
    ├── authenticity_binding.rs
    ├── integrity_binding.rs
    ├── signature_verification.rs
    └── documentary_evidence.rs

62. Complete document catalogue

The following catalogue incorporates the document families discussed throughout this conversation. These are supported operation targets, not a hardcoded enumeration or a claim that every document is currently implemented.

62.1 Sales and commercial documents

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

62.2 Procurement documents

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

62.3 Accounting documents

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

62.4 Financial reporting documents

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

62.5 Inventory and warehouse documents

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

62.6 Inventory transfer documents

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

62.7 Inventory counting and adjustment documents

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

62.8 Inventory quality and traceability documents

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

62.9 Inventory ownership and custody documents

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

62.10 Inventory valuation documents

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

62.11 Inventory loss and environmental documents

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

62.12 Inventory planning documents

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

62.13 Manufacturing documents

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

62.14 Human resources documents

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

62.15 Payroll documents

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

62.16 Legal and contractual documents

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

62.17 Governance documents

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

62.18 Taxation and statutory documents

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

62.19 Banking and treasury documents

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

62.20 Asset and property documents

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

62.21 Budgeting and planning documents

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

62.22 Transport documents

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

62.23 Freight, logistics and international trade documents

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

62.24 Insurance and actuarial documents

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

62.25 Audit, risk and compliance documents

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

62.26 Project documents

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

62.27 Government and public-sector documents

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

62.28 Nonprofit and community documents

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

62.29 Personal and household documents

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

62.30 General administrative documents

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

63. Universal document lifecycle

Not every document shall produce a financial posting.

A purchase requisition, quotation, unsigned agreement or operational observation may have no immediate recognised financial effect.

64. Document capability ownership

Capability	Authoritative component

Templates and custom fields	Documents and applicable domains
Numbering	Documents or applicable domain
Rendering and export	Documents
Revisions	Documents
Electronic signatures	Documents and Security
Approval	Workflow and Security
Encryption	Security
OCR+	Multimodal
Multilingual representation	Common and Documents
Document relationships	Documents and domain owners
QR and integrity verification	Documents and Security
Audit evidence	Audit
Retention and legal hold	Documents and Compliance
Search	Authoritative data and document services
Bulk processing	Application and Runtime
Offline replication	Offline Sync
Notifications	Notifications
External exchange	Integrations


Application coordinates these capabilities without becoming another document engine.


---

PART XII — BOOKS, IDENTITY AND TENANCY

65. Books

src/books/
├── mod.rs
├── book_operation_context.rs
├── book_contract_binding.rs
│
├── creation/
│   ├── mod.rs
│   ├── create_book.rs
│   ├── book_initialization.rs
│   ├── defaults_binding.rs
│   ├── accounting_configuration_binding.rs
│   └── automation_installation_binding.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── activate_book.rs
│   ├── archive_book.rs
│   ├── restore_book.rs
│   └── lifecycle_authorization.rs
│
├── configuration/
│   ├── mod.rs
│   ├── configuration_binding.rs
│   ├── configuration_revision.rs
│   └── configuration_change.rs
│
├── portability/
│   ├── mod.rs
│   ├── book_import.rs
│   ├── book_export.rs
│   ├── backup_coordination.rs
│   ├── restoration_coordination.rs
│   └── container_binding.rs
│
└── access/
    ├── mod.rs
    ├── book_authority_binding.rs
    └── book_entitlement_binding.rs

66. Book portability

Proposed format	Application operation

.vbook	Book import and export
.vbooks	Book collection operations
.vbackup	Backup and restoration
.vdelta	Change-package coordination
.vdoc	Protected document exchange
.vtemplate	Template exchange


Application shall not implement the underlying container formats or cryptography.

67. Identity

src/identity/
├── mod.rs
├── authenticated_subject.rs
├── platform_identity_binding.rs
├── domain_identity_binding.rs
├── economic_identity_reference.rs
├── service_identity_binding.rs
├── automation_identity_binding.rs
├── identity_evidence.rs
└── identity_verification.rs

68. Tenancy

src/tenancy/
├── mod.rs
├── tenancy_contract.rs
├── organisation_context.rs
├── book_context.rs
├── verified_membership.rs
├── scope_validation.rs
├── cross_organisation_operation.rs
├── cross_book_operation.rs
├── authority_boundary.rs
└── tenancy_verification.rs

Application shall preserve the approved organisation and Book ownership rules, including the prohibition against unauthorised Book detachment or cross-Book access.

69. Entitlements

src/entitlements/
├── mod.rs
├── entitlement_context.rs
├── capability_entitlement_binding.rs
├── book_entitlement_binding.rs
├── entitlement_verification.rs
├── entitlement_expiration.rs
└── entitlement_outcome.rs

Application shall consume authoritative Monetization decisions. It must not hardcode subscription prices, trials or paid feature allocations.

Adding a Book type must not require rewriting the entire Application crate.


---

PART XIII — WORKFLOW AND AUTOMATION

70. Workflow integration

src/workflows/
├── mod.rs
├── workflow_contract.rs
├── workflow_context.rs
├── workflow_operation_binding.rs
├── workflow_instance_binding.rs
├── workflow_transition_binding.rs
├── workflow_prerequisite_binding.rs
├── workflow_approval_binding.rs
├── workflow_completion_binding.rs
├── workflow_failure_binding.rs
└── workflow_recovery_binding.rs

71. Automation integration

src/automation/
├── mod.rs
├── automation_contract.rs
├── automation_context.rs
├── automation_operation.rs
├── action_descriptor.rs
├── action_registration.rs
├── action_resolution.rs
├── action_authorization.rs
├── action_execution.rs
├── action_outcome.rs
├── occurrence_identity.rs
├── scheduled_context.rs
└── automation_recovery.rs

72. Expand existing Automation Hands

automation-hands/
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
│   ├── context.rs
│   ├── registry.rs
│   ├── handler.rs
│   ├── outcome.rs
│   │
│   ├── actions/
│   │   ├── mod.rs
│   │   ├── accounting/
│   │   │   ├── mod.rs
│   │   │   ├── close_period.rs
│   │   │   ├── recurring_accrual.rs
│   │   │   └── recurring_prepayment.rs
│   │   ├── assets/
│   │   │   ├── mod.rs
│   │   │   ├── post_depreciation.rs
│   │   │   └── post_amortisation.rs
│   │   ├── invoicing/
│   │   │   ├── mod.rs
│   │   │   └── recurring_invoice.rs
│   │   ├── payroll/
│   │   │   ├── mod.rs
│   │   │   └── prepare_payroll.rs
│   │   ├── reporting/
│   │   │   ├── mod.rs
│   │   │   └── prepare_report.rs
│   │   ├── taxation/
│   │   │   ├── mod.rs
│   │   │   └── prepare_return.rs
│   │   └── reconciliation/
│   │       ├── mod.rs
│   │       └── reconcile_records.rs
│   │
│   ├── defaults/
│   │   ├── mod.rs
│   │   ├── template_binding.rs
│   │   ├── installation.rs
│   │   ├── installation_identity.rs
│   │   └── revision_migration.rs
│   │
│   ├── authority/
│   │   ├── mod.rs
│   │   ├── delegated_authority.rs
│   │   └── action_authorization.rs
│   │
│   └── recovery/
│       ├── mod.rs
│       ├── occurrence_recovery.rs
│       └── outcome_reconciliation.rs
│
├── docs/
├── tests/
├── benches/
└── fixtures/

Automation Hands shall delegate to the same authorised Application use cases used by interactive clients.

It must not become a parallel implementation of those operations.


---

PART XIV — CONTINUOUS ACCOUNTING AND REPORTING

73. Period-end operations

src/financial/period_end/
├── mod.rs
├── period_end_operation.rs
├── period_end_context.rs
├── period_end_plan.rs
├── period_end_requirements.rs
│
├── preparation/
│   ├── mod.rs
│   ├── calendar_resolution.rs
│   ├── applicable_operations.rs
│   └── prerequisite_snapshot.rs
│
├── adjustments/
│   ├── mod.rs
│   ├── depreciation_binding.rs
│   ├── amortisation_binding.rs
│   ├── accrual_binding.rs
│   ├── prepayment_binding.rs
│   ├── valuation_binding.rs
│   └── impairment_binding.rs
│
├── verification/
│   ├── mod.rs
│   ├── adjustment_completion.rs
│   ├── reconciliation_binding.rs
│   ├── outstanding_operation_binding.rs
│   └── close_eligibility_binding.rs
│
├── closing/
│   ├── mod.rs
│   ├── close_period.rs
│   ├── closing_receipt.rs
│   └── closing_recovery.rs
│
└── reopening/
    ├── mod.rs
    ├── reopen_request.rs
    ├── reopen_authorization.rs
    ├── reopen_binding.rs
    └── reopen_evidence.rs

Reopening shall only be exposed if authorised by the applicable Accounting contract.

74. Correct the existing automation dependency

The previously inspected implementation schedules depreciation and period closing for the same due time.

The expanded architecture shall coordinate their prerequisites explicitly.

Scheduled period-end occurrence

Authoritative close eligibility verification

Eligible
Close period

Unresolved
Keep closing pending

75. Continuous reporting

src/financial/reporting/
├── mod.rs
├── report_request.rs
├── report_context.rs
├── reporting_scope.rs
├── reporting_period_binding.rs
├── reporting_checkpoint.rs
│
├── financial_statements/
│   ├── mod.rs
│   ├── financial_position.rs
│   ├── income_statement.rs
│   ├── comprehensive_income.rs
│   ├── cash_flow.rs
│   ├── changes_in_equity.rs
│   ├── trial_balance.rs
│   └── disclosures_binding.rs
│
├── management/
│   ├── mod.rs
│   ├── performance_report.rs
│   ├── budget_comparison.rs
│   ├── profitability_binding.rs
│   └── operational_report.rs
│
├── historical/
│   ├── mod.rs
│   ├── as_of_reporting.rs
│   ├── historical_snapshot.rs
│   └── comparative_reporting.rs
│
├── consolidated/
│   ├── mod.rs
│   ├── consolidation_binding.rs
│   └── consolidated_report.rs
│
└── delivery/
    ├── mod.rs
    ├── report_stream.rs
    ├── report_export.rs
    └── report_document_binding.rs

Users shall be able to request statements and reports for any supported minute, hour, day, week, month, quarter, year or custom accounting period.

They shall not need to wait for month-end or year-end closing.

Reports must distinguish:

Information state	Meaning

Committed	Authoritative financial information
Pending	Financial recognition not yet completed
Provisional	Subject to further verification
Forecast	Expected future information
Historical	Information at a specified effective period or checkpoint
Restated	Information reflecting authorised subsequent corrections



---

PART XV — INTELLIGENCE AND MULTIMODAL

76. Intelligence integration

src/intelligence/
├── mod.rs
├── intelligence_contract.rs
├── intelligence_context.rs
├── observation_binding.rs
├── recommendation_binding.rs
├── inference_binding.rs
├── explanation_binding.rs
├── recommendation_review.rs
├── approved_action_binding.rs
├── multimodal_result_binding.rs
└── evidence_linkage.rs

Vimbai Intelligence may provide deterministic, statistical, optimisation-based or other approved intelligence capabilities.

Application shall coordinate authorised actions resulting from those capabilities.

77. Multimodal and OCR+ processing

Application must not implement OCR, speech recognition, image interpretation or intelligence algorithms.

An extracted figure or recommendation is not automatically an authorised financial transaction.


---

PART XVI — SECURITY

78. Security architecture

src/security/
├── mod.rs
├── security_contract.rs
├── security_context.rs
├── operation_authority.rs
├── security_decision_binding.rs
│
├── enforcement/
│   ├── mod.rs
│   ├── command_enforcement.rs
│   ├── query_enforcement.rs
│   ├── transaction_enforcement.rs
│   ├── workflow_enforcement.rs
│   └── automation_enforcement.rs
│
├── obligations/
│   ├── mod.rs
│   ├── obligation_binding.rs
│   ├── approval_binding.rs
│   ├── step_up_binding.rs
│   └── evidence_requirement.rs
│
├── delegation/
│   ├── mod.rs
│   ├── delegated_authority_binding.rs
│   ├── authority_expiration.rs
│   └── authority_revocation.rs
│
└── verification/
    ├── mod.rs
    ├── authority_verification.rs
    ├── security_context_verification.rs
    └── commitment_authority_verification.rs

79. Security decision semantics

Decision	Application behaviour

Permit	Execute subject to obligations
Deny	Refuse
Approval required	Establish pending approval
Step-up required	Require additional authoritative evidence
Indeterminate	Do not grant protected execution
Not applicable	Follow authoritative policy composition


The expanded Security implementation previously discussed shall be consumed through its approved contracts once those contracts are available for verification.

Application must not independently implement RBAC, ABAC, cryptography or zero-trust policy evaluation.


---

PART XVII — CONCURRENCY AND IDEMPOTENCY

80. Concurrency

src/concurrency/
├── mod.rs
├── concurrency_requirement.rs
├── operation_conflict.rs
├── concurrent_execution.rs
│
├── optimistic/
│   ├── mod.rs
│   ├── expected_revision.rs
│   ├── revision_conflict.rs
│   └── retry_binding.rs
│
├── coordination/
│   ├── mod.rs
│   ├── resource_scope.rs
│   ├── operation_ordering.rs
│   ├── exclusive_operation_binding.rs
│   └── dependency_barrier.rs
│
└── verification/
    ├── mod.rs
    ├── conflict_verification.rs
    └── concurrent_outcome_verification.rs

Application shall establish business-operation concurrency requirements while Database, Runtime and authoritative domains enforce their underlying guarantees.

81. Idempotency

src/idempotency/
├── mod.rs
├── operation_key.rs
├── operation_fingerprint_binding.rs
├── idempotency_context.rs
├── idempotency_requirement.rs
├── duplicate_operation_binding.rs
├── conflicting_replay.rs
├── commitment_lookup.rs
├── replay_eligibility.rs
└── outcome_recovery.rs

The same operation identity shall survive network retries, application restarts, worker failures, offline reconnection and distributed failover.

Reusing an identity with materially different inputs must produce an explicit conflict.


---

PART XVIII — EVENTS, RECONCILIATION AND RECOVERY

82. Events

src/events/
├── mod.rs
├── event_contract_binding.rs
├── operation_event_context.rs
├── domain_event_binding.rs
├── commitment_event_binding.rs
├── outbox_binding.rs
├── publication_coordination.rs
├── publication_status.rs
├── correlation_binding.rs
└── event_recovery.rs

Application shall coordinate authoritative business events. Platform Events owns delivery infrastructure.

Business events must not be inferred merely from HTTP paths or successful response codes.

83. Reconciliation

src/reconciliation/
├── mod.rs
├── reconciliation_request.rs
├── reconciliation_context.rs
├── reconciliation_plan.rs
├── reconciliation_result.rs
│
├── financial/
│   ├── mod.rs
│   ├── ledger_reconciliation_binding.rs
│   ├── bank_reconciliation_binding.rs
│   ├── receivable_reconciliation_binding.rs
│   └── payable_reconciliation_binding.rs
│
├── operational/
│   ├── mod.rs
│   ├── document_reconciliation.rs
│   ├── inventory_reconciliation_binding.rs
│   ├── transport_reconciliation_binding.rs
│   ├── external_operation_reconciliation.rs
│   └── incomplete_operation_reconciliation.rs
│
└── resolution/
    ├── mod.rs
    ├── discrepancy_binding.rs
    ├── correction_coordination.rs
    └── resolution_evidence.rs

84. Recovery

src/recovery/
├── mod.rs
├── recovery_context.rs
├── recovery_plan.rs
├── recovery_requirement.rs
├── recovery_outcome.rs
│
├── interruption/
│   ├── mod.rs
│   ├── interrupted_operation.rs
│   ├── incomplete_operation.rs
│   └── uncertain_operation.rs
│
├── resumption/
│   ├── mod.rs
│   ├── checkpoint_resolution.rs
│   ├── completed_step_resolution.rs
│   ├── remaining_step_resolution.rs
│   └── authority_revalidation.rs
│
├── compensation/
│   ├── mod.rs
│   ├── corrective_operation_binding.rs
│   ├── reversal_binding.rs
│   └── compensation_verification.rs
│
└── verification/
    ├── mod.rs
    ├── recovery_verification.rs
    └── final_outcome_verification.rs

85. Recovery after financial commitment

Operation begins

Ledger commitment established

Application crashes before completion

Recover original operation identity

Resolve authoritative commitment status

Complete remaining authorised steps

Recovery shall never create a second financial commitment merely because the original response was lost.


---

PART XIX — OFFLINE, DISTRIBUTED AND FEDERATED OPERATIONS

86. Offline

src/offline/
├── mod.rs
├── offline_context.rs
├── offline_capability.rs
├── offline_operation_policy_binding.rs
├── local_execution_binding.rs
├── local_authority_binding.rs
│
├── operations/
│   ├── mod.rs
│   ├── offline_command.rs
│   ├── offline_query.rs
│   ├── provisional_operation.rs
│   └── deferred_operation.rs
│
├── synchronisation/
│   ├── mod.rs
│   ├── operation_exchange_binding.rs
│   ├── commitment_reconciliation.rs
│   ├── conflict_binding.rs
│   └── convergence_evidence.rs
│
└── recovery/
    ├── mod.rs
    ├── reconnect_coordination.rs
    └── pending_operation_resolution.rs

Offline authority	Behaviour

Locally authoritative	Complete locally
Delegated	Execute within valid delegated authority
Provisional	Record provisional outcome
Deferred	Await required dependency
Online-required	Refuse offline execution
Conflicted	Resolve through authoritative synchronisation


87. Distributed operations

src/distributed/
├── mod.rs
├── distributed_context.rs
├── execution_location.rs
├── authority_location.rs
├── operation_partition.rs
│
├── coordination/
│   ├── mod.rs
│   ├── distributed_operation.rs
│   ├── participant_binding.rs
│   ├── coordination_status.rs
│   └── completion_binding.rs
│
├── authority/
│   ├── mod.rs
│   ├── authority_epoch_binding.rs
│   ├── fencing_binding.rs
│   └── authority_resolution.rs
│
└── recovery/
    ├── mod.rs
    ├── participant_failure.rs
    ├── partition_recovery.rs
    └── outcome_reconciliation.rs

Application shall consume authoritative distributed coordination guarantees without implementing its own consensus engine.

88. Federation

src/federation/
├── mod.rs
├── federation_context.rs
├── deployment_reference.rs
├── federated_operation.rs
├── federated_authority_binding.rs
│
├── exchange/
│   ├── mod.rs
│   ├── document_exchange.rs
│   ├── operation_exchange.rs
│   ├── evidence_exchange.rs
│   └── outcome_exchange.rs
│
├── coordination/
│   ├── mod.rs
│   ├── participant_coordination.rs
│   ├── cross_deployment_operation.rs
│   └── completion_verification.rs
│
└── recovery/
    ├── mod.rs
    ├── disconnected_participant.rs
    └── federated_reconciliation.rs

Independent installations shall retain sovereignty over their own data and ledger commitments.

A failure in one organisation or deployment should be isolated through approved resource and authority boundaries rather than bring unrelated operations down.


---

PART XX — INTEGRATIONS AND MIGRATION

89. External integrations

src/integrations/
├── mod.rs
├── integration_contract.rs
├── external_operation.rs
├── external_operation_context.rs
├── external_reference.rs
│
├── submission/
│   ├── mod.rs
│   ├── submission_coordination.rs
│   ├── submission_identity.rs
│   └── submission_outcome.rs
│
├── reception/
│   ├── mod.rs
│   ├── external_observation.rs
│   ├── external_evidence_binding.rs
│   └── incoming_operation.rs
│
└── reconciliation/
    ├── mod.rs
    ├── external_outcome_resolution.rs
    └── external_operation_recovery.rs

90. Migration from existing systems and hard books

src/migration/
├── mod.rs
├── migration_request.rs
├── migration_context.rs
├── migration_plan.rs
│
├── ingestion/
│   ├── mod.rs
│   ├── digital_import.rs
│   ├── spreadsheet_import.rs
│   ├── document_import.rs
│   ├── database_import_binding.rs
│   └── hard_book_ingestion.rs
│
├── mapping/
│   ├── mod.rs
│   ├── account_mapping_binding.rs
│   ├── identity_mapping_binding.rs
│   ├── currency_mapping_binding.rs
│   └── classification_mapping_binding.rs
│
├── validation/
│   ├── mod.rs
│   ├── source_validation.rs
│   ├── duplicate_resolution.rs
│   ├── balance_verification.rs
│   └── migration_review.rs
│
├── commitment/
│   ├── mod.rs
│   ├── opening_balance_binding.rs
│   ├── historical_record_binding.rs
│   ├── migration_commitment.rs
│   └── migration_receipt.rs
│
└── reconciliation/
    ├── mod.rs
    ├── source_target_reconciliation.rs
    └── migration_completion.rs

Migration shall support approved imports from other financial systems, spreadsheets, databases, scanned documents and handwritten books.

Historical transactions must not be blindly reposted when their effects are already included in imported opening balances.


---

PART XXI — PRIVACY, RESOURCES AND OBSERVABILITY

91. Privacy

src/privacy/
├── mod.rs
├── data_minimization.rs
├── classification_binding.rs
├── disclosure_binding.rs
├── redaction_binding.rs
├── retention_binding.rs
├── sensitive_context.rs
└── privacy_verification.rs

92. Observability

src/observability/
├── mod.rs
├── operation_observation.rs
├── operation_metrics.rs
├── operation_trace.rs
├── correlation_binding.rs
├── failure_observation.rs
├── completion_observation.rs
├── audit_evidence_binding.rs
└── diagnostic_redaction.rs

93. Resource awareness

src/resources/
├── mod.rs
├── operation_resource_profile.rs
├── resource_requirement.rs
├── resource_budget_binding.rs
├── workload_classification.rs
├── bounded_processing.rs
├── batch_partitioning.rs
├── streaming_binding.rs
├── cancellation_binding.rs
├── backpressure_binding.rs
└── resource_exhaustion.rs

Application shall support low-resource mobile devices, local computers, self-hosted servers and distributed institutional deployments.

Resource limits shall be configurable. Scalability must not be confused with unbounded memory, concurrency or queue sizes.


---

PART XXII — ERRORS, COMPATIBILITY AND VERIFICATION

94. Structured errors

src/error.rs
src/result.rs

Error category	Meaning

Invalid input	Request cannot be interpreted
Unauthorized	Required authority absent
Approval required	Operation awaits approval
Unsupported capability	No authoritative implementation
Conflict	Competing state or revision
Rejected	Authoritative refusal
Dependency unavailable	Required component unavailable
Partial completion	Some effects established
Uncertain commitment	Original outcome requires resolution
Recovery required	Operation requires resumption
Resource exhausted	Required execution budget unavailable


Errors shall have stable machine-readable classifications. English error-message matching shall not determine financial behaviour.

95. Compatibility

src/compatibility/
├── mod.rs
├── legacy_calculation_surface.rs
├── legacy_realtime.rs
├── legacy_json.rs
├── legacy_store_error.rs
├── legacy_automation_actions.rs
├── operation_alias.rs
├── contract_revision.rs
├── migration_binding.rs
└── compatibility_verification.rs

96. Verification

src/verification/
├── mod.rs
├── operation_verification.rs
├── outcome_verification.rs
├── evidence_verification.rs
├── commitment_verification.rs
├── dependency_verification.rs
├── contract_verification.rs
├── consistency_verification.rs
├── recovery_verification.rs
└── conformance_binding.rs

Verification shall consume authoritative evidence rather than independently reconstruct financial truth.


---

PART XXIII — MANDATORY APPLICATION INVARIANTS

97. Engineering requirements

ID	Mandatory invariant

APP-001	Safe Rust only
APP-002	No duplicated Ledger Core
APP-003	No duplicated financial algorithms
APP-004	No duplicated domain authority
APP-005	No duplicated security engine
APP-006	Explicit operation identity
APP-007	Explicit operation revision
APP-008	Verified execution authority
APP-009	Verified Book scope
APP-010	Verified organisation scope
APP-011	Authoritative exact monetary representation
APP-012	Authoritative accounting treatment
APP-013	Authoritative financial commitment
APP-014	Explicit transaction boundaries
APP-015	No fabricated atomicity
APP-016	Stable idempotency identity
APP-017	Structured operation outcomes
APP-018	Explicit partial completion
APP-019	Explicit uncertain commitment
APP-020	Recoverable operations
APP-021	No deletion of committed ledger entries
APP-022	Authoritative corrective operations
APP-023	No duplicated database engine
APP-024	Database neutrality
APP-025	Deterministic prerequisite resolution
APP-026	Reproducible operation evidence
APP-027	Bounded processing
APP-028	Resource-aware execution
APP-029	Concurrent operation safety
APP-030	Revision consistency
APP-031	Explicit dependency ordering
APP-032	No premature period closing
APP-033	Continuous reporting
APP-034	Authoritative event semantics
APP-035	No inferred financial commitment
APP-036	Durable recovery
APP-037	Offline authority enforcement
APP-038	Explicit provisional outcomes
APP-039	Distributed authority preservation
APP-040	Federated sovereignty
APP-041	Tenant isolation
APP-042	Book isolation
APP-043	Privacy-preserving evidence
APP-044	Document-type extensibility
APP-045	Book-type extensibility
APP-046	No hardcoded industry logic
APP-047	No hardcoded commercial pricing
APP-048	No custody of user funds
APP-049	Automation authority enforcement
APP-050	Stable automation occurrence identity
APP-051	No duplicate depreciation
APP-052	No duplicate period closing
APP-053	No unauthorised automatic posting
APP-054	Calculation delegation
APP-055	Calculation catalogue consistency
APP-056	Actuarial model traceability
APP-057	Authoritative document relationships
APP-058	No unauthorised posting from OCR
APP-059	Backward compatibility
APP-060	No circular crate dependencies
APP-061	Explicit capability availability
APP-062	No silent unsupported operations
APP-063	No silent representation failures
APP-064	Structured errors
APP-065	Requirement-to-test traceability
APP-066	Independently verifiable outcomes
APP-067	No placeholder production implementations
APP-068	Self-hosting compatibility
APP-069	No mandatory central server for authorised local operations
APP-070	Long-term technological independence
APP-071	Cancellation cannot erase committed effects
APP-072	Document delivery and financial commitment remain distinct
APP-073	No financial posting from document type alone
APP-074	Authoritative commercial entitlement enforcement
APP-075	No duplicated orchestration across clients and automation
APP-076	Configurable resource budgets
APP-077	Failure isolation
APP-078	Explicit historical reporting checkpoints
APP-079	No duplicated persistence of authoritative financial facts
APP-080	Approved dependency and architectural evolution



---

PART XXIV — DOCUMENTATION ARCHITECTURE

98. Master documents

application/
├── AGENTS.md
├── README.md
├── APPLICATION-DESIGN.md
├── APPLICATION-CONTRACT.md
└── CHANGELOG.md

99. Machine-readable contracts

contracts/
├── README.md
├── operation-descriptor.schema.json
├── command-envelope.schema.json
├── query-envelope.schema.json
├── operation-outcome.schema.json
├── operation-receipt.schema.json
├── execution-plan.schema.json
├── recovery-plan.schema.json
├── capability-registry.schema.json
├── requirements-registry.json
├── ownership-registry.json
│
├── commands/
├── queries/
├── operations/
├── outcomes/
├── orchestration/
├── recovery/
├── automation/
└── conformance/

Published contracts must be reconciled with the repository-wide authoritative contract hierarchy. No duplicate Money, Ledger, Security or domain schemas shall be created.

100. Normative specifications

specifications/
├── APPLICATION-SEMANTIC-CONTRACT.md
├── APPLICATION-DEPENDENCY-CONTRACT.md
├── APPLICATION-OPERATION-MODEL.md
├── APPLICATION-COMMAND-MODEL.md
├── APPLICATION-QUERY-MODEL.md
├── APPLICATION-CONTEXT-MODEL.md
├── APPLICATION-USE-CASE-MODEL.md
├── APPLICATION-ORCHESTRATION.md
├── APPLICATION-COORDINATION.md
├── APPLICATION-TRANSACTION-SEMANTICS.md
├── APPLICATION-CONSISTENCY.md
├── APPLICATION-COMMITMENT-SEMANTICS.md
├── APPLICATION-IDEMPOTENCY.md
├── APPLICATION-CONCURRENCY.md
├── APPLICATION-RECOVERY.md
├── APPLICATION-UNCERTAIN-OUTCOMES.md
├── APPLICATION-CALCULATION-DELEGATION.md
├── APPLICATION-FINANCIAL-OPERATIONS.md
├── APPLICATION-COMMERCIAL-OPERATIONS.md
├── APPLICATION-PERIOD-END.md
├── APPLICATION-CONTINUOUS-REPORTING.md
├── APPLICATION-DOCUMENT-OPERATIONS.md
├── APPLICATION-WORKFLOW-BINDING.md
├── APPLICATION-AUTOMATION-BINDING.md
├── APPLICATION-SECURITY.md
├── APPLICATION-TENANCY.md
├── APPLICATION-BOOK-CONTEXT.md
├── APPLICATION-ENTITLEMENTS.md
├── APPLICATION-OFFLINE.md
├── APPLICATION-DISTRIBUTED.md
├── APPLICATION-FEDERATION.md
├── APPLICATION-EVENTS.md
├── APPLICATION-MIGRATION.md
├── APPLICATION-PRIVACY.md
├── APPLICATION-RESOURCE-PROTECTION.md
└── APPLICATION-COMPATIBILITY.md

101. Supporting design documents

docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── APPLICATION_CONTEXT.md
├── OPERATION_REGISTRY.md
├── COMMAND_PROCESSING.md
├── QUERY_PROCESSING.md
├── USE_CASES.md
├── ORCHESTRATION.md
├── COORDINATION.md
├── TRANSACTION_COORDINATION.md
├── CROSS_COMPONENT_CONSISTENCY.md
├── EXECUTION.md
├── OPERATION_LIFECYCLE.md
├── CALCULATION_SURFACE.md
├── FINANCIAL_OPERATIONS.md
├── COMMERCIAL_OPERATIONS.md
├── ORGANISATIONAL_OPERATIONS.md
├── DOCUMENT_OPERATIONS.md
├── DOCUMENT_CATALOGUE.md
├── PROCUREMENT_LIFECYCLE.md
├── SALES_LIFECYCLE.md
├── INVENTORY_LIFECYCLE.md
├── TRANSPORT_LIFECYCLE.md
├── MANUFACTURING_LIFECYCLE.md
├── AUTOMATION.md
├── PERIOD_END_PROCESSING.md
├── CONTINUOUS_REPORTING.md
├── WORKFLOW_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── IDENTITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── ENTITLEMENT_INTEGRATION.md
├── CONCURRENCY.md
├── IDEMPOTENCY.md
├── EVENT_COORDINATION.md
├── RECONCILIATION.md
├── RECOVERY.md
├── OFFLINE_OPERATION.md
├── DISTRIBUTED_OPERATION.md
├── FEDERATION.md
├── INTELLIGENCE_INTEGRATION.md
├── MULTIMODAL_INTEGRATION.md
├── MIGRATION.md
├── PRIVACY.md
├── OBSERVABILITY.md
├── RESOURCE_MANAGEMENT.md
├── COMPATIBILITY.md
├── SCALABILITY.md
├── PERFORMANCE.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
└── READINESS.md

102. Common integration documentation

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

103. Kernel integration documentation

docs/integration/kernel/
├── LEDGER_CORE_INTEGRATION.md
└── LEDGER_SERVICES_INTEGRATION.md

104. Domain integration documentation

docs/integration/domains/
├── ACCOUNTING_INTEGRATION.md
├── ASSETS_INTEGRATION.md
├── LIABILITIES_INTEGRATION.md
├── EQUITY_INTEGRATION.md
├── OWNERSHIP_INTEGRATION.md
├── INVESTMENT_INTEGRATION.md
├── TREASURY_INTEGRATION.md
├── FINANCE_INTEGRATION.md
├── BANKING_INTEGRATION.md
├── PAYMENTS_INTEGRATION.md
├── RECEIVABLES_INTEGRATION.md
├── PAYABLES_INTEGRATION.md
├── INVOICING_INTEGRATION.md
├── PAYROLL_INTEGRATION.md
├── TAXATION_INTEGRATION.md
├── BUDGETING_INTEGRATION.md
├── COSTING_INTEGRATION.md
├── RISK_INTEGRATION.md
├── INSURANCE_INTEGRATION.md
├── PENSIONS_INTEGRATION.md
├── REPORTING_INTEGRATION.md
├── ANALYTICS_INTEGRATION.md
├── ENVIRONMENTAL_INTEGRATION.md
├── AUDIT_INTEGRATION.md
├── COMPLIANCE_INTEGRATION.md
├── DATA_INTEGRATION.md
├── CATALOGUE_INTEGRATION.md
├── INVENTORY_INTEGRATION.md
├── TRANSPORT_INTEGRATION.md
├── MANUFACTURING_INTEGRATION.md
├── NPO_INTEGRATION.md
├── PARTNERSHIPS_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── AUTOMATION_INTEGRATION.md
├── WORKFLOW_INTEGRATION.md
├── INTELLIGENCE_INTEGRATION.md
└── MULTIMODAL_INTEGRATION.md

105. Platform integration documentation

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

106. Infrastructure integration documentation

docs/integration/infrastructure/
├── DATABASE_INTEGRATION.md
├── SQLITE_INTEGRATION.md
├── POSTGRESQL_INTEGRATION.md
├── WIRE_INTEGRATION.md
├── GATEWAY_INTEGRATION.md
├── RUNTIME_INTEGRATION.md
├── API_SERVER_INTEGRATION.md
├── LOCAL_RUNTIME_INTEGRATION.md
├── WORKER_INTEGRATION.md
├── SYNC_SERVER_INTEGRATION.md
├── AUTOMATION_HANDS_INTEGRATION.md
└── EXTERNAL_CLIENT_INTEGRATION.md

Database-specific documents shall describe required guarantees and conformance evidence, not introduce database-specific business logic.

107. Document-family design documents

docs/documents/
├── UNIVERSAL_DOCUMENT_LIFECYCLE.md
├── DOCUMENT_OPERATION_REGISTRY.md
├── DOCUMENT_FINANCIAL_EFFECTS.md
├── DOCUMENT_RELATIONSHIPS.md
├── DOCUMENT_AUTHORITY.md
├── DOCUMENT_VERIFICATION.md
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

Each document-family specification shall establish the Application-side operation mapping, authority requirements, domain dependencies, financial effect conditions, recovery behaviour and documentary evidence.

It shall reference the owning domain's document definition instead of reproducing it.

108. Architecture documentation

docs/architecture/
├── overview.md
├── dependency-model.md
├── responsibility-model.md
├── application-context-model.md
├── operation-model.md
├── command-model.md
├── query-model.md
├── orchestration-model.md
├── transaction-model.md
├── commitment-model.md
├── consistency-model.md
├── lifecycle-model.md
├── calculation-model.md
├── financial-processing-model.md
├── commercial-processing-model.md
├── document-lifecycle-model.md
├── automation-model.md
├── period-end-model.md
├── continuous-reporting-model.md
├── security-model.md
├── tenancy-model.md
├── concurrency-model.md
├── idempotency-model.md
├── recovery-model.md
├── offline-model.md
├── distributed-model.md
├── federation-model.md
├── migration-model.md
├── resource-model.md
└── verification-model.md

109. Subsystem documentation

docs/subsystems/
├── foundation/
├── context/
├── contracts/
├── registry/
├── commands/
├── queries/
├── use_cases/
├── orchestration/
├── coordination/
├── transactions/
├── consistency/
├── execution/
├── operations/
├── lifecycle/
├── calculations/
├── financial/
├── commercial/
├── organisational/
├── documents/
├── workflows/
├── automation/
├── intelligence/
├── security/
├── identity/
├── tenancy/
├── books/
├── entitlements/
├── concurrency/
├── idempotency/
├── events/
├── reconciliation/
├── recovery/
├── offline/
├── distributed/
├── federation/
├── integrations/
├── migration/
├── privacy/
├── observability/
├── resources/
├── compatibility/
└── verification/

Each directory shall mirror the approved source subsystem hierarchy, including nested directories.

110. Per-file design documentation

docs/components/
├── Cargo.toml.md
├── lib.md
├── realtime.md
├── error.md
├── result.md
│
├── context/
│   ├── mod.md
│   ├── application_context.md
│   ├── operation_context.md
│   └── scope/
│       ├── mod.md
│       ├── book_scope.md
│       └── verified_scope.md
│
├── transactions/
│   ├── transaction_boundary.md
│   ├── transaction_coordinator.md
│   └── financial/
│       ├── commitment_verification.md
│       └── ledger_commitment_binding.md
│
└── ...mirror every approved source component

Every substantive file shall have a traceable design specification containing:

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

Inapplicable sections shall be justified. Documents must contain component-specific engineering information rather than repeated generic boilerplate.


---

PART XXV — TESTING AND VERIFICATION

111. Testing hierarchy

tests/
├── support/
├── unit/
├── contracts/
├── integration/
├── operation_registry/
├── commands/
├── queries/
├── orchestration/
├── transactions/
├── consistency/
├── calculations/
├── accounting/
├── ledger_integration/
├── assets/
├── liabilities/
├── receivables/
├── payables/
├── payroll/
├── treasury/
├── actuarial/
├── taxation/
├── budgeting/
├── costing/
├── procurement/
├── sales/
├── inventory/
├── transport/
├── manufacturing/
├── documents/
├── workflows/
├── automation/
├── period_end/
├── continuous_reporting/
├── security/
├── identity/
├── tenancy/
├── books/
├── entitlements/
├── concurrency/
├── idempotency/
├── events/
├── reconciliation/
├── recovery/
├── offline/
├── distributed/
├── federation/
├── migration/
├── privacy/
├── compatibility/
├── property_based/
├── fuzzing/
├── fault_injection/
├── security_adversarial/
├── end_to_end/
└── scale/

112. Critical end-to-end acceptance scenarios

Scenario	Required outcome

Duplicate transaction	One financial effect
Same operation identity with different inputs	Conflict
Worker crashes after commitment	Original commitment recovered
Depreciation and closing run simultaneously	Correct prerequisite ordering
Concurrent depreciation runs	No duplicate charge
Concurrent rule installation	No duplicate default rules
User modifies automation rule	User changes preserved
Empty asset register	Valid no-work result
Malformed asset response	Explicit failure
Revoked Book authority	Protected operation refused
Cross-Book document	Scope and authority verified
Invoice awaiting approval	No unauthorised issuance
Unconfirmed external payment	Not reported as confirmed
OCR extraction error	No unauthorised posting
Report before month-end	Committed information available
Concurrent stock issues	Authoritative inventory constraints preserved
Transport remittance discrepancy	Explicit unresolved discrepancy
Migration includes historical balances	No duplicate financial effects
Offline authority exceeded	Refused or deferred
External provider unavailable	Recoverable operation
New document type	No fundamental redesign
New Book type	No fundamental redesign
New calculator	Catalogue and execution remain consistent
Organisation-specific overload	Unrelated workloads isolated where supported


113. Fault injection

tests/fault_injection/
├── crash_before_commit.rs
├── crash_during_commit.rs
├── crash_after_commit.rs
├── commitment_response_lost.rs
├── event_publication_failure.rs
├── document_creation_failure.rs
├── document_delivery_failure.rs
├── partial_batch_failure.rs
├── concurrent_period_close.rs
├── duplicate_automation_occurrence.rs
├── expired_authority.rs
├── revoked_authority.rs
├── database_unavailable.rs
├── runtime_unavailable.rs
├── network_partition.rs
├── external_provider_failure.rs
├── offline_reconnection.rs
├── checkpoint_recovery.rs
└── compensation_failure.rs

114. Benchmarks

benches/
├── operation_dispatch.rs
├── command_execution.rs
├── query_execution.rs
├── calculation_delegation.rs
├── operation_context.rs
├── orchestration_overhead.rs
├── transaction_coordination.rs
├── concurrent_operations.rs
├── batch_processing.rs
├── document_processing.rs
├── automation_execution.rs
├── period_end_processing.rs
├── reporting_coordination.rs
├── recovery_processing.rs
└── resource_consumption.rs

Benchmarks shall measure throughput, latency, memory consumption, resource utilisation, recovery time, concurrency behaviour and orchestration overhead.

No performance figures shall be claimed without reproducible measurements.

115. Fixtures

fixtures/
├── commands/
├── queries/
├── operation_descriptors/
├── calculation_vectors/
├── accounting_operations/
├── ledger_receipts/
├── asset_operations/
├── payroll_operations/
├── actuarial_models/
├── sales_documents/
├── procurement_documents/
├── inventory_documents/
├── transport_documents/
├── manufacturing_documents/
├── book_configurations/
├── automation_rules/
├── authority_evidence/
├── operation_checkpoints/
├── interrupted_operations/
├── offline_operations/
├── distributed_operations/
├── migration_datasets/
└── conformance_vectors/

116. Examples

examples/
├── record_transaction.rs
├── issue_invoice.rs
├── process_purchase.rs
├── receive_inventory.rs
├── complete_transport_service.rs
├── acquire_asset.rs
├── execute_depreciation.rs
├── prepare_payroll.rs
├── request_financial_statement.rs
├── import_document.rs
├── execute_offline_operation.rs
├── recover_interrupted_operation.rs
└── delegate_calculation.rs

Examples must exercise actual supported contracts rather than demonstrate invented APIs.


---

PART XXVI — OPERATIONAL DOCUMENTATION

117. Operations manuals

docs/operations/
├── application-configuration.md
├── operation-registration.md
├── calculation-registration.md
├── command-processing.md
├── query-processing.md
├── automation-management.md
├── period-end-operations.md
├── continuous-reporting.md
├── transaction-recovery.md
├── partial-operation-recovery.md
├── uncertain-commitment-resolution.md
├── document-processing.md
├── migration-operations.md
├── offline-operations.md
├── distributed-operations.md
├── federation-operations.md
├── resource-management.md
├── performance-monitoring.md
└── troubleshooting.md

118. Evidence documentation

docs/evidence/
├── repository-baseline.md
├── architectural-decisions.md
├── dependency-inventory.md
├── consumer-inventory.md
├── capability-inventory.md
├── operation-inventory.md
├── contract-reconciliation.md
├── financial-integrity/
├── security/
├── concurrency/
├── recovery/
├── integration/
├── migration/
├── benchmarks/
└── readiness/


---

PART XXVII — IMPLEMENTATION ROADMAP

119. Ordered implementation

Phase	Required work

1	Complete repository discovery
2	Reconcile existing architectural decisions
3	Establish master Application design
4	Audit existing consumers
5	Preserve existing calculation interfaces
6	Establish operation contracts
7	Establish structured errors
8	Establish verified execution context
9	Establish operation registry
10	Establish commands and queries
11	Establish transaction coordination
12	Reconcile Ledger Core integration
13	Reconcile Accounting integration
14	Establish idempotency binding
15	Correct Automation Hands weaknesses
16	Correct default rule installation
17	Establish period-end dependencies
18	Establish durable operation recovery
19	Establish event coordination
20	Establish end-to-end transaction recording
21	Establish continuous reporting
22	Establish procurement and sales operations
23	Establish universal document orchestration
24	Establish Books and Tenancy integration
25	Establish remaining financial operations
26	Establish inventory and transport bindings
27	Establish actuarial coordination
28	Establish Intelligence and Multimodal integration
29	Establish resource-aware processing
30	Establish offline operations
31	Establish distributed operations
32	Establish federation
33	Establish migration operations
34	Complete per-file design documentation
35	Complete security verification
36	Complete fault-injection verification
37	Complete cross-component conformance
38	Complete D4 assessment
39	Implement and verify approved specifications
40	Complete production-readiness gates



---

PART XXVIII — READINESS

120. D4 design assessment

Application D4 review

/

%

Manual review tracker, not a certified repository readiness score.

121. Production-readiness requirements

Production approval shall require successful compilation, passing tests, financial integrity, verified security enforcement, concurrency correctness, durable recovery, cross-component conformance, measured scalability and successful end-to-end operations.

D4 design readiness does not establish production readiness.

122. Repository verification status

Item	Status

Actual repository accessed again	Verified
Inspection commit	Pinned
Application directory inventory	Complete
Application Cargo manifest	Reread
Application src/lib.rs	Reread
Application src/realtime.rs	Reread
Automation Hands manifest	Reread
Automation Hands implementation	Previously inspected at same commit
Existing standalone design document	Absent from inspected directory
Expanded master design	Provided above
Previously discussed document families	Incorporated
Complete ADR reconciliation	Outstanding
Open PR and branch reconciliation	Outstanding
Complete consumer audit	Outstanding
Unpublished component contracts	Not independently verified
Individual supporting documents	Specified, not separately authored
Repository modifications	None
Compilation and test execution	Not performed
D4 certification	Outstanding


The proposed directory hierarchy and future integrations are architectural recommendations, not claims that these files already exist. Full repository governance discovery and reconciliation remain necessary before freezing this design.


---

PART XXIX — ULTIMATE APPLICATION ARCHITECTURE

123. Universal Vimbai Application

VIMBAI APPLICATION

Universal application orchestration

124. Final architectural principle

Component	Fundamental purpose

Gateway	Receive and dispatch requests
Application	Coordinate complete business operations
Domains	Establish business meaning
Common	Establish shared primitives
Calculations	Establish mathematical results
Accounting	Establish financial treatment
Ledger Core	Establish authoritative financial truth
Ledger Services	Expose ledger-derived information
Security	Establish execution authority
Runtime	Coordinate execution resources
Database	Establish durable persistence
Documents	Preserve documentary information
Intelligence	Establish analysis and recommendations
Events	Communicate authoritative outcomes


Application shall make every independent Vimbai capability work together as one coherent system, without becoming a second implementation of any of them.

Whether a user enters a single household expense, imports thousands of handwritten records, processes a company's payroll, operates a transport fleet or requests consolidated financial statements for an international organisation, Application shall coordinate the complete authorised operation from initiation to independently verifiable completion.

That is the fundamental responsibility of crates/application/.

---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns business orchestration and owner outcome.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Observed pinned source `rust/crates/application/Cargo.toml:5` (`description = "The calculation surface a client calls: each figure handed to the calculator that already owns it"`): The application manifest describes its role as a calculation-facing surface delegating to registered calculator owners.

Revision 51 source observation at 2187ba166dcc (blob 4ffff2f66e543cc3b6532d9c9d06080893b6f725): Application separates orchestration from transport boundaries.
Proposed readiness behavior: Persist operation and owner receipts separately, and never let proxy status decide business state.

Reconciliation rule: Preserve owner identity and input schema reference in an application result envelope; a route response is not a proof of independent financial operation.

# Integration

```text
authenticated scoped requests and runtime capability evidence
   ↓
business orchestration and owner outcome
   ↓
authorized application and effect owners
```

# Scalability

No semantic limit is imposed on eligible routes, scoped requests or supported versions. Enforce scoped resource budgets.

# Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

# Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

# Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

# Testing

File-specific proposed acceptance (NotRun): Mock calculation surface request with known owner metadata but no observed owner result; display request and unresolved result rather than fabricated calculation.

Proposed acceptance IDs GW04, GW09, GW11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## How the two halves fit together

Added on 2026-12-26. The first half of this design is the directory plan in sections 1 to 124. The second half is the file pages, which did not exist until
now. This section says how to use them together, and settles the places where the plan names two files for one job.

### Where each file is specified

One page covers one folder. It lists every file in the folder, the rules that apply to them, the errors and the tests. `AGENTS.md` section 16 allows this when
files form one piece of work. A `mod.rs` that is not listed only declares its files.

| Page | Folder | Files to build |
| --- | --- | --- |
| [Foundation](src/foundation/mod.rs.md) | `src/foundation` | 15 |
| [Application context](src/context/mod.rs.md) | `src/context` | 24 |
| [Contracts and ports](src/contracts/mod.rs.md) | `src/contracts` | 19 |
| [Operation registry](src/registry/mod.rs.md) | `src/registry` | 16 |
| [Commands](src/commands/mod.rs.md) | `src/commands` | 7 |
| [Queries](src/queries/mod.rs.md) | `src/queries` | 15 |
| [Use cases](src/use_cases/mod.rs.md) | `src/use_cases` | 14 |
| [Orchestration](src/orchestration/mod.rs.md) | `src/orchestration` | 18 |
| [Coordination](src/coordination/mod.rs.md) | `src/coordination` | 12 |
| [Transactions](src/transactions/mod.rs.md) | `src/transactions` | 17 |
| [Consistency](src/consistency/mod.rs.md) | `src/consistency` | 11 |
| [Execution](src/execution/mod.rs.md) | `src/execution` | 16 |
| [Operations](src/operations/mod.rs.md) | `src/operations` | 8 |
| [Operation lifecycle](src/lifecycle/mod.rs.md) | `src/lifecycle` | 11 |
| [Calculations](src/calculations/mod.rs.md) | `src/calculations` | 26 |
| [Financial use cases](src/financial/mod.rs.md) | `src/financial` | entry point only |
| [Recording a transaction](src/financial/transaction_recording/mod.rs.md) | `src/financial/transaction_recording` | 12 |
| [Accounting](src/financial/accounting/mod.rs.md) | `src/financial/accounting` | 13 |
| [Ledger](src/financial/ledger/mod.rs.md) | `src/financial/ledger` | 10 |
| [Assets](src/financial/assets/mod.rs.md) | `src/financial/assets` | 13 |
| [Liabilities](src/financial/liabilities/mod.rs.md) | `src/financial/liabilities` | 8 |
| [Equity](src/financial/equity/mod.rs.md) | `src/financial/equity` | 6 |
| [Ownership](src/financial/ownership/mod.rs.md) | `src/financial/ownership` | 5 |
| [Finance](src/financial/finance/mod.rs.md) | `src/financial/finance` | 6 |
| [Receivables](src/financial/receivables/mod.rs.md) | `src/financial/receivables` | 7 |
| [Payables](src/financial/payables/mod.rs.md) | `src/financial/payables` | 8 |
| [Invoicing](src/financial/invoicing/mod.rs.md) | `src/financial/invoicing` | 10 |
| [Banking](src/financial/banking/mod.rs.md) | `src/financial/banking` | 9 |
| [Payments](src/financial/payments/mod.rs.md) | `src/financial/payments` | 9 |
| [Treasury](src/financial/treasury/mod.rs.md) | `src/financial/treasury` | 9 |
| [Investments](src/financial/investment/mod.rs.md) | `src/financial/investment` | 9 |
| [Taxation](src/financial/taxation/mod.rs.md) | `src/financial/taxation` | 11 |
| [Payroll](src/financial/payroll/mod.rs.md) | `src/financial/payroll` | 16 |
| [Costing](src/financial/costing/mod.rs.md) | `src/financial/costing` | 10 |
| [Budgeting](src/financial/budgeting/mod.rs.md) | `src/financial/budgeting` | 9 |
| [Insurance](src/financial/insurance/mod.rs.md) | `src/financial/insurance` | 8 |
| [Pensions](src/financial/pensions/mod.rs.md) | `src/financial/pensions` | 7 |
| [Actuarial work](src/financial/actuarial/mod.rs.md) | `src/financial/actuarial` | 15 |
| [Risk](src/financial/risk/mod.rs.md) | `src/financial/risk` | 7 |
| [Consolidation](src/financial/consolidation/mod.rs.md) | `src/financial/consolidation` | 9 |
| [Period end](src/financial/period_end/mod.rs.md) | `src/financial/period_end` | 24 |
| [Reporting](src/financial/reporting/mod.rs.md) | `src/financial/reporting` | 24 |
| [Commercial use cases](src/commercial/mod.rs.md) | `src/commercial` | entry point only |
| [Sales](src/commercial/sales/mod.rs.md) | `src/commercial/sales` | 8 |
| [Procurement](src/commercial/procurement/mod.rs.md) | `src/commercial/procurement` | 19 |
| [Catalogue](src/commercial/catalogue/mod.rs.md) | `src/commercial/catalogue` | 7 |
| [Inventory](src/commercial/inventory/mod.rs.md) | `src/commercial/inventory` | 27 |
| [Manufacturing](src/commercial/manufacturing/mod.rs.md) | `src/commercial/manufacturing` | 14 |
| [Transport](src/commercial/transport/mod.rs.md) | `src/commercial/transport` | 23 |
| [Logistics](src/commercial/logistics/mod.rs.md) | `src/commercial/logistics` | 8 |
| [Contracts](src/commercial/contracts/mod.rs.md) | `src/commercial/contracts` | 9 |
| [Projects](src/commercial/projects/mod.rs.md) | `src/commercial/projects` | 8 |
| [Services](src/commercial/services/mod.rs.md) | `src/commercial/services` | 5 |
| [Property](src/commercial/property/mod.rs.md) | `src/commercial/property` | 6 |
| [Environment](src/commercial/environmental/mod.rs.md) | `src/commercial/environmental` | 7 |
| [Organisational use cases](src/organisational/mod.rs.md) | `src/organisational` | 29 |
| [Documents](src/documents/mod.rs.md) | `src/documents` | 46 |
| [Books](src/books/mod.rs.md) | `src/books` | 20 |
| [Identity](src/identity/mod.rs.md) | `src/identity` | 8 |
| [Tenancy](src/tenancy/mod.rs.md) | `src/tenancy` | 7 |
| [Entitlements](src/entitlements/mod.rs.md) | `src/entitlements` | 6 |
| [Workflows](src/workflows/mod.rs.md) | `src/workflows` | 10 |
| [Automation](src/automation/mod.rs.md) | `src/automation` | 11 |
| [Intelligence](src/intelligence/mod.rs.md) | `src/intelligence` | 10 |
| [Security](src/security/mod.rs.md) | `src/security` | 19 |
| [Concurrency](src/concurrency/mod.rs.md) | `src/concurrency` | 11 |
| [Doing things once](src/idempotency/mod.rs.md) | `src/idempotency` | 9 |
| [Events](src/events/mod.rs.md) | `src/events` | 8 |
| [Reconciliation](src/reconciliation/mod.rs.md) | `src/reconciliation` | 16 |
| [Recovery](src/recovery/mod.rs.md) | `src/recovery` | 16 |
| [Offline](src/offline/mod.rs.md) | `src/offline` | 15 |
| [Distributed work](src/distributed/mod.rs.md) | `src/distributed` | 14 |
| [Federation](src/federation/mod.rs.md) | `src/federation` | 13 |
| [Outside services](src/integrations/mod.rs.md) | `src/integrations` | 12 |
| [Moving to Vimbai](src/migration/mod.rs.md) | `src/migration` | 22 |
| [Privacy](src/privacy/mod.rs.md) | `src/privacy` | 7 |
| [Observability](src/observability/mod.rs.md) | `src/observability` | 7 |
| [Resources](src/resources/mod.rs.md) | `src/resources` | 8 |
| [Compatibility](src/compatibility/mod.rs.md) | `src/compatibility` | 6 |
| [Verification](src/verification/mod.rs.md) | `src/verification` | 5 |
| [Errors and results](src/error.rs.md) | `src/error.rs` | 2 |
| [Fault injection tests](tests/fault_injection/README.md) | `tests/fault_injection` | 19 |
| [Benchmarks](benches/README.md) | `benches` | 15 |
| [Examples](examples/README.md) | `examples` | 13 |

Read [Use cases](src/use_cases/mod.rs.md) first. It defines the four recurring kinds of file, `_binding`, `_observation`, `_coordination` and `_completion`.

### Decisions made while writing the pages

- **One plan, one executor, one outcome.** The plan above names a plan type in five folders and an outcome type in five. `orchestration` owns the plan and runs it;
  `operations/operation_outcome.rs` owns the outcome.
- **One road to the ledger.** Only `financial/ledger/posting_coordination.rs` submits a posting.
- **One lookup after a lost answer.** `idempotency/commitment_lookup.rs`. Recovery, transactions and offline work all use it.
- **Not yet built is an answer.** Many owners have a design and no code. Their use cases are listed as unavailable with that reason. They never pretend to work.
- **Section 74 is right, and it matters more than it says.** The two monthly rules closed months whose depreciation never reached the ledger. The running code was corrected on 2026-12-26. See
  [Period end](src/financial/period_end/mod.rs.md) and [Assets](src/financial/assets/mod.rs.md).

### 41 files not to build

Section 7 asks for overlapping modules to be consolidated. In each row the second file does the whole job of the first. Nothing is dropped.

| Named in this design | Built as |
| --- | --- |
| `context/evidence/identity_evidence.rs` | `identity/identity_evidence.rs` |
| `commands/command_authorization.rs` | `security/enforcement/command_enforcement.rs` |
| `commands/command_outcome.rs` | `operations/operation_outcome.rs` |
| `commands/command_receipt.rs` | `operations/operation_receipt.rs` |
| `commands/command_recovery.rs` | `recovery/recovery_plan.rs` |
| `queries/query_authorization.rs` | `security/enforcement/query_enforcement.rs` |
| `use_cases/use_case_context.rs` | `context/operation_context.rs` |
| `use_cases/use_case_execution.rs` | `orchestration/orchestrator.rs` |
| `use_cases/use_case_outcome.rs` | `operations/operation_outcome.rs` |
| `orchestration/planning/dependency_resolution.rs` | `coordination/dependency_graph.rs` |
| `orchestration/execution/completion_verification.rs` | `coordination/verification/completion_verification.rs` |
| `coordination/sequencing/dependency_order.rs` | `coordination/dependency_graph.rs` |
| `transactions/multi_step/operation_plan.rs` | `orchestration/orchestration_plan.rs` |
| `transactions/multi_step/compensation_binding.rs` | `coordination/compensation/compensation_binding.rs` |
| `transactions/uncertainty/recovery_binding.rs` | `recovery/interruption/uncertain_operation.rs` |
| `execution/execution_plan.rs` | `orchestration/planning/execution_plan.rs` |
| `financial/transaction_recording/posting_coordination.rs` | `financial/ledger/posting_coordination.rs` |
| `financial/transaction_recording/commitment_receipt.rs` | `transactions/financial/financial_receipt.rs` |
| `commercial/sales/receivable_coordination.rs` | `financial/invoicing/receivable_binding.rs` |
| `commercial/sales/receipt_observation.rs` | `financial/payments/payment_observation.rs` |
| `commercial/sales/receipt_allocation.rs` | `financial/receivables/receivable_allocation.rs` |
| `commercial/sales/credit_note_coordination.rs` | `financial/invoicing/credit_note_coordination.rs` |
| `commercial/sales/refund_observation.rs` | `financial/payments/refund_observation.rs` |
| `commercial/procurement/settlement/payable_reconciliation.rs` | `financial/payables/payable_reconciliation.rs` |
| `documents/financial_effect/posting_coordination.rs` | `financial/ledger/posting_coordination.rs` |
| `books/book_operation_context.rs` | `context/scope/book_scope.rs` |
| `tenancy/organisation_context.rs` | `context/scope/organisation_scope.rs` |
| `tenancy/book_context.rs` | `context/scope/book_scope.rs` |
| `automation/action_outcome.rs` | `operations/operation_outcome.rs` |
| `concurrency/coordination/dependency_barrier.rs` | `coordination/sequencing/completion_barrier.rs` |
| `events/correlation_binding.rs` | `context/correlation_context.rs` |
| `observability/correlation_binding.rs` | `context/correlation_context.rs` |
| `resources/batch_partitioning.rs` | `execution/batch/batch_partition.rs` |
| `resources/cancellation_binding.rs` | `execution/runtime_binding/cancellation_binding.rs` |
| `compatibility/legacy_realtime.rs` | `calculations/compatibility/realtime_facade.rs` |
| `compatibility/legacy_json.rs` | `calculations/compatibility/legacy_json.rs` |
| `compatibility/operation_alias.rs` | `registry/compatibility/operation_alias.rs` |
| `verification/commitment_verification.rs` | `transactions/financial/commitment_verification.rs` |
| `verification/dependency_verification.rs` | `coordination/verification/dependency_verification.rs` |
| `verification/consistency_verification.rs` | `consistency/consistency_verification.rs` |
| `verification/recovery_verification.rs` | `recovery/verification/recovery_verification.rs` |

### Section 72 and the Automation Hands design

Section 72 is an early sketch. [AUTOMATION-HANDS-DESIGN.md](automation-hands/AUTOMATION-HANDS-DESIGN.md) is newer and more detailed, and every file it names has a page, so
it decides the layout of that crate. Each file in the sketch that has no page of its own is found here:

| Section 72 | In the Automation Hands design |
| --- | --- |
| `context.rs` | `context/` |
| `registry.rs` | `registry/` |
| `handler.rs` | `handlers/` |
| `outcome.rs` | `outcomes/` |
| `actions/accounting/close_period.rs` | `actions/accounting/period_end/close_period.rs` |
| `actions/accounting/recurring_prepayment.rs` | `actions/accounting/release_prepayment.rs` |
| `actions/assets/post_depreciation.rs` | `actions/assets/depreciation/post_depreciation.rs` |
| `actions/assets/post_amortisation.rs` | `actions/assets/amortisation/post_amortisation.rs` |
| `actions/invoicing/recurring_invoice.rs` | `actions/invoicing/prepare_recurring_invoice.rs` |
| `actions/payroll/prepare_payroll.rs` | `actions/payroll/preparation/prepare_payroll.rs` |
| `actions/reporting/prepare_report.rs` | `actions/reporting/` |
| `actions/taxation/prepare_return.rs` | `actions/taxation/prepare_tax_return.rs` |
| `actions/reconciliation/` | `actions/accounting/reconcile_accounts.rs` |
| `defaults/template_binding.rs` | `defaults/templates/` |
| `defaults/installation.rs` | `defaults/installation/` |
| `defaults/installation_identity.rs` | `defaults/installation/installation_identity.rs` |
| `defaults/revision_migration.rs` | `defaults/migration/revision_migration.rs` |
| `authority/delegated_authority.rs` | `authority/delegation/` |
| `authority/action_authorization.rs` | `authority/action_authority.rs` |
| `recovery/occurrence_recovery.rs` | `recovery/interrupted/` |
| `recovery/outcome_reconciliation.rs` | `recovery/resolution/` |

Reconciling invoices and tax has its own file beside each subject: `actions/invoicing/reconcile_invoices.rs` and `actions/taxation/reconcile_taxation.rs`.

### Build order

Section 119 holds. In terms of the pages: errors, foundation, context, contracts, operations, lifecycle and registry first; then idempotency, transactions, orchestration,
coordination and recovery; then the ledger folder, recording a transaction, and period end. Everything else depends on those.

### Still open

- The type and function names on the pages are provisional.
- Which existing routes in `apps/api-server/src/records.rs` move to which use case has not been listed. List it before phase 4, the audit of consumers.
- The documents named in sections 98 to 118 that are not Rust files have not been written. Write one only when it adds something the pages do not say.
- No test named here or on the pages has been run.
