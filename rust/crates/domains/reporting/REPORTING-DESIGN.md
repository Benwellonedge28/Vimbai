**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI REPORTING

### Comprehensive domain architecture and engineering design specification

| Specification            | Definition                                                                                         |
| ------------------------ | -------------------------------------------------------------------------------------------------- |
| Target directory         | rust/crates/domains/reporting/                                                                     |
| Existing package         | vimbai_service_reporting                                                                           |
| Target design document   | REPORTING-DESIGN.md                                                                                |
| Target readiness         | D4 — implementation readiness                                                                      |
| Implementation language  | Safe Rust                                                                                          |
| Architecture             | Offline-first, sovereign, distributed, federated and resilient                                     |
| Primary responsibility   | Report definition, composition, generation orchestration, dashboards, publication and distribution |
| Financial authority      | Ledger Core                                                                                        |
| Accounting authority     | Accounting                                                                                         |
| Mathematical authority   | Calculations                                                                                       |
| Document rendering       | Documents                                                                                          |
| Execution infrastructure | Runtime                                                                                            |
| Reporting availability   | Continuous, on-demand, scheduled and event-driven                                                  |
| Intended scale           | Individual offline devices through global institutions                                             |

### PART I — ACTUAL REPOSITORY VERIFICATION

### 1\. Existing repository structure

I accessed the actual Vimbai repository using the Repository Manager.

Verified commit:

`c65aa870311647b3a755494224898b54a9c720a0`

[View the verified Reporting crate](https://github.com/Benwellonedge28/Vimbai/tree/c65aa870311647b3a755494224898b54a9c720a0/rust/crates/domains/reporting)

The existing structure is:

```text
rust/crates/domains/reporting/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── automation.rs
    ├── dashboards.rs
    ├── distribution.rs
    └── reports.rs
```

Existing Rust source

### 61,438 bytes

automation.rs

22,441 bytes

distribution.rs

19,356 bytes

dashboards.rs

10,917 bytes

reports.rs

7,116 bytes

lib.rs

1,608 bytes

### 2\. Existing package manifest

The actual `Cargo.toml` declares:

```toml
[package]
name = "vimbai_service_reporting"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Reporting services: the reports a Book generates and schedules, and the dashboards those figures are laid out on."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package name and workspace conventions shall be preserved.

### 3\. Existing functionality

| Existing file   | Current responsibility                                                     |
| --------------- | -------------------------------------------------------------------------- |
| reports.rs      | Report generation and scheduling response shapes                           |
| automation.rs   | Persistent templates, schedules and generated report records               |
| distribution.rs | Distribution lists, subscriptions and distribution logs                    |
| dashboards.rs   | Executive, financial, operational, compliance and custom dashboard layouts |
| lib.rs          | Public exports and architectural documentation                             |

### 4\. Actual implementation status

The existing crate documentation explicitly acknowledges that several services are placeholders.

This is not merely a proposed improvement. The source code confirms that Reporting currently does not perform genuine end-to-end report generation.

| Capability                   | Existing implementation                |
| ---------------------------- | -------------------------------------- |
| Report generation            | Placeholder response                   |
| Financial data retrieval     | Not implemented in reports.rs          |
| Document generation          | Not implemented                        |
| Report file URL              | Placeholder                            |
| Dashboard financial figures  | Fixed zero values                      |
| Dashboard trends             | Some hardcoded directions              |
| Dashboard period filtering   | Not applied                            |
| Report templates             | Persisted                              |
| Report schedules             | Persisted                              |
| Actual scheduled execution   | Not established by this crate          |
| Report distribution lists    | Persisted                              |
| Distribution logs            | Persisted                              |
| Actual delivery confirmation | Not established                        |
| Safe Rust                    | Enforced                               |
| Book-scoped records          | Present in automation and distribution |

### 5\. Critical existing defects

| Verified behaviour                                                 | Required correction                                         |
| ------------------------------------------------------------------ | ----------------------------------------------------------- |
| Report URLs point to reports.example.com                           | Return actual authorised artifact references                |
| Report status says generated without generating a report           | Require successful generation evidence                      |
| Recipients are described as notified without notification evidence | Require delivery receipts                                   |
| Report IDs derive from timestamps truncated to minutes             | Use collision-resistant operation identities                |
| Schedule creation returns active without scheduling execution      | Bind to durable scheduler registration                      |
| Dashboard values are hardcoded to zero                             | Retrieve authoritative financial and operational data       |
| Revenue trend is hardcoded upward                                  | Calculate actual trend                                      |
| Net income trend is hardcoded downward                             | Calculate actual trend                                      |
| Unknown dashboard types fall back to executive                     | Explicit definition resolution                              |
| Dashboard periods are echoed but not applied                       | Enforce actual temporal query scope                         |
| Custom dashboard data is accepted from callers                     | Separate presentation configuration from authoritative data |
| Report templates support only four fixed types                     | Extensible report definition registry                       |
| Automation copies section names rather than report results         | Execute validated report definitions                        |
| A missing template produces empty report sections                  | Explicit missing-dependency failure                         |
| Reports with recipients are automatically marked delivered         | Require actual delivery evidence                            |
| Distribution logs are automatically marked sent                    | Require transport acceptance evidence                       |
| Only the first distribution channel is selected                    | Apply explicit channel routing policies                     |
| Missing status can default to active or sent                       | Explicit unknown or invalid state                           |
| Schedule runs update separate records                              | Atomic or recoverable coordination                          |
| Lists are limited to 500 records before filtering                  | Complete indexed retrieval and cursor pagination            |
| Frequencies are restricted to four fixed values                    | Versioned, extensible scheduling policies                   |
| Caller-supplied timestamps are weakly validated                    | Authoritative clock and validated temporal contracts        |

Reporting is one of the crates that requires substantial functional implementation, not merely structural expansion.

The existing services should be strengthened in place, preserving compatible interfaces where doing so does not perpetuate incorrect financial information.

### 6\. Verified neighbouring crates

I also verified the directory inventories of Accounting, Reporting Calculations, Analytics and Ledger Core at the same commit.

### Reporting Calculations

```text
rust/crates/calculations/reporting/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── analysis.rs
    ├── annual.rs
    ├── documents.rs
    ├── esg.rs
    ├── financial.rs
    ├── management.rs
    ├── project_accounting.rs
    ├── regulatory.rs
    └── xbrl.rs
```

This is particularly important. Vimbai already has a dedicated reporting calculations crate.

The proposed `domains/reporting/` architecture must not reproduce these mathematical implementations.

### Accounting

The existing Accounting crate contains, among other files:

```text
rust/crates/domains/accounting/
├── ACCOUNTING-DESIGN.md
├── Cargo.toml
└── src/
    ├── balance_sheet.rs
    ├── cash_flow.rs
    ├── cash_flow_schedule.rs
    ├── ifrs_reports.rs
    ├── aged_payables.rs
    ├── aged_receivables.rs
    ├── fund_accounting.rs
    ├── company_accounting.rs
    ├── facts.rs
    ├── measures.rs
    ├── standards.rs
    └── periods.rs
```

Accounting must retain responsibility for accounting recognition, classification, measurement and authoritative financial statement figures.

### Analytics

```text
rust/crates/domains/analytics/
├── ANALYTICS-DESIGN.md
├── Cargo.toml
└── src/
    ├── lib.rs
    └── benchmarking.rs
```

### Ledger Core

```text
rust/crates/kernel/ledger-core/
├── LEDGER-DESIGN.md
├── Cargo.toml
├── Cargo.lock
└── src/
    ├── lib.rs
    ├── analytics.rs
    ├── double_entry.rs
    ├── hash_chain.rs
    └── reversal.rs
```

The previously discussed `rust/crates/documents/` directory was not found at this commit. Its integration is therefore treated as a proposed architectural boundary, not an existing verified dependency.

### PART II — FUNDAMENTAL PURPOSE

### 7\. Universal reporting infrastructure

Vimbai Reporting shall become a universal, continuously available reporting system capable of transforming authoritative financial and operational information into meaningful, independently verifiable reports.

Reporting shall support every applicable Book type, organisation, jurisdiction, accounting framework, language, currency and deployment environment.

It shall support:

* Financial statements and disclosures.

* Management and executive reporting.

* Personal and household reporting.

* Community and membership reporting.

* Commercial and operational reporting.

* Government and public-sector reporting.

* Regulatory and statutory reporting.

* Sustainability and ESG reporting.

* Interactive dashboards.

* Custom and multidimensional reports.

* Historical and comparative reporting.

* Continuous and real-time reporting.

* Automated report generation.

* Secure report publication and distribution.

* Independently verifiable reporting evidence.

Users shall not need to wait for the end of a financial period to obtain meaningful financial reports.

### 8\. Continuous reporting principle

As previously established for Vimbai Accounting, a user must be able to obtain financial statements and reports at any supported minute, hour, day, month or year without waiting for traditional period-closing procedures.

Authorised transaction

Financial or operational event

Ledger Core

Authoritative committed financial transaction

Accounting and domain services

Recognition, measurement and authoritative facts

Reporting Calculations

Derived measures and reporting calculations

### Vimbai Reporting

Snapshot selection · Composition · Validation · Publication

Statements

Dashboards

Reports

Documents

Live views

Distribution

Continuous reporting does not eliminate statutory closing, approval or certification requirements. It eliminates the technical dependency on closing periods merely to view available financial information.

### PART III — NON-DUPLICATION ARCHITECTURE

### 9\. Authoritative responsibility boundaries

| Component              | Authoritative responsibility                                          |
| ---------------------- | --------------------------------------------------------------------- |
| Reporting              | Report definitions, composition, generation lifecycle and publication |
| Ledger Core            | Committed financial transactions and financial integrity              |
| Ledger Services        | Ledger access and control-account services                            |
| Accounting             | Recognition, classification, measurement and statement figures        |
| Reporting Calculations | Reusable reporting mathematics                                        |
| Analytics              | Analytical models and benchmarking                                    |
| Budgeting              | Budgets and budgetary control                                         |
| Costing                | Cost measurement and allocation                                       |
| Receivables            | Debtor obligations and receivable facts                               |
| Payables               | Creditor obligations and payable facts                                |
| Treasury               | Cash and liquidity management                                         |
| Finance                | Financial planning and decisions                                      |
| Investment             | Investment portfolios and instruments                                 |
| Risk                   | Risk assessments and models                                           |
| Insurance              | Insurance contracts and claims                                        |
| Compliance             | Regulatory obligations and compliance assessments                     |
| Audit                  | Independent assurance and audit conclusions                           |
| Taxation               | Tax calculations and obligations                                      |
| Documents              | Document rendering and artifact formats                               |
| Data                   | Data management and transformation infrastructure                     |
| Intelligence           | Cross-domain reasoning and recommendations                            |
| Identity               | Economic participant identities                                       |
| Books                  | Book lifecycle and capabilities                                       |
| Security               | Security policy and decisions                                         |
| Access Control         | RBAC and ABAC authorisation                                           |
| Monetization           | Commercial feature entitlements                                       |
| Runtime                | Scheduling, execution and resource management                         |
| Database adapters      | Persistence and transaction isolation                                 |
| Synchronisation        | Replication and distributed synchronisation                           |
| Application            | Cross-domain orchestration                                            |

The ownership boundaries beyond the inspected files require reconciliation with their actual implementations and design documents before D4.

### 10\. Reporting must not become another accounting system

Reporting shall not independently implement:

* Double-entry bookkeeping.

* Journal posting.

* Account balance mutation.

* Accounting recognition rules.

* Financial statement measurement engines.

* General-purpose mathematical libraries.

* Tax calculations.

* General-purpose analytics engines.

* Database engines.

* PDF or spreadsheet rendering engines.

* Email or messaging transport infrastructure.

* General-purpose scheduling engines.

* Authentication and authorisation engines.

* Distributed consensus.

* Independent financial ledgers.

Reporting shall normally operate through read-only authoritative financial interfaces.

Its own persistent state concerns report definitions, schedules, snapshots, publication records, dashboards, delivery evidence and reporting-specific workflows.

### PART IV — ROOT DIRECTORY

### 11\. Proposed expanded root

```text
rust/crates/domains/reporting/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── REPORTING-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── definitions/
├── templates/
├── profiles/
├── policies/
├── taxonomies/
├── standards/
├── locales/
├── docs/
│
├── src/
├── tests/
├── benches/
└── examples/
```

All additional directories below are proposed expansions of the verified existing crate.

### PART V — FOUNDATION

### 12\. Foundational reporting types

```text
src/
├── lib.rs
├── error.rs
├── result.rs
│
├── foundation/
│   ├── mod.rs
│   ├── identifiers.rs
│   ├── reporting_context.rs
│   ├── book_context.rs
│   ├── organisation_context.rs
│   ├── jurisdiction_context.rs
│   ├── reporting_scope.rs
│   ├── effective_date.rs
│   ├── observation_time.rs
│   ├── version.rs
│   ├── provenance.rs
│   ├── invariants.rs
│   └── validation.rs
│
├── model/
│   ├── mod.rs
│   ├── report.rs
│   ├── report_definition.rs
│   ├── report_request.rs
│   ├── report_instance.rs
│   ├── report_section.rs
│   ├── report_snapshot.rs
│   ├── report_artifact.rs
│   ├── dashboard.rs
│   ├── widget.rs
│   ├── schedule.rs
│   ├── subscription.rs
│   ├── distribution.rs
│   └── report_status.rs
│
└── contracts/
    ├── mod.rs
    ├── commands.rs
    ├── queries.rs
    ├── repository.rs
    ├── accounting_provider.rs
    ├── ledger_provider.rs
    ├── calculation_provider.rs
    ├── domain_data_provider.rs
    ├── document_provider.rs
    ├── scheduler_provider.rs
    ├── delivery_provider.rs
    ├── policy_provider.rs
    ├── authority_provider.rs
    └── operation_outcome.rs
```

Canonical types shall be defined once. Other modules shall consume these types rather than introduce incompatible representations.

### PART VI — REPORT REGISTRY

### 13\. Extensible report definitions

```text
src/registry/
├── mod.rs
├── report_registry.rs
├── definition_registry.rs
├── report_identifier.rs
├── report_namespace.rs
├── report_classification.rs
├── report_capabilities.rs
│
├── registration/
│   ├── mod.rs
│   ├── definition_registration.rs
│   ├── definition_validation.rs
│   ├── dependency_validation.rs
│   ├── duplicate_definition_guard.rs
│   └── registration_receipt.rs
│
├── discovery/
│   ├── mod.rs
│   ├── report_discovery.rs
│   ├── book_capability_filter.rs
│   ├── jurisdiction_filter.rs
│   ├── entitlement_filter.rs
│   └── authorised_report_catalogue.rs
│
└── lifecycle/
    ├── mod.rs
    ├── definition_activation.rs
    ├── definition_revision.rs
    ├── definition_deprecation.rs
    ├── definition_retirement.rs
    └── definition_history.rs
```

Adding a report shall not require rewriting the reporting engine.

The existing four fixed report types shall become initial registered definitions rather than permanent architectural restrictions.

### PART VII — REPORT DEFINITION LANGUAGE

### 14\. Declarative report composition

```text
src/definitions/
├── mod.rs
├── definition.rs
├── definition_version.rs
├── definition_schema.rs
├── definition_parser.rs
├── definition_validator.rs
│
├── sections/
│   ├── mod.rs
│   ├── section_definition.rs
│   ├── section_reference.rs
│   ├── section_order.rs
│   ├── conditional_section.rs
│   ├── repeating_section.rs
│   └── nested_section.rs
│
├── fields/
│   ├── mod.rs
│   ├── field_definition.rs
│   ├── field_type.rs
│   ├── field_binding.rs
│   ├── field_visibility.rs
│   └── field_format.rs
│
├── expressions/
│   ├── mod.rs
│   ├── expression_definition.rs
│   ├── expression_validation.rs
│   ├── calculation_reference.rs
│   ├── conditional_expression.rs
│   └── evaluation_binding.rs
│
├── dependencies/
│   ├── mod.rs
│   ├── dependency_graph.rs
│   ├── data_dependency.rs
│   ├── calculation_dependency.rs
│   ├── report_dependency.rs
│   └── cycle_detection.rs
│
└── compilation/
    ├── mod.rs
    ├── definition_compiler.rs
    ├── execution_plan.rs
    ├── plan_validation.rs
    ├── capability_resolution.rs
    └── compiled_definition.rs
```

Report definitions shall be declarative and versioned.

They may reference approved calculations but shall not execute arbitrary untrusted code or SQL.

### 15\. Illustrative report definition

```json
{
  "definition_id": "financial.position",
  "version": "1.0.0",
  "name": "Statement of Financial Position",
  "scope": {
    "book": "authorised",
    "organisation": "authorised"
  },
  "temporal_basis": "as_of",
  "sections": [
    {
      "id": "assets",
      "source": "accounting.statement.assets"
    },
    {
      "id": "liabilities",
      "source": "accounting.statement.liabilities"
    },
    {
      "id": "equity",
      "source": "accounting.statement.equity"
    }
  ],
  "validation": [
    "accounting.financial_position.reconciled"
  ],
  "outputs": [
    "interactive",
    "pdf",
    "spreadsheet"
  ]
}
```

These identifiers illustrate proposed contracts; they are not claims about existing repository interfaces.

### PART VIII — DATA SOURCE INTEGRATION

### 16\. Authoritative reporting sources

```text
src/sources/
├── mod.rs
├── source_registry.rs
├── source_definition.rs
├── source_reference.rs
├── source_capabilities.rs
├── source_availability.rs
│
├── financial/
│   ├── mod.rs
│   ├── ledger_binding.rs
│   ├── accounting_binding.rs
│   ├── financial_statement_binding.rs
│   ├── trial_balance_binding.rs
│   ├── account_balance_binding.rs
│   └── journal_reference_binding.rs
│
├── operational/
│   ├── mod.rs
│   ├── inventory_binding.rs
│   ├── receivables_binding.rs
│   ├── payables_binding.rs
│   ├── payroll_binding.rs
│   ├── assets_binding.rs
│   ├── costing_binding.rs
│   └── project_binding.rs
│
├── strategic/
│   ├── mod.rs
│   ├── budgeting_binding.rs
│   ├── finance_binding.rs
│   ├── treasury_binding.rs
│   ├── investment_binding.rs
│   ├── analytics_binding.rs
│   └── risk_binding.rs
│
├── institutional/
│   ├── mod.rs
│   ├── compliance_binding.rs
│   ├── audit_binding.rs
│   ├── taxation_binding.rs
│   ├── governance_binding.rs
│   └── sustainability_binding.rs
│
└── validation/
    ├── mod.rs
    ├── source_authority.rs
    ├── source_scope.rs
    ├── source_freshness.rs
    ├── source_schema_validation.rs
    ├── source_completeness.rs
    └── source_provenance.rs
```

Every source shall declare its authority, supported scope, version, freshness and completeness.

A report shall never treat arbitrary caller-supplied financial figures as authoritative accounting information.

### PART IX — REPORT QUERY PLANNING

### 17\. Reporting-specific query contracts

```text
src/query_planning/
├── mod.rs
├── report_query.rs
├── query_context.rs
├── query_plan.rs
├── query_validation.rs
│
├── selection/
│   ├── mod.rs
│   ├── field_selection.rs
│   ├── measure_selection.rs
│   ├── dimension_selection.rs
│   └── source_selection.rs
│
├── filtering/
│   ├── mod.rs
│   ├── temporal_filter.rs
│   ├── organisation_filter.rs
│   ├── book_filter.rs
│   ├── currency_filter.rs
│   ├── account_filter.rs
│   └── authorised_filter.rs
│
├── planning/
│   ├── mod.rs
│   ├── dependency_resolution.rs
│   ├── source_query_mapping.rs
│   ├── calculation_mapping.rs
│   ├── aggregation_binding.rs
│   └── execution_order.rs
│
└── optimisation/
    ├── mod.rs
    ├── query_deduplication.rs
    ├── projection_selection.rs
    ├── pushdown_binding.rs
    ├── streaming_plan.rs
    └── resource_estimation.rs
```

This subsystem translates report requirements into authorised source requests.

It does not implement a general database query engine.

### PART X — DIMENSIONAL REPORTING

### 18\. Multidimensional report composition

```text
src/dimensions/
├── mod.rs
├── dimension_registry.rs
├── dimension_reference.rs
├── dimension_hierarchy.rs
├── dimension_mapping.rs
│
├── financial/
│   ├── mod.rs
│   ├── account_dimension.rs
│   ├── currency_dimension.rs
│   ├── transaction_dimension.rs
│   └── accounting_standard_dimension.rs
│
├── organisational/
│   ├── mod.rs
│   ├── organisation_dimension.rs
│   ├── department_dimension.rs
│   ├── branch_dimension.rs
│   ├── cost_centre_dimension.rs
│   ├── profit_centre_dimension.rs
│   └── business_unit_dimension.rs
│
├── operational/
│   ├── mod.rs
│   ├── product_dimension.rs
│   ├── service_dimension.rs
│   ├── project_dimension.rs
│   ├── counterparty_dimension.rs
│   └── location_dimension.rs
│
└── composition/
    ├── mod.rs
    ├── grouping.rs
    ├── pivot_definition.rs
    ├── drill_down.rs
    ├── drill_up.rs
    ├── drill_through.rs
    └── cross_dimension_validation.rs
```

Dimension identities and hierarchies remain authoritative in their originating components.

Reporting shall support grouping and presentation without creating competing organisation, account or product registries.

### PART XI — MEASURES AND METRICS

### 19\. Metric composition

```text
src/measures/
├── mod.rs
├── measure_registry.rs
├── measure_definition.rs
├── measure_reference.rs
├── measure_unit.rs
├── measure_provenance.rs
│
├── classifications/
│   ├── mod.rs
│   ├── monetary_measure.rs
│   ├── quantity_measure.rs
│   ├── ratio_measure.rs
│   ├── percentage_measure.rs
│   ├── duration_measure.rs
│   └── qualitative_measure.rs
│
├── evaluation/
│   ├── mod.rs
│   ├── source_measure_binding.rs
│   ├── calculation_binding.rs
│   ├── aggregation_binding.rs
│   ├── comparison_binding.rs
│   └── measure_result.rs
│
└── quality/
    ├── mod.rs
    ├── measure_availability.rs
    ├── measure_completeness.rs
    ├── measure_freshness.rs
    ├── undefined_measure.rs
    └── measure_validation.rs
```

A financial ratio shall be calculated by the authoritative calculation component.

Reporting shall determine where that ratio appears, which period it represents, what it is compared against and how its provenance is disclosed.

### PART XII — TEMPORAL REPORTING

### 20\. Universal time-based reporting

```text
src/temporal/
├── mod.rs
├── temporal_context.rs
├── reporting_period.rs
├── reporting_instant.rs
├── reporting_calendar_binding.rs
├── timezone_binding.rs
│
├── periods/
│   ├── mod.rs
│   ├── instant_period.rs
│   ├── hourly_period.rs
│   ├── daily_period.rs
│   ├── weekly_period.rs
│   ├── monthly_period.rs
│   ├── quarterly_period.rs
│   ├── annual_period.rs
│   ├── fiscal_period.rs
│   ├── rolling_period.rs
│   └── custom_period.rs
│
├── historical/
│   ├── mod.rs
│   ├── effective_time_query.rs
│   ├── recorded_time_query.rs
│   ├── as_of_query.rs
│   ├── as_known_at_query.rs
│   └── historical_snapshot_binding.rs
│
└── comparisons/
    ├── mod.rs
    ├── previous_period.rs
    ├── corresponding_period.rs
    ├── year_to_date.rs
    ├── inception_to_date.rs
    ├── rolling_comparison.rs
    └── custom_comparison.rs
```

### 21\. Reporting time distinctions

| Time concept      | Meaning                                   |
| ----------------- | ----------------------------------------- |
| Effective time    | When an economic event applies            |
| Recorded time     | When it entered authoritative records     |
| Committed time    | When the transaction became durable       |
| Reporting instant | The requested financial observation point |
| Generated time    | When the report was produced              |
| Published time    | When the report became available          |
| Restatement time  | When a revised report was issued          |

A backdated transaction must not silently rewrite a previously published report.

Users shall be able to distinguish the financial position known at an earlier date from a subsequently restated position.

### PART XIII — REPORT SNAPSHOTS

### 22\. Snapshot consistency

```text
src/snapshots/
├── mod.rs
├── snapshot_identity.rs
├── snapshot_request.rs
├── snapshot_manifest.rs
├── snapshot_scope.rs
├── snapshot_version.rs
│
├── acquisition/
│   ├── mod.rs
│   ├── ledger_snapshot_binding.rs
│   ├── accounting_snapshot_binding.rs
│   ├── domain_snapshot_binding.rs
│   ├── consistent_cut.rs
│   └── snapshot_acquisition.rs
│
├── consistency/
│   ├── mod.rs
│   ├── source_version_alignment.rs
│   ├── temporal_alignment.rs
│   ├── currency_alignment.rs
│   ├── completeness_validation.rs
│   └── consistency_evidence.rs
│
└── lifecycle/
    ├── mod.rs
    ├── snapshot_retention.rs
    ├── snapshot_reference.rs
    ├── snapshot_reproduction.rs
    ├── snapshot_expiry.rs
    └── snapshot_verification.rs
```

Reports must not mix financial figures from incompatible transaction snapshots without explicitly identifying that limitation.

For example, assets from 10:00 and liabilities from 10:05 must not be presented as a reconciled statement of financial position at 10:00.

### PART XIV — REPORT GENERATION

### 23\. Expansion of `reports.rs`

```text
src/reports/
├── mod.rs
├── report_request.rs
├── report_identity.rs
├── report_instance.rs
├── report_registry_binding.rs
│
├── generation/
│   ├── mod.rs
│   ├── generation_request.rs
│   ├── generation_context.rs
│   ├── generation_plan.rs
│   ├── generation_execution.rs
│   ├── generation_progress.rs
│   ├── generation_result.rs
│   └── generation_receipt.rs
│
├── composition/
│   ├── mod.rs
│   ├── report_composer.rs
│   ├── section_composer.rs
│   ├── table_composer.rs
│   ├── chart_composer.rs
│   ├── disclosure_composer.rs
│   ├── narrative_composer.rs
│   └── composition_validation.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── requested.rs
│   ├── validated.rs
│   ├── queued.rs
│   ├── processing.rs
│   ├── completed.rs
│   ├── failed.rs
│   ├── cancelled.rs
│   └── superseded.rs
│
└── retrieval/
    ├── mod.rs
    ├── report_lookup.rs
    ├── report_history.rs
    ├── report_revision_lookup.rs
    ├── artifact_reference.rs
    └── authorised_retrieval.rs
```

### 24\. Report generation lifecycle

Requested

Validated report identity and requested scope

Authorised

Permissions, entitlements and disclosure requirements

Snapshot acquired

Authoritative financial and operational evidence

Composed

Sections, measures, comparisons and disclosures

Validated

Completeness, consistency and reconciliation

Generated

Durable report result exists

Published

Approved report available to authorised readers

A report shall only be marked generated when the requested report result has actually been produced.

Publication and delivery shall have separate state transitions.

### PART XV — FINANCIAL REPORTING

### 25\. Financial statement composition

```text
src/financial/
├── mod.rs
├── financial_report_context.rs
├── accounting_framework_binding.rs
├── financial_statement_set.rs
│
├── position/
│   ├── mod.rs
│   ├── statement_of_financial_position.rs
│   ├── assets_section.rs
│   ├── liabilities_section.rs
│   ├── equity_section.rs
│   ├── comparative_position.rs
│   └── reconciliation_binding.rs
│
├── performance/
│   ├── mod.rs
│   ├── income_statement.rs
│   ├── profit_or_loss.rs
│   ├── comprehensive_income.rs
│   ├── revenue_section.rs
│   ├── expenses_section.rs
│   └── performance_comparison.rs
│
├── cash_flows/
│   ├── mod.rs
│   ├── cash_flow_statement.rs
│   ├── operating_activities.rs
│   ├── investing_activities.rs
│   ├── financing_activities.rs
│   ├── direct_method_binding.rs
│   └── indirect_method_binding.rs
│
├── equity/
│   ├── mod.rs
│   ├── changes_in_equity.rs
│   ├── capital_movements.rs
│   ├── reserve_movements.rs
│   └── retained_earnings_binding.rs
│
├── notes/
│   ├── mod.rs
│   ├── accounting_policy_notes.rs
│   ├── estimation_uncertainty.rs
│   ├── related_party_notes.rs
│   ├── financial_instrument_notes.rs
│   ├── commitments_and_contingencies.rs
│   └── subsequent_events_binding.rs
│
└── supporting/
    ├── mod.rs
    ├── trial_balance_report.rs
    ├── general_ledger_report.rs
    ├── journal_report.rs
    ├── account_movement_report.rs
    └── reconciliation_report.rs
```

Accounting owns the financial figures and applicable accounting treatments. Reporting composes those figures into appropriate statement structures.

### 26\. Illustrative continuous financial statement

### Statement of financial position

Example organisation · USD

Illustrative

As at 7 December 2026, 14:30

### Assets

Cash and cash equivalents

$45,000

Trade receivables

$85,000

Inventory

$70,000

Non-current assets

$300,000

Total assets $500,000

### Liabilities and equity

Current liabilities

$120,000

Non-current liabilities

$130,000

Equity

$250,000

Total liabilities and equity $500,000

Illustrative accounting equation reconciles

Management view — not an audited or certified statement.

### PART XVI — MANAGEMENT REPORTING

### 27\. Internal management reports

```text
src/management/
├── mod.rs
├── management_report_context.rs
├── management_report_definition.rs
│
├── performance/
│   ├── mod.rs
│   ├── profitability_report.rs
│   ├── revenue_performance.rs
│   ├── expense_performance.rs
│   ├── margin_report.rs
│   └── performance_indicator_report.rs
│
├── budgeting/
│   ├── mod.rs
│   ├── budget_vs_actual.rs
│   ├── budget_variance.rs
│   ├── forecast_vs_actual.rs
│   ├── budget_utilisation.rs
│   └── budget_exception_report.rs
│
├── costing/
│   ├── mod.rs
│   ├── product_cost_report.rs
│   ├── service_cost_report.rs
│   ├── departmental_cost_report.rs
│   ├── cost_variance_report.rs
│   └── contribution_report.rs
│
├── working_capital/
│   ├── mod.rs
│   ├── receivables_report.rs
│   ├── payables_report.rs
│   ├── inventory_report.rs
│   ├── liquidity_report.rs
│   └── working_capital_report.rs
│
└── strategic/
    ├── mod.rs
    ├── strategic_performance.rs
    ├── business_unit_report.rs
    ├── investment_performance.rs
    ├── capital_allocation_report.rs
    └── scenario_comparison.rs
```

### PART XVII — OPERATIONAL REPORTING

### 28\. Business operations

```text
src/operational/
├── mod.rs
├── operational_report_context.rs
│
├── sales/
│   ├── mod.rs
│   ├── sales_summary.rs
│   ├── customer_performance.rs
│   ├── sales_by_product.rs
│   ├── sales_by_location.rs
│   └── sales_trend.rs
│
├── procurement/
│   ├── mod.rs
│   ├── purchase_summary.rs
│   ├── supplier_performance.rs
│   ├── procurement_expenditure.rs
│   └── procurement_commitments.rs
│
├── inventory/
│   ├── mod.rs
│   ├── stock_position.rs
│   ├── stock_movement.rs
│   ├── inventory_ageing.rs
│   ├── inventory_turnover.rs
│   └── inventory_exception_report.rs
│
├── workforce/
│   ├── mod.rs
│   ├── payroll_summary.rs
│   ├── labour_cost_report.rs
│   ├── workforce_expenditure.rs
│   └── workforce_liability_report.rs
│
└── assets/
    ├── mod.rs
    ├── asset_register_report.rs
    ├── depreciation_report.rs
    ├── asset_utilisation.rs
    ├── asset_movement_report.rs
    └── capital_expenditure_report.rs
```

These modules compose reports from authoritative domain facts. They do not implement sales, procurement, payroll, inventory or asset management.

### PART XVIII — TREASURY AND FINANCIAL RISK REPORTING

### 29\. Financial exposure reports

```text
src/treasury/
├── mod.rs
├── cash_position_report.rs
├── cash_forecast_report.rs
├── liquidity_report.rs
├── funding_report.rs
├── debt_maturity_report.rs
├── currency_exposure_report.rs
├── interest_exposure_report.rs
└── treasury_exception_report.rs

src/risk/
├── mod.rs
├── risk_report_context.rs
├── risk_register_report.rs
├── credit_risk_report.rs
├── market_risk_report.rs
├── liquidity_risk_report.rs
├── operational_risk_report.rs
├── concentration_report.rs
├── stress_test_report.rs
├── scenario_risk_report.rs
└── risk_mitigation_report.rs
```

Risk models, stress-testing calculations and liquidity forecasts remain outside Reporting.

### PART XIX — PROJECT AND FUND REPORTING

### 30\. Project accounting and restricted funds

```text
src/projects/
├── mod.rs
├── project_financial_report.rs
├── project_budget_report.rs
├── project_cost_report.rs
├── project_revenue_report.rs
├── project_profitability_report.rs
├── project_commitment_report.rs
├── project_progress_report.rs
└── project_completion_report.rs

src/funds/
├── mod.rs
├── fund_report_context.rs
├── restricted_fund_report.rs
├── unrestricted_fund_report.rs
├── designated_fund_report.rs
├── grant_utilisation_report.rs
├── donor_report.rs
├── fund_movement_report.rs
├── fund_balance_report.rs
└── fund_compliance_report.rs
```

### PART XX — PUBLIC-SECTOR REPORTING

### 31\. Government and institutional reporting

```text
src/public_sector/
├── mod.rs
├── public_sector_context.rs
├── public_reporting_framework.rs
│
├── financial/
│   ├── mod.rs
│   ├── financial_position.rs
│   ├── financial_performance.rs
│   ├── changes_in_net_assets.rs
│   ├── cash_flow_report.rs
│   └── public_financial_disclosures.rs
│
├── budgetary/
│   ├── mod.rs
│   ├── appropriation_report.rs
│   ├── budget_execution_report.rs
│   ├── expenditure_control_report.rs
│   ├── commitment_report.rs
│   └── budget_actual_comparison.rs
│
├── revenue/
│   ├── mod.rs
│   ├── public_revenue_report.rs
│   ├── tax_collection_report.rs
│   ├── statutory_receivable_report.rs
│   ├── grant_revenue_report.rs
│   └── intergovernmental_transfer_report.rs
│
└── accountability/
    ├── mod.rs
    ├── public_debt_report.rs
    ├── public_asset_report.rs
    ├── programme_expenditure_report.rs
    ├── service_delivery_report.rs
    ├── parliamentary_report_binding.rs
    └── public_disclosure_binding.rs
```

Public-sector reporting shall support applicable IPSAS, national accounting requirements and cash-basis or accrual-basis reporting where appropriate.

### PART XXI — PERSONAL, HOUSEHOLD AND COMMUNITY REPORTING

### 32\. Universal Book-specific reports

```text
src/personal/
├── mod.rs
├── personal_financial_summary.rs
├── income_report.rs
├── expenditure_report.rs
├── net_worth_report.rs
├── personal_debt_report.rs
├── savings_report.rs
├── cash_flow_report.rs
└── financial_goal_report.rs

src/household/
├── mod.rs
├── household_financial_summary.rs
├── household_income_report.rs
├── household_expense_report.rs
├── shared_obligation_report.rs
├── member_contribution_report.rs
├── household_asset_report.rs
└── household_budget_binding.rs

src/community/
├── mod.rs
├── community_financial_summary.rs
├── membership_contribution_report.rs
├── outstanding_contribution_report.rs
├── community_fund_report.rs
├── donation_report.rs
├── community_expenditure_report.rs
├── community_project_report.rs
└── member_accountability_report.rs
```

Community reports must support geographically distributed members without exposing private member information unnecessarily.

Personal Book reporting must also respect the established monetization policy: Basic remains free without managed cloud storage, budgeting or financial analysis, while paid analytical capabilities begin at the applicable $3 tier.

Reporting shall consume entitlement decisions from Monetization rather than hardcode subscription prices or feature allocations.

### PART XXII — CONSOLIDATED REPORTING

### 33\. Group and multi-organisation reports

```text
src/consolidated/
├── mod.rs
├── consolidation_context.rs
├── reporting_group_binding.rs
├── consolidation_scope_binding.rs
│
├── financial/
│   ├── mod.rs
│   ├── consolidated_position.rs
│   ├── consolidated_performance.rs
│   ├── consolidated_cash_flows.rs
│   ├── consolidated_equity.rs
│   └── consolidated_disclosures.rs
│
├── supporting/
│   ├── mod.rs
│   ├── subsidiary_report.rs
│   ├── segment_report.rs
│   ├── intercompany_report.rs
│   ├── elimination_report_binding.rs
│   └── non_controlling_interest_binding.rs
│
└── verification/
    ├── mod.rs
    ├── consolidation_snapshot_binding.rs
    ├── reporting_scope_validation.rs
    ├── currency_alignment.rs
    └── consolidation_reconciliation.rs
```

Consolidation mathematics, ownership determination, goodwill, non-controlling interests and elimination accounting remain authoritative in the applicable accounting components.

Reporting shall compose the consolidated results.

### PART XXIII — REGULATORY REPORTING

### 34\. Statutory report definitions

```text
src/regulatory/
├── mod.rs
├── regulatory_context.rs
├── regulatory_report_registry.rs
├── regulatory_requirement_binding.rs
├── jurisdiction_binding.rs
│
├── definitions/
│   ├── mod.rs
│   ├── filing_definition.rs
│   ├── filing_period.rs
│   ├── required_disclosure.rs
│   ├── mandatory_field.rs
│   └── regulatory_version.rs
│
├── preparation/
│   ├── mod.rs
│   ├── regulatory_data_mapping.rs
│   ├── regulatory_report_composition.rs
│   ├── completeness_validation.rs
│   ├── regulatory_validation_binding.rs
│   └── filing_package_binding.rs
│
└── submission/
    ├── mod.rs
    ├── submission_request.rs
    ├── submission_authority.rs
    ├── submission_adapter_binding.rs
    ├── acknowledgement_binding.rs
    ├── rejection_binding.rs
    ├── correction_request.rs
    └── submission_history.rs
```

A generated regulatory report is not automatically a submitted or accepted regulatory filing.

Each status requires separate evidence.

### PART XXIV — TAX REPORTING

### 35\. Tax report composition

```text
src/tax/
├── mod.rs
├── tax_reporting_context.rs
├── tax_jurisdiction_binding.rs
├── tax_period_binding.rs
├── income_tax_report.rs
├── corporate_tax_report.rs
├── consumption_tax_report.rs
├── vat_report.rs
├── withholding_tax_report.rs
├── employment_tax_report.rs
├── deferred_tax_report.rs
├── tax_reconciliation_report.rs
└── tax_disclosure_report.rs
```

Taxation owns tax rates, calculations, recognition requirements and statutory liabilities.

Reporting shall not introduce a second tax engine.

### PART XXV — SUSTAINABILITY AND ESG REPORTING

### 36\. Environmental, social and governance disclosures

```text
src/sustainability/
├── mod.rs
├── sustainability_context.rs
├── sustainability_framework_binding.rs
├── materiality_binding.rs
│
├── environmental/
│   ├── mod.rs
│   ├── emissions_report.rs
│   ├── energy_report.rs
│   ├── water_report.rs
│   ├── waste_report.rs
│   ├── resource_consumption_report.rs
│   └── climate_exposure_report.rs
│
├── social/
│   ├── mod.rs
│   ├── workforce_report.rs
│   ├── community_impact_report.rs
│   ├── social_expenditure_report.rs
│   └── social_indicator_report.rs
│
├── governance/
│   ├── mod.rs
│   ├── governance_disclosure.rs
│   ├── oversight_report.rs
│   ├── ethical_compliance_report.rs
│   └── governance_risk_report.rs
│
└── disclosures/
    ├── mod.rs
    ├── sustainability_statement.rs
    ├── climate_disclosure.rs
    ├── target_progress_report.rs
    ├── methodology_disclosure.rs
    └── assurance_binding.rs
```

The existing `calculations/reporting/src/esg.rs` must be reconciled with these reporting composition contracts.

### PART XXVI — ANNUAL AND INTERIM REPORTING

### 37\. Comprehensive reporting packages

```text
src/annual/
├── mod.rs
├── annual_report_definition.rs
├── annual_report_package.rs
├── organisation_overview.rs
├── management_review.rs
├── governance_section.rs
├── financial_statement_section.rs
├── sustainability_section.rs
├── risk_section.rs
├── auditor_report_binding.rs
└── annual_report_approval.rs

src/interim/
├── mod.rs
├── interim_report_definition.rs
├── interim_financial_statements.rs
├── condensed_statement_binding.rs
├── interim_disclosures.rs
├── interim_comparatives.rs
└── interim_report_package.rs
```

An annual report is a composed reporting package, not an independent accounting engine.

Audit opinions must originate from authorised auditors and must never be fabricated by Reporting.

### PART XXVII — DASHBOARDS

### 38\. Expansion of `dashboards.rs`

```text
src/dashboards/
├── mod.rs
├── dashboard_registry.rs
├── dashboard_definition.rs
├── dashboard_instance.rs
├── dashboard_context.rs
│
├── layouts/
│   ├── mod.rs
│   ├── layout_definition.rs
│   ├── layout_grid.rs
│   ├── responsive_layout.rs
│   ├── nested_layout.rs
│   ├── layout_validation.rs
│   └── layout_version.rs
│
├── profiles/
│   ├── mod.rs
│   ├── executive_dashboard.rs
│   ├── financial_dashboard.rs
│   ├── operations_dashboard.rs
│   ├── compliance_dashboard.rs
│   ├── treasury_dashboard.rs
│   ├── risk_dashboard.rs
│   ├── personal_dashboard.rs
│   ├── household_dashboard.rs
│   ├── community_dashboard.rs
│   ├── government_dashboard.rs
│   └── custom_dashboard.rs
│
├── data/
│   ├── mod.rs
│   ├── dashboard_query.rs
│   ├── widget_data_binding.rs
│   ├── snapshot_binding.rs
│   ├── data_refresh.rs
│   ├── incremental_update.rs
│   └── data_freshness.rs
│
└── lifecycle/
    ├── mod.rs
    ├── dashboard_creation.rs
    ├── dashboard_revision.rs
    ├── dashboard_publication.rs
    ├── dashboard_sharing.rs
    └── dashboard_archival.rs
```

### 39\. Dashboard widgets

```text
src/widgets/
├── mod.rs
├── widget_registry.rs
├── widget_definition.rs
├── widget_capabilities.rs
├── widget_data_contract.rs
│
├── indicators/
│   ├── mod.rs
│   ├── kpi_card.rs
│   ├── scorecard.rs
│   ├── trend_indicator.rs
│   ├── progress_indicator.rs
│   ├── variance_indicator.rs
│   └── gauge_definition.rs
│
├── charts/
│   ├── mod.rs
│   ├── line_chart.rs
│   ├── bar_chart.rs
│   ├── area_chart.rs
│   ├── pie_chart.rs
│   ├── waterfall_chart.rs
│   ├── scatter_chart.rs
│   ├── heatmap.rs
│   ├── treemap.rs
│   └── custom_chart.rs
│
├── tables/
│   ├── mod.rs
│   ├── data_table.rs
│   ├── pivot_table.rs
│   ├── hierarchical_table.rs
│   ├── comparative_table.rs
│   └── exception_table.rs
│
└── interaction/
    ├── mod.rs
    ├── widget_filter.rs
    ├── widget_selection.rs
    ├── widget_drill_down.rs
    ├── widget_link.rs
    └── interaction_contract.rs
```

The actual chart rendering and user interface remain in the presentation layers.

### 40\. Illustrative executive dashboard

### Executive overview

Illustrative data

3 months6 months

Revenue

### $622,000

Expenses

### $419,000

Net profit

### $203,000

Profit margin

### 32.6%

### Revenue and expenses

Jan

$22,000

Feb

$30,000

Mar

$24,000

Apr

$36,000

May

$41,000

Jun

$50,000

Revenue

Expenses

Production dashboards must retrieve actual authorised figures. Missing information must not appear as zero.

### PART XXVIII — CUSTOM REPORT BUILDER

### 41\. User-defined reporting

```text
src/builder/
├── mod.rs
├── builder_context.rs
├── report_builder.rs
├── dashboard_builder.rs
│
├── configuration/
│   ├── mod.rs
│   ├── source_selection.rs
│   ├── field_selection.rs
│   ├── measure_selection.rs
│   ├── dimension_selection.rs
│   ├── filter_configuration.rs
│   ├── grouping_configuration.rs
│   └── sorting_configuration.rs
│
├── composition/
│   ├── mod.rs
│   ├── section_configuration.rs
│   ├── table_configuration.rs
│   ├── chart_configuration.rs
│   ├── narrative_configuration.rs
│   └── layout_configuration.rs
│
└── lifecycle/
    ├── mod.rs
    ├── draft_definition.rs
    ├── definition_preview.rs
    ├── definition_validation.rs
    ├── definition_save.rs
    ├── definition_publication.rs
    └── definition_revision.rs
```

Users shall be able to build reports without writing programming code.

Custom reports must remain subject to the same financial authority, security and validation requirements as built-in reports.

### PART XXIX — TEMPLATES

### 42\. Report template management

```text
src/templates/
├── mod.rs
├── template_registry.rs
├── template_definition.rs
├── template_reference.rs
├── template_version.rs
│
├── inheritance/
│   ├── mod.rs
│   ├── base_template.rs
│   ├── template_extension.rs
│   ├── template_override.rs
│   └── inheritance_validation.rs
│
├── localisation/
│   ├── mod.rs
│   ├── language_variant.rs
│   ├── jurisdiction_variant.rs
│   ├── organisation_variant.rs
│   └── book_variant.rs
│
└── lifecycle/
    ├── mod.rs
    ├── template_creation.rs
    ├── template_validation.rs
    ├── template_preview.rs
    ├── template_approval.rs
    ├── template_publication.rs
    └── template_retirement.rs
```

Report templates define semantic report structures.

Visual document templates, page rendering and typography shall belong to Documents or the applicable presentation component.

### PART XXX — AUTOMATION

### 43\. Expansion of `automation.rs`

```text
src/automation/
├── mod.rs
├── automation_context.rs
├── automation_definition.rs
├── automation_registry.rs
│
├── triggers/
│   ├── mod.rs
│   ├── scheduled_trigger.rs
│   ├── event_trigger.rs
│   ├── threshold_trigger.rs
│   ├── manual_trigger.rs
│   ├── period_trigger.rs
│   └── conditional_trigger.rs
│
├── execution/
│   ├── mod.rs
│   ├── automation_request.rs
│   ├── automation_run.rs
│   ├── run_identity.rs
│   ├── generation_binding.rs
│   ├── publication_binding.rs
│   ├── distribution_binding.rs
│   └── execution_receipt.rs
│
└── lifecycle/
    ├── mod.rs
    ├── automation_activation.rs
    ├── automation_pause.rs
    ├── automation_resume.rs
    ├── automation_revision.rs
    ├── automation_cancellation.rs
    └── automation_history.rs
```

### 44\. Scheduling contracts

```text
src/scheduling/
├── mod.rs
├── schedule_definition.rs
├── schedule_registry.rs
├── schedule_identity.rs
├── schedule_version.rs
│
├── recurrence/
│   ├── mod.rs
│   ├── recurrence_definition.rs
│   ├── calendar_recurrence.rs
│   ├── interval_recurrence.rs
│   ├── cron_binding.rs
│   ├── custom_recurrence.rs
│   └── recurrence_validation.rs
│
├── policies/
│   ├── mod.rs
│   ├── missed_run_policy.rs
│   ├── overlapping_run_policy.rs
│   ├── catch_up_policy.rs
│   ├── timezone_policy.rs
│   └── reporting_period_policy.rs
│
└── runtime/
    ├── mod.rs
    ├── scheduler_registration.rs
    ├── scheduler_receipt.rs
    ├── scheduled_occurrence.rs
    ├── next_run_binding.rs
    ├── last_run_binding.rs
    ├── execution_lease_binding.rs
    └── scheduler_reconciliation.rs
```

Runtime owns actual scheduling and execution.

Reporting owns what report should run, when it should run, which definition version it uses and what happens to the resulting report.

### PART XXXI — DISTRIBUTION

### 45\. Expansion of `distribution.rs`

```text
src/distribution/
├── mod.rs
├── distribution_context.rs
├── distribution_request.rs
├── distribution_identity.rs
├── distribution_policy.rs
│
├── recipients/
│   ├── mod.rs
│   ├── recipient_reference.rs
│   ├── recipient_registry_binding.rs
│   ├── distribution_list.rs
│   ├── dynamic_recipient_group.rs
│   ├── recipient_resolution.rs
│   ├── recipient_authorisation.rs
│   └── recipient_snapshot.rs
│
├── subscriptions/
│   ├── mod.rs
│   ├── report_subscription.rs
│   ├── subscription_registry.rs
│   ├── subscription_preferences.rs
│   ├── subscription_activation.rs
│   ├── subscription_pause.rs
│   ├── subscription_cancellation.rs
│   └── subscription_history.rs
│
├── channels/
│   ├── mod.rs
│   ├── channel_registry_binding.rs
│   ├── channel_selection.rs
│   ├── email_binding.rs
│   ├── messaging_binding.rs
│   ├── in_app_binding.rs
│   ├── secure_link_binding.rs
│   ├── local_export_binding.rs
│   └── webhook_binding.rs
│
├── delivery/
│   ├── mod.rs
│   ├── delivery_request.rs
│   ├── delivery_attempt.rs
│   ├── delivery_identity.rs
│   ├── transport_receipt.rs
│   ├── delivery_confirmation.rs
│   ├── delivery_failure.rs
│   ├── delivery_retry_binding.rs
│   └── uncertain_delivery.rs
│
└── history/
    ├── mod.rs
    ├── distribution_log.rs
    ├── recipient_delivery_status.rs
    ├── distribution_summary.rs
    ├── delivery_evidence.rs
    └── distribution_reconciliation.rs
```

### 46\. Truthful delivery states

| State      | Required meaning                        |
| ---------- | --------------------------------------- |
| Pending    | Delivery requested                      |
| Queued     | Accepted by execution infrastructure    |
| Processing | Delivery attempt underway               |
| Accepted   | Transport provider accepted the request |
| Delivered  | Delivery confirmation obtained          |
| Failed     | Confirmed unsuccessful                  |
| Uncertain  | Outcome cannot yet be established       |
| Cancelled  | Delivery cancelled before completion    |

A recipient appearing in a distribution list is not evidence of successful delivery.

External transport systems remain responsible for actual message transmission.

### PART XXXII — PUBLICATION

### 47\. Report publication and release

```text
src/publication/
├── mod.rs
├── publication_context.rs
├── publication_request.rs
├── publication_identity.rs
├── publication_policy.rs
│
├── channels/
│   ├── mod.rs
│   ├── private_publication.rs
│   ├── organisation_publication.rs
│   ├── stakeholder_publication.rs
│   ├── regulatory_publication.rs
│   └── public_disclosure.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── draft_release.rs
│   ├── review_release.rs
│   ├── approved_release.rs
│   ├── published_release.rs
│   ├── superseded_release.rs
│   ├── withdrawn_release.rs
│   └── publication_history.rs
│
└── verification/
    ├── mod.rs
    ├── publication_authority.rs
    ├── publication_integrity.rs
    ├── disclosure_validation.rs
    └── publication_receipt.rs
```

Published reports shall remain identifiable by their exact revision and snapshot.

Withdrawal shall not silently erase historical publication evidence.

### PART XXXIII — DOCUMENT INTEGRATION

### 48\. Report artifact contracts

```text
src/artifacts/
├── mod.rs
├── artifact_request.rs
├── artifact_reference.rs
├── artifact_manifest.rs
├── artifact_format.rs
│
├── formats/
│   ├── mod.rs
│   ├── pdf_binding.rs
│   ├── spreadsheet_binding.rs
│   ├── csv_binding.rs
│   ├── html_binding.rs
│   ├── json_binding.rs
│   ├── xml_binding.rs
│   ├── xbrl_binding.rs
│   └── custom_format_binding.rs
│
├── rendering/
│   ├── mod.rs
│   ├── semantic_document_binding.rs
│   ├── document_generation_request.rs
│   ├── rendering_provider.rs
│   ├── rendering_receipt.rs
│   └── rendering_failure.rs
│
└── verification/
    ├── mod.rs
    ├── artifact_digest_binding.rs
    ├── artifact_completeness.rs
    ├── artifact_signature_binding.rs
    ├── artifact_access_binding.rs
    └── artifact_verification.rs
```

The placeholder URL in `reports.rs` must be removed from production generation paths.

Reports may be stored locally, in self-hosted storage or in an authorised managed environment. Reporting shall return actual artifact references only.

### PART XXXIV — XBRL AND STRUCTURED REPORTING

### 49\. Machine-readable financial disclosures

```text
src/structured/
├── mod.rs
├── structured_report_definition.rs
├── structured_report_mapping.rs
│
├── taxonomies/
│   ├── mod.rs
│   ├── taxonomy_reference.rs
│   ├── taxonomy_registry_binding.rs
│   ├── taxonomy_version.rs
│   ├── concept_mapping.rs
│   └── taxonomy_extension_binding.rs
│
├── xbrl/
│   ├── mod.rs
│   ├── xbrl_fact_mapping.rs
│   ├── context_mapping.rs
│   ├── unit_mapping.rs
│   ├── dimension_mapping.rs
│   ├── calculation_link_binding.rs
│   ├── validation_binding.rs
│   └── instance_generation_binding.rs
│
└── inline_xbrl/
    ├── mod.rs
    ├── disclosure_tag_mapping.rs
    ├── inline_fact_binding.rs
    ├── presentation_mapping.rs
    └── inline_validation_binding.rs
```

The existing `calculations/reporting/src/xbrl.rs` must be inspected and reconciled before allocating implementation responsibilities.

Reporting owns mapping report facts to applicable structured-reporting concepts, not a duplicate XBRL calculation or serialization engine.

### PART XXXV — COMPARATIVE REPORTING

### 50\. Comparative report composition

```text
src/comparative/
├── mod.rs
├── comparison_context.rs
├── comparison_definition.rs
├── period_comparison.rs
├── organisation_comparison.rs
├── department_comparison.rs
├── currency_comparison.rs
├── budget_comparison.rs
├── forecast_comparison.rs
├── benchmark_binding.rs
├── absolute_variance_binding.rs
├── percentage_variance_binding.rs
├── common_size_binding.rs
├── trend_binding.rs
└── comparison_validation.rs
```

### Illustrative comparative performance

Revenue change

### +28%

Profit change

### +58.3%

Comparison calculations shall be supplied by authoritative calculation contracts.

### PART XXXVI — CONTINUOUS AND STREAMING REPORTING

### 51\. Real-time report updates

```text
src/continuous/
├── mod.rs
├── continuous_report.rs
├── continuous_context.rs
├── live_snapshot.rs
├── report_watermark.rs
│
├── updates/
│   ├── mod.rs
│   ├── committed_event_binding.rs
│   ├── source_change_binding.rs
│   ├── affected_report_resolution.rs
│   ├── incremental_composition.rs
│   ├── incremental_validation.rs
│   └── refresh_request.rs
│
├── streaming/
│   ├── mod.rs
│   ├── report_stream_contract.rs
│   ├── report_delta.rs
│   ├── widget_delta.rs
│   ├── subscription_binding.rs
│   ├── resume_cursor.rs
│   └── backpressure_binding.rs
│
└── consistency/
    ├── mod.rs
    ├── committed_watermark.rs
    ├── projection_lag.rs
    ├── freshness_status.rs
    ├── stale_report.rs
    └── continuous_reconciliation.rs
```

### 52\. Continuous reporting guarantees

A live report shall distinguish between:

| Status      | Meaning                                                         |
| ----------- | --------------------------------------------------------------- |
| Current     | All required sources satisfy the declared freshness policy      |
| Updating    | New committed information is being incorporated                 |
| Stale       | The report reflects an older snapshot                           |
| Partial     | One or more required sources are unavailable                    |
| Provisional | Information is not yet authoritative or final                   |
| Finalised   | A specific report revision has completed its approval lifecycle |

Real-time reporting must not mean uncontrolled mixing of financial states.

### PART XXXVII — DRILL-THROUGH AND TRACEABILITY

### 53\. Financial evidence navigation

```text
src/traceability/
├── mod.rs
├── report_line_identity.rs
├── report_fact_reference.rs
├── source_fact_reference.rs
├── calculation_reference.rs
├── ledger_reference_binding.rs
│
├── navigation/
│   ├── mod.rs
│   ├── statement_to_account.rs
│   ├── account_to_transaction.rs
│   ├── transaction_to_document.rs
│   ├── metric_to_calculation.rs
│   ├── disclosure_to_evidence.rs
│   └── authorised_drill_through.rs
│
└── verification/
    ├── mod.rs
    ├── provenance_chain.rs
    ├── evidence_completeness.rs
    ├── reference_validation.rs
    └── traceability_receipt.rs
```

Financial statement line

Revenue $120,000

Authoritative account breakdown

Product revenue $80,000

Service revenue $40,000

Authorised transaction references

Committed journals and recognised revenue facts

Supporting economic evidence

Invoices, contracts and other source documents

Every material report figure should be traceable to its authoritative origin, subject to access permissions.

### PART XXXVIII — REPORT VALIDATION

### 54\. Financial and structural validation

```text
src/validation/
├── mod.rs
├── validation_context.rs
├── validation_plan.rs
├── validation_result.rs
│
├── structural/
│   ├── mod.rs
│   ├── definition_validation.rs
│   ├── section_validation.rs
│   ├── field_validation.rs
│   ├── schema_validation.rs
│   └── required_disclosure_validation.rs
│
├── financial/
│   ├── mod.rs
│   ├── accounting_equation_binding.rs
│   ├── statement_reconciliation_binding.rs
│   ├── cash_flow_reconciliation_binding.rs
│   ├── equity_reconciliation_binding.rs
│   ├── currency_consistency.rs
│   └── financial_completeness.rs
│
├── temporal/
│   ├── mod.rs
│   ├── period_validation.rs
│   ├── snapshot_alignment.rs
│   ├── comparative_alignment.rs
│   └── freshness_validation.rs
│
└── outcomes/
    ├── mod.rs
    ├── validation_passed.rs
    ├── validation_warning.rs
    ├── validation_failed.rs
    ├── validation_indeterminate.rs
    └── validation_receipt.rs
```

Reporting consumes authoritative financial reconciliation results rather than implementing competing accounting equations or reconciliation engines.

### PART XXXIX — DATA QUALITY

### 55\. Missing and unreliable information

```text
src/quality/
├── mod.rs
├── quality_context.rs
├── quality_requirement.rs
├── source_completeness.rs
├── missing_information.rs
├── unavailable_information.rs
├── stale_information.rs
├── conflicting_information.rs
├── estimated_information.rs
├── provisional_information.rs
├── quality_warning.rs
├── quality_disclosure.rs
└── quality_result.rs
```

### 56\. Zero is not missing information

| Data condition                     | Required representation |
| ---------------------------------- | ----------------------- |
| Verified balance is zero           | Zero                    |
| Data has not been retrieved        | Unavailable             |
| Measure does not apply             | Not applicable          |
| Calculation is undefined           | Undefined               |
| Source is temporarily inaccessible | Unavailable or stale    |
| Source contains conflicting values | Conflict                |
| Figure is estimated                | Estimated               |
| Figure is not yet recognised       | Provisional             |

This directly corrects the existing dashboard behaviour in which unavailable figures are presented as zero.

### PART XL — APPROVAL AND CERTIFICATION

### 57\. Report review lifecycle

```text
src/approvals/
├── mod.rs
├── approval_context.rs
├── approval_requirement_binding.rs
├── report_review_request.rs
├── reviewer_authority_binding.rs
├── financial_review_binding.rs
├── management_approval_binding.rs
├── governance_approval_binding.rs
├── auditor_assurance_binding.rs
├── regulatory_approval_binding.rs
├── approval_version_binding.rs
├── rejection_record.rs
└── approval_evidence.rs
```

```text
src/certification/
├── mod.rs
├── certification_context.rs
├── certification_requirement.rs
├── authorised_signatory_binding.rs
├── signature_binding.rs
├── attestation_binding.rs
├── assurance_statement_binding.rs
├── certificate_reference.rs
├── certification_revocation.rs
└── certification_verification.rs
```

A report may be generated without being audited, approved or certified.

These conditions must be clearly distinguishable.

### PART XLI — REPORT REVISION AND RESTATEMENT

### 58\. Historical report preservation

```text
src/revisions/
├── mod.rs
├── report_revision.rs
├── revision_identity.rs
├── revision_reason.rs
├── revision_history.rs
│
├── corrections/
│   ├── mod.rs
│   ├── source_correction_binding.rs
│   ├── composition_correction.rs
│   ├── presentation_correction.rs
│   └── disclosure_correction.rs
│
├── restatements/
│   ├── mod.rs
│   ├── restatement_request.rs
│   ├── accounting_restatement_binding.rs
│   ├── comparative_restatement.rs
│   ├── restatement_disclosure.rs
│   └── restatement_approval.rs
│
└── publication/
    ├── mod.rs
    ├── supersession.rs
    ├── revision_publication.rs
    ├── revision_notification_binding.rs
    └── revision_verification.rs
```

Previously published reports must remain traceable.

A revised report shall identify the report it supersedes and the reason for revision.

### PART XLII — LOCALISATION

### 59\. International reporting

```text
src/localisation/
├── mod.rs
├── localisation_context.rs
├── locale_binding.rs
├── language_binding.rs
├── translation_binding.rs
├── number_format_binding.rs
├── currency_format_binding.rs
├── date_format_binding.rs
├── calendar_binding.rs
├── terminology_registry.rs
├── accounting_terminology.rs
├── jurisdiction_terminology.rs
├── right_to_left_binding.rs
└── localisation_validation.rs
```

The same report shall be capable of presentation in different languages without changing its authoritative financial values.

Translation shall not modify accounting classifications or numerical meaning.

### PART XLIII — MULTI-CURRENCY REPORTING

### 60\. Currency presentation

```text
src/currency/
├── mod.rs
├── currency_context.rs
├── transaction_currency_binding.rs
├── functional_currency_binding.rs
├── presentation_currency_binding.rs
├── exchange_rate_reference.rs
├── conversion_result_binding.rs
├── historical_rate_binding.rs
├── translation_difference_binding.rs
├── currency_grouping.rs
├── currency_comparison.rs
└── currency_validation.rs
```

Accounting and authoritative calculation components own foreign currency conversion and translation.

Reporting shall not add together incompatible currency amounts without valid conversion evidence.

### PART XLIV — MONETARY PRECISION

### 61\. Financial representation

| Information         | Required representation                     |
| ------------------- | ------------------------------------------- |
| Monetary amounts    | vimbai_common::Money                        |
| Exchange rates      | Authoritative exact rate representation     |
| Financial ratios    | Explicit decimal or rational representation |
| Quantities          | Appropriate exact quantity types            |
| Percentages         | Explicit precision and rounding policy      |
| Missing amounts     | Typed unavailable state                     |
| Presentation values | Derived from authoritative values           |

Vimbai's six-decimal monetary wire-boundary policy shall be preserved.

Reporting may present amounts in units, thousands, millions or other appropriate scales. Such presentation must never modify the underlying financial amount.

### PART XLV — NARRATIVE REPORTING

### 62\. Explainable report narratives

```text
src/narratives/
├── mod.rs
├── narrative_definition.rs
├── narrative_context.rs
├── narrative_fact_binding.rs
├── variance_explanation.rs
├── trend_explanation.rs
├── exception_explanation.rs
├── financial_summary.rs
├── management_commentary.rs
├── disclosure_narrative.rs
├── intelligence_binding.rs
├── human_review_binding.rs
└── narrative_provenance.rs
```

Reporting shall support deterministic narratives without requiring AI.

Vimbai Intelligence may assist in explaining financial changes, but generated explanations must remain distinguishable from authoritative financial facts and approved management commentary.

### PART XLVI — REPORTING ALERTS

### 63\. Report-specific signals

```text
src/signals/
├── mod.rs
├── report_generation_failed.rs
├── report_data_unavailable.rs
├── report_stale.rs
├── reconciliation_failed.rs
├── required_disclosure_missing.rs
├── reporting_deadline_approaching.rs
├── publication_pending.rs
├── approval_pending.rs
├── distribution_failed.rs
├── regulatory_rejection.rs
├── report_revision_required.rs
└── notification_binding.rs
```

General notification delivery and cross-domain intelligence remain outside Reporting.

### PART XLVII — SECURITY

### 64\. Zero-trust reporting integration

```text
src/security/
├── mod.rs
├── authenticated_actor_binding.rs
├── organisation_scope_binding.rs
├── book_scope_binding.rs
├── report_access_binding.rs
├── source_access_binding.rs
├── row_level_access_binding.rs
├── field_level_access_binding.rs
├── dashboard_access_binding.rs
├── drill_through_access_binding.rs
├── publication_authority_binding.rs
├── distribution_authority_binding.rs
├── export_authorisation.rs
├── schedule_authority_binding.rs
├── service_identity_binding.rs
├── security_decision_binding.rs
└── security_evidence.rs
```

Access to a report must not automatically grant access to all underlying source records.

Scheduled execution shall revalidate the applicable authority at execution time. Revoked permissions must not continue indefinitely through previously created schedules.

### PART XLVIII — PRIVACY AND DISCLOSURE

### 65\. Controlled information exposure

```text
src/privacy/
├── mod.rs
├── report_data_classification.rs
├── sensitive_field_binding.rs
├── disclosure_scope.rs
├── disclosure_policy_binding.rs
├── data_minimisation.rs
├── field_redaction_binding.rs
├── row_redaction_binding.rs
├── anonymisation_binding.rs
├── aggregation_privacy_binding.rs
├── inference_risk_binding.rs
├── recipient_specific_projection.rs
├── export_privacy_validation.rs
├── retention_policy_binding.rs
└── privacy_evidence.rs
```

A report must not disclose protected information through totals, comparisons, drill-through, exports or small-population aggregates.

Where recipients have different permissions, Reporting shall produce appropriately authorised recipient-specific projections.

### PART XLIX — OFFLINE-FIRST REPORTING

### 66\. Local reporting capabilities

```text
src/offline/
├── mod.rs
├── offline_context.rs
├── local_report_definition.rs
├── local_snapshot_binding.rs
├── local_source_binding.rs
├── local_report_generation.rs
├── local_dashboard.rs
├── local_artifact_binding.rs
├── cached_policy_binding.rs
├── offline_authority_binding.rs
├── provisional_report.rs
├── stale_source_disclosure.rs
├── deferred_distribution.rs
├── synchronisation_binding.rs
└── offline_reconciliation.rs
```

| Operation                            | Offline capability                         |
| ------------------------------------ | ------------------------------------------ |
| Generate reports from local records  | Yes                                        |
| View financial statements            | Yes                                        |
| View historical reports              | Yes                                        |
| Build custom reports                 | Yes                                        |
| Generate local documents             | With a local renderer                      |
| View local dashboards                | Yes                                        |
| Run local report schedules           | With available local execution             |
| Generate consolidated remote reports | Subject to available snapshots             |
| Distribute reports externally        | Deferred until transport is available      |
| Submit regulatory reports            | Requires the applicable submission channel |

Vimbai must not require a central server merely to generate a personal or organisational report from locally available records.

### PART L — DISTRIBUTED AND FEDERATED REPORTING

### 67\. Reporting across independent organisations

```text
src/distributed/
├── mod.rs
├── distributed_context.rs
├── reporting_authority_scope.rs
├── source_partition.rs
├── organisation_partition.rs
│
├── acquisition/
│   ├── mod.rs
│   ├── remote_source_binding.rs
│   ├── federated_query_binding.rs
│   ├── distributed_snapshot_binding.rs
│   ├── source_watermark.rs
│   └── partial_source_result.rs
│
├── composition/
│   ├── mod.rs
│   ├── partition_report.rs
│   ├── partition_merge.rs
│   ├── aggregate_result_binding.rs
│   ├── duplicate_population_guard.rs
│   └── distributed_completeness.rs
│
└── sovereignty/
    ├── mod.rs
    ├── data_locality_binding.rs
    ├── cross_border_disclosure.rs
    ├── federated_authority_binding.rs
    ├── local_aggregation_binding.rs
    └── sovereign_report_verification.rs
```

Where possible, independent organisations may provide authorised aggregated results rather than transfer all underlying financial records.

Reporting must identify missing partitions and must not describe an incomplete distributed result as a complete consolidated report.

### PART LI — CONCURRENCY AND IDEMPOTENCY

### 68\. Reporting concurrency contracts

```text
src/concurrency/
├── mod.rs
├── operation_identity.rs
├── expected_version.rs
├── report_generation_guard.rs
├── definition_revision_guard.rs
├── template_revision_guard.rs
├── schedule_occurrence_guard.rs
├── publication_revision_guard.rs
├── distribution_identity_guard.rs
├── subscription_revision_guard.rs
├── snapshot_consistency_guard.rs
├── duplicate_execution_guard.rs
├── conflict_classification.rs
└── reconciliation_binding.rs
```

| Repeated operation                       | Required behaviour                     |
| ---------------------------------------- | -------------------------------------- |
| Generate same report request             | Return or reconcile existing operation |
| Run same scheduled occurrence            | No duplicate logical execution         |
| Publish same report revision             | No duplicate publication               |
| Retry distribution                       | Preserve delivery identity             |
| Revise same template concurrently        | Explicit version conflict              |
| Same operation ID with different payload | Reject as conflict                     |
| Concurrent source updates                | Preserve report snapshot consistency   |

Exactly-once external delivery cannot be assumed where the transport provider does not support equivalent idempotency guarantees.

Uncertain deliveries must remain distinguishable and recoverable.

### PART LII — RESILIENCE AND RECOVERY

### 69\. Failure recovery

```text
src/recovery/
├── mod.rs
├── recovery_context.rs
├── interrupted_generation.rs
├── interrupted_snapshot_acquisition.rs
├── interrupted_composition.rs
├── interrupted_validation.rs
├── interrupted_rendering.rs
├── interrupted_publication.rs
├── interrupted_distribution.rs
├── uncertain_delivery.rs
├── missed_schedule_recovery.rs
├── orphan_artifact_reconciliation.rs
├── partial_report_recovery.rs
├── recovery_plan.rs
├── recovery_verification.rs
└── recovery_evidence.rs
```

| Failure              | Required behaviour                             |
| -------------------- | ---------------------------------------------- |
| Power failure        | Recover durable report operations              |
| Ledger unavailable   | No invented financial figures                  |
| Calculation failure  | Explicit failed or incomplete measure          |
| Missing template     | Fail with dependency evidence                  |
| Rendering failure    | No fabricated artifact                         |
| Delivery timeout     | Preserve uncertain delivery                    |
| Scheduler failure    | Recover missed occurrences according to policy |
| Network partition    | Identify incomplete remote data                |
| Permission revoked   | Prevent unauthorised publication               |
| Organisation failure | Contain affected workload                      |
| Storage failure      | No false generation success                    |

### PART LIII — CACHING AND MATERIALISED VIEWS

### 70\. Reporting-specific performance contracts

```text
src/cache/
├── mod.rs
├── report_cache_key.rs
├── cache_scope.rs
├── cache_policy_binding.rs
├── snapshot_cache_binding.rs
├── dashboard_cache_binding.rs
├── measure_cache_binding.rs
├── definition_cache_binding.rs
├── cache_invalidation.rs
├── security_context_invalidation.rs
└── cache_freshness.rs

src/projections/
├── mod.rs
├── report_projection.rs
├── dashboard_projection.rs
├── incremental_projection.rs
├── materialised_view_binding.rs
├── projection_watermark.rs
├── projection_rebuild.rs
├── projection_validation.rs
└── projection_reconciliation.rs
```

Cache identities must include the relevant source versions, report definition versions, scope, parameters and security context.

Cached financial data must not bypass permission changes.

General caching and database infrastructure remain outside this crate.

### PART LIV — SCALABILITY

### 71\. Reporting workloads

```text
src/workloads/
├── mod.rs
├── workload_descriptor.rs
├── interactive_report_workload.rs
├── scheduled_report_workload.rs
├── dashboard_refresh_workload.rs
├── bulk_report_workload.rs
├── regulatory_report_workload.rs
├── consolidated_report_workload.rs
├── distribution_workload.rs
├── report_rebuild_workload.rs
├── streaming_contract.rs
├── partitioning_contract.rs
├── cancellation_contract.rs
├── checkpoint_binding.rs
└── resource_requirements.rs
```

### 72\. Intended deployment scale

Offline mobile device

Personal reports using local storage and limited memory

Small business

Financial statements and operational dashboards

Enterprise

Concurrent departmental and management reporting

Distributed enterprise

Partitioned workloads and consolidated reports

Government

Large-scale statutory and public financial reporting

Global infrastructure

Federated reporting across independent organisations

Required characteristics include streaming retrieval, incremental computation, bounded memory, partition-aware aggregation, backpressure, workload cancellation and configurable resource budgets.

No arbitrary hardcoded record count shall determine report correctness.

The existing 500-record retrieval limits must not truncate report populations or reporting history silently.

### PART LV — DOMAIN EVENTS

### 73\. Reporting events

```text
src/events/
├── mod.rs
├── reporting_event.rs
├── report_definition_registered.rs
├── report_definition_revised.rs
├── report_requested.rs
├── report_generation_started.rs
├── report_generated.rs
├── report_generation_failed.rs
├── report_validated.rs
├── report_approved.rs
├── report_published.rs
├── report_superseded.rs
├── report_withdrawn.rs
├── dashboard_created.rs
├── dashboard_refreshed.rs
├── schedule_registered.rs
├── scheduled_run_started.rs
├── scheduled_run_completed.rs
├── subscription_created.rs
├── distribution_requested.rs
├── distribution_accepted.rs
├── distribution_confirmed.rs
├── distribution_failed.rs
├── regulatory_submission_acknowledged.rs
└── publication_binding.rs
```

Domain events must describe actual state transitions.

General event infrastructure and transport remain outside Reporting.

### PART LVI — AUDIT AND INDEPENDENT VERIFICATION

### 74\. Reporting evidence

```text
src/audit/
├── mod.rs
├── report_request_evidence.rs
├── source_snapshot_evidence.rs
├── definition_version_evidence.rs
├── calculation_version_evidence.rs
├── report_composition_evidence.rs
├── validation_evidence.rs
├── approval_evidence.rs
├── publication_evidence.rs
├── distribution_evidence.rs
├── revision_evidence.rs
├── regulatory_submission_evidence.rs
├── artifact_integrity_binding.rs
└── audit_binding.rs
```

```text
src/verification/
├── mod.rs
├── verification_context.rs
├── report_manifest.rs
├── source_reference_verification.rs
├── snapshot_verification.rs
├── definition_verification.rs
├── calculation_reference_verification.rs
├── report_reproduction.rs
├── artifact_verification.rs
├── publication_verification.rs
└── verification_receipt.rs
```

An independent verifier should be able to establish which data, report definitions, calculation versions and policies produced a particular report.

Cryptographic primitives and signature verification remain with the authoritative security components.

### PART LVII — REPORTING POLICIES

### 75\. Versioned policy definitions

```text
src/policies/
├── mod.rs
├── reporting_policy.rs
├── policy_registry.rs
├── policy_resolution.rs
├── policy_version.rs
├── policy_effective_date.rs
├── policy_validation.rs
│
├── generation/
│   ├── mod.rs
│   ├── snapshot_policy.rs
│   ├── completeness_policy.rs
│   ├── freshness_policy.rs
│   └── partial_report_policy.rs
│
├── publication/
│   ├── mod.rs
│   ├── approval_policy.rs
│   ├── publication_policy.rs
│   ├── disclosure_policy.rs
│   └── revision_policy.rs
│
└── distribution/
    ├── mod.rs
    ├── recipient_policy.rs
    ├── channel_policy.rs
    ├── retry_policy.rs
    ├── delivery_confirmation_policy.rs
    └── subscription_policy.rs
```

Policies shall be effective-dated, versioned and independently verifiable.

Unknown policies shall not silently fall back to unrelated defaults.

### PART LVIII — ACCOUNTING AND REPORTING STANDARDS

### 76\. Applicable frameworks

| Framework          | Reporting application                         |
| ------------------ | --------------------------------------------- |
| IAS 1 / IFRS 18    | Applicable financial statement presentation   |
| IAS 7              | Cash flow statements                          |
| IAS 8              | Accounting policy and restatement disclosures |
| IAS 10             | Events after the reporting period             |
| IAS 24             | Related-party disclosures                     |
| IAS 34             | Interim reporting                             |
| IFRS 7             | Financial instrument disclosures              |
| IFRS 8             | Operating segments                            |
| IFRS 12            | Interests in other entities                   |
| IFRS for SMEs      | Applicable SME financial reporting            |
| IPSAS              | Public-sector financial reporting             |
| IFRS S1            | Sustainability-related financial disclosures  |
| IFRS S2            | Climate-related disclosures                   |
| GRI                | Applicable sustainability reporting           |
| XBRL / Inline XBRL | Structured financial reporting                |
| National standards | Jurisdiction-specific requirements            |

The applicable standard and effective date shall be resolved through authoritative Accounting and Compliance contracts.

The existence of a report template does not establish compliance with a reporting standard.

### PART LIX — MACHINE-READABLE CONTRACTS

### 77\. Contract directory

```text
reporting/contracts/
├── report-definition.schema.json
├── report-request.schema.json
├── report-instance.schema.json
├── report-section.schema.json
├── report-snapshot.schema.json
├── report-manifest.schema.json
├── report-source.schema.json
├── report-measure.schema.json
├── report-dimension.schema.json
├── report-validation.schema.json
├── report-artifact.schema.json
├── report-revision.schema.json
├── dashboard-definition.schema.json
├── dashboard-instance.schema.json
├── widget-definition.schema.json
├── template-definition.schema.json
├── schedule-definition.schema.json
├── scheduled-occurrence.schema.json
├── automation-run.schema.json
├── report-subscription.schema.json
├── distribution-list.schema.json
├── distribution-request.schema.json
├── delivery-receipt.schema.json
├── publication-record.schema.json
├── approval-evidence.schema.json
├── regulatory-filing.schema.json
├── reporting-event.schema.json
└── operation-outcome.schema.json
```

Every contract shall define applicable scope, version, authority, validation, lifecycle, provenance, failure semantics and compatibility.

### PART LX — REPORT DEFINITION LIBRARY

### 78\. Extensible report catalogue

```text
reporting/definitions/
├── financial/
│   ├── statement-of-financial-position.json
│   ├── income-statement.json
│   ├── comprehensive-income.json
│   ├── cash-flow-statement.json
│   ├── changes-in-equity.json
│   ├── trial-balance.json
│   └── financial-disclosures.json
│
├── management/
│   ├── profitability.json
│   ├── budget-vs-actual.json
│   ├── working-capital.json
│   └── performance-summary.json
│
├── operational/
├── treasury/
├── risk/
├── regulatory/
├── taxation/
├── sustainability/
├── annual/
├── interim/
├── consolidated/
├── public-sector/
├── personal/
├── household/
├── community/
└── custom/
```

Report definitions should be extensible without modifying the core generation lifecycle.

### PART LXI — BOOK PROFILES

### 79\. Book capability integration

```text
reporting/profiles/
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
├── npo/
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

Adding a Book type shall require an appropriate reporting capability profile, not a rewrite of Reporting.

### PART LXII — LEGACY MIGRATION

### 80\. Existing persistent record kinds

The inspected source uses these existing record kinds:

| Existing record     | Proposed destination                        |
| ------------------- | ------------------------------------------- |
| REPORT_TEMPLATE     | Versioned template registry                 |
| REPORT_SCHEDULE     | Durable report schedule definitions         |
| GENERATED_REPORT    | Report instance and generation history      |
| DISTRIBUTION_LIST   | Authorised recipient groups                 |
| REPORT_SUBSCRIPTION | Report subscription lifecycle               |
| DISTRIBUTION_LOG    | Distribution attempts and delivery evidence |

Existing generated and delivered statuses must not automatically be treated as evidence that a real report was generated or transmitted.

### 81\. Migration structure

```text
src/migration/
├── mod.rs
├── legacy_report_request.rs
├── legacy_report_identifier.rs
├── legacy_report_template.rs
├── legacy_report_schedule.rs
├── legacy_generated_report.rs
├── legacy_dashboard.rs
├── legacy_widget.rs
├── legacy_distribution_list.rs
├── legacy_subscription.rs
├── legacy_distribution_log.rs
├── legacy_placeholder_url.rs
├── legacy_generated_status.rs
├── legacy_delivered_status.rs
├── legacy_sent_status.rs
├── legacy_timestamp.rs
├── legacy_report_type.rs
├── legacy_frequency.rs
├── legacy_recipient_reference.rs
├── legacy_artifact_reconciliation.rs
├── migration_validation.rs
└── migration_receipt.rs
```

### 82\. Compatibility structure

```text
src/compatibility/
├── mod.rs
├── legacy_reports_exports.rs
├── legacy_automation_exports.rs
├── legacy_dashboards_exports.rs
├── legacy_distribution_exports.rs
├── legacy_commands.rs
├── legacy_responses.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

### 83\. Existing public function migration

| Existing function         | Proposed destination                   |
| ------------------------- | -------------------------------------- |
| generate_report()         | Authorised report generation lifecycle |
| schedule_report()         | Durable scheduler registration         |
| widgets_for()             | Dashboard profile registry             |
| load_dashboard()          | Snapshot-consistent dashboard loading  |
| create_custom_dashboard() | Validated dashboard builder            |
| create_template()         | Versioned template registry            |
| list_templates()          | Authorised template queries            |
| create_schedule()         | Schedule registration                  |
| list_schedules()          | Schedule queries                       |
| run_report()              | Actual report execution                |
| list_generated_reports()  | Report history                         |
| pause_schedule()          | Schedule lifecycle                     |
| resume_schedule()         | Schedule lifecycle                     |
| create_list()             | Distribution recipient groups          |
| list_lists()              | Recipient group queries                |
| create_subscription()     | Subscription registration              |
| list_subscriptions()      | Subscription queries                   |
| distribute_report()       | Authorised delivery workflow           |
| list_logs()               | Delivery history and evidence          |

Existing public interfaces shall be migrated carefully after their consumers have been inspected.

### PART LXIII — TESTING AND VERIFICATION

### 84\. Test directory

```text
reporting/tests/
├── conformance/
├── integration/
├── registry/
├── definitions/
├── sources/
├── query_planning/
├── dimensions/
├── measures/
├── temporal/
├── snapshots/
├── reports/
├── financial/
├── management/
├── operational/
├── public_sector/
├── consolidated/
├── regulatory/
├── sustainability/
├── dashboards/
├── widgets/
├── builder/
├── templates/
├── automation/
├── scheduling/
├── distribution/
├── publication/
├── artifacts/
├── structured/
├── continuous/
├── traceability/
├── validation/
├── quality/
├── approvals/
├── revisions/
├── localisation/
├── currency/
├── security/
├── privacy/
├── offline/
├── distributed/
├── concurrency/
├── recovery/
├── property/
├── fault_injection/
├── migration/
├── compatibility/
└── scale/
```

### 85\. Benchmarks

```text
reporting/benches/
├── definition_compilation.rs
├── source_resolution.rs
├── report_query_planning.rs
├── snapshot_acquisition.rs
├── financial_report_generation.rs
├── historical_report_generation.rs
├── dashboard_loading.rs
├── incremental_dashboard_refresh.rs
├── multidimensional_report.rs
├── bulk_report_generation.rs
├── consolidated_report_generation.rs
├── streaming_report.rs
├── concurrent_report_generation.rs
├── distribution_workload.rs
└── report_projection_rebuild.rs
```

### 86\. Mandatory acceptance criteria

| Scenario                              | Required outcome                      |
| ------------------------------------- | ------------------------------------- |
| Report generation without source data | Explicit incomplete or failed state   |
| Missing financial amount              | Not silently converted to zero        |
| Invalid reporting period              | Rejected                              |
| Unknown report definition             | Explicit resolution failure           |
| Unknown dashboard type                | No unrelated fallback                 |
| Caller-supplied fake KPI              | Not accepted as authoritative         |
| Two requests in the same minute       | Distinct identities where appropriate |
| Missing report template               | Explicit dependency failure           |
| Concurrent schedule execution         | No duplicate logical occurrence       |
| Report generation retry               | Idempotent outcome                    |
| Failed document rendering             | No false artifact reference           |
| Report with recipients                | Not automatically delivered           |
| Failed external transmission          | No false sent status                  |
| Uncertain transmission                | Explicit uncertain state              |
| Cross-Book access                     | Prevented unless authorised           |
| Revoked scheduled permissions         | Execution blocked or reauthorised     |
| Inconsistent source snapshots         | Explicit inconsistency                |
| Historical report reproduction        | Original versions preserved           |
| Backdated transaction                 | Correct restatement semantics         |
| Currency mismatch                     | No invalid aggregation                |
| More than 500 records                 | No silent truncation                  |
| Power interruption                    | Recoverable execution                 |
| Distributed source unavailable        | Explicit partial result               |
| Offline local reporting               | Supported                             |
| Unauthorised drill-through            | Prevented                             |
| Ledger mutation through reporting     | Prohibited                            |
| Unsafe Rust                           | Prohibited                            |

### PART LXIV — FUNDAMENTAL GUARANTEES

### 87\. Engineering characteristics

| Guarantee       | Reporting interpretation                                            |
| --------------- | ------------------------------------------------------------------- |
| Atomicity       | Related report state transitions remain consistent                  |
| Consistency     | Financial information comes from compatible authoritative snapshots |
| Isolation       | Organisations and concurrent workloads remain protected             |
| Durability      | Committed report records survive failure                            |
| Immutability    | Published revisions remain historically traceable                   |
| Determinism     | Identical inputs and versions reproduce equivalent semantic results |
| Idempotency     | Repeated requests do not duplicate logical effects                  |
| Traceability    | Report figures link to authoritative evidence                       |
| Recoverability  | Interrupted operations resume or reconcile safely                   |
| Confidentiality | Protected information remains restricted                            |
| Availability    | Reporting adapts to local and distributed environments              |
| Sovereignty     | Organisations retain control over their reporting information       |
| Reproducibility | Historical reports can be independently reconstructed               |
| Extensibility   | New report definitions do not require engine rewrites               |

### PART LXV — DOCUMENTATION

### 88\. Documentation structure

```text
reporting/docs/
├── architecture/
│   ├── overview.md
│   ├── domain-boundaries.md
│   ├── report-definition-model.md
│   ├── report-generation-model.md
│   ├── authoritative-data-sources.md
│   ├── temporal-reporting.md
│   ├── snapshot-consistency.md
│   ├── financial-reporting.md
│   ├── dashboard-architecture.md
│   ├── continuous-reporting.md
│   ├── scheduling-model.md
│   ├── distribution-model.md
│   ├── publication-model.md
│   ├── structured-reporting.md
│   ├── report-validation.md
│   ├── report-reproduction.md
│   ├── monetary-precision.md
│   ├── security-model.md
│   ├── offline-reporting.md
│   └── distributed-reporting.md
│
├── subsystems/
├── files/
├── contracts/
├── definitions/
├── templates/
├── policies/
├── standards/
├── migration/
├── operations/
└── verification/
```

### 89\. Independent per-file design contracts

Every implementation file shall have a corresponding design contract covering:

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
REPORTING_INVARIANTS
FINANCIAL_INVARIANTS
SNAPSHOT_REQUIREMENTS
SECURITY_REQUIREMENTS
PRIVACY_REQUIREMENTS
CONCURRENCY
RESOURCE_REQUIREMENTS
FAILURE_SEMANTICS
RECOVERY
COMPATIBILITY
IMPLEMENTATION_REQUIREMENTS
VERIFICATION_REQUIREMENTS
FREEZE_CRITERIA
```

No empty placeholder implementation shall be accepted.

### PART LXVI — CONSOLIDATED TARGET STRUCTURE

### 90\. Complete proposed Reporting crate

```text
rust/crates/domains/reporting/
├── Cargo.toml
├── AGENTS.md
├── README.md
├── REPORTING-DESIGN.md
├── CHANGELOG.md
│
├── contracts/
├── schemas/
├── definitions/
├── templates/
├── profiles/
├── policies/
├── taxonomies/
├── standards/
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
│   ├── definitions/
│   ├── sources/
│   ├── query_planning/
│   ├── dimensions/
│   ├── measures/
│   ├── temporal/
│   ├── snapshots/
│   ├── reports/
│   ├── financial/
│   ├── management/
│   ├── operational/
│   ├── treasury/
│   ├── risk/
│   ├── projects/
│   ├── funds/
│   ├── public_sector/
│   ├── personal/
│   ├── household/
│   ├── community/
│   ├── consolidated/
│   ├── regulatory/
│   ├── tax/
│   ├── sustainability/
│   ├── annual/
│   ├── interim/
│   ├── dashboards/
│   ├── widgets/
│   ├── builder/
│   ├── templates/
│   ├── automation/
│   ├── scheduling/
│   ├── distribution/
│   ├── publication/
│   ├── artifacts/
│   ├── structured/
│   ├── comparative/
│   ├── continuous/
│   ├── traceability/
│   ├── validation/
│   ├── quality/
│   ├── approvals/
│   ├── certification/
│   ├── revisions/
│   ├── localisation/
│   ├── currency/
│   ├── narratives/
│   ├── signals/
│   ├── security/
│   ├── privacy/
│   ├── offline/
│   ├── distributed/
│   ├── concurrency/
│   ├── recovery/
│   ├── cache/
│   ├── projections/
│   ├── workloads/
│   ├── events/
│   ├── audit/
│   ├── verification/
│   ├── policies/
│   ├── migration/
│   └── compatibility/
│
├── tests/
├── benches/
└── examples/
```

These directories describe logical responsibilities. Shared lifecycle logic, report composition, source bindings and validation must be reused across report families rather than independently implemented in each directory.

### PART LXVII — IMPLEMENTATION ROADMAP

### 91\. Dependency-first implementation

* Repository reconciliation — Inspect all consumers, reporting calculations, accounting contracts, database definitions and governance documents.

* Correct existing false statuses — Remove placeholder generation, fabricated dashboard values and unsupported delivery claims.

* Foundation — Establish typed report identities, contexts, definitions and outcomes.

* Authoritative source integration — Connect Ledger, Accounting and domain data contracts.

* Snapshot consistency — Establish reproducible temporal and financial snapshots.

* Report definition registry — Replace fixed report classifications with extensible definitions.

* Generation engine — Implement actual report composition and validation.

* Financial reporting — Produce genuine financial statements from authoritative accounting results.

* Dashboards — Replace fixed zero figures with authorised source bindings.

* Continuous reporting — Implement incremental report refresh and freshness evidence.

* Document integration — Produce actual report artifacts through authoritative rendering providers.

* Automation — Connect schedules to durable Runtime execution.

* Distribution — Implement real delivery workflows and transport receipts.

* Advanced reporting — Implement regulatory, consolidated, public-sector and sustainability report composition.

* Security and resilience — Verify offline, federated, concurrent and recoverable reporting.

* Migration — Preserve legacy records without legitimising unsupported historical statuses.

* Production assurance — Complete independent file contracts, conformance testing and scalability benchmarks.

* D4 assessment — Freeze the design only after all implementation-readiness requirements are satisfied.

### PART LXVIII — ULTIMATE CAPABILITIES

### 92\. Target reporting characteristics

Universal reporting

Continuous financial statements

Real-time dashboards

Historical reporting

As-of reporting

Comparative reporting

Custom reports

Custom dashboards

Financial statements

Management reporting

Operational reporting

Personal reporting

Household reporting

Community reporting

Government reporting

Consolidated reporting

Regulatory reporting

Tax reporting

ESG reporting

Annual reports

Interim reports

Fund reporting

Project reporting

XBRL integration

Multidimensional reports

Drill-down

Drill-through

Automated reports

Scheduled reports

Event-driven reports

Report subscriptions

Secure distribution

Report publication

Report approvals

Report certification

Historical revisions

Independent verification

Financial traceability

Exact monetary arithmetic

Multi-currency

Multilingual

Multi-jurisdiction

Offline-first

Self-hostable

Distributed

Federated

Sovereign

Streaming

Resource-adaptive

Concurrent

Idempotent

Recoverable

Privacy-first

Zero-trust integration

Safe Rust

Extensible definitions

These are target capabilities, not claims about the existing implementation.

### PART LXIX — FINAL ARCHITECTURAL BOUNDARIES

### 93\. Responsibility summary

| Question                                    | Authoritative component                           |
| ------------------------------------------- | ------------------------------------------------- |
| What financial transactions occurred?       | Ledger Core                                       |
| What is the committed balance?              | Ledger Core                                       |
| How should a transaction be recognised?     | Accounting                                        |
| What belongs in a financial statement line? | Accounting                                        |
| How is a financial ratio calculated?        | Calculations                                      |
| What analytical conclusions are supported?  | Analytics and Intelligence                        |
| Which report should be generated?           | Reporting                                         |
| Which sources should the report consume?    | Reporting definitions and authoritative contracts |
| How should report sections be composed?     | Reporting                                         |
| Which snapshot does the report represent?   | Reporting with authoritative source bindings      |
| When should a report run?                   | Reporting schedule definition                     |
| Who executes the scheduled workload?        | Runtime                                           |
| How is the report rendered into PDF?        | Documents                                         |
| Who may receive the report?                 | Reporting with Security and Access Control        |
| Was the report delivered?                   | Authoritative transport evidence                  |
| Who independently audits the report?        | Audit and authorised auditors                     |

The essential architectural principle is:

Ledger Core owns financial truth. Accounting owns financial meaning. Calculations owns mathematical results. Reporting owns the composition, lifecycle and controlled communication of those results.

### PART LXX — FINAL REPOSITORY ASSESSMENT

### 94\. Verification status

| Requirement                                   | Status                               |
| --------------------------------------------- | ------------------------------------ |
| Existing Reporting directory                  | Verified                             |
| Existing package manifest                     | Inspected                            |
| Existing lib.rs                               | Inspected                            |
| Existing reports.rs                           | Inspected                            |
| Existing dashboards.rs                        | Inspected                            |
| Existing automation.rs production functions   | Inspected, with retrieval truncation |
| Existing distribution.rs production functions | Inspected                            |
| Reporting Calculations directory              | Verified                             |
| Accounting directory                          | Verified                             |
| Analytics directory                           | Verified                             |
| Ledger Core directory                         | Verified                             |
| Existing placeholder behaviour                | Confirmed                            |
| Expanded architecture                         | Specified                            |
| Complete cross-crate contract reconciliation  | Outstanding                          |
| Independent per-file contracts                | Outstanding                          |
| Implementation                                | Not performed                        |
| Compilation and testing                       | Not performed                        |
| D4 readiness freeze                           | Outstanding                          |

### 95\. Final recommendation

Retain and strengthen the existing Reporting crate at its current location.

```text
rust/crates/
├── common/
│
├── calculations/
│   └── reporting/
│       └── Reporting mathematics
│
├── kernel/
│   ├── ledger-core/
│   │   └── Authoritative financial truth
│   └── ledger-services/
│       └── Ledger integration
│
└── domains/
    ├── accounting/
    │   └── Financial recognition and measurement
    ├── analytics/
    │   └── Analytical models and benchmarking
    └── reporting/
        └── Universal reporting infrastructure
```

Reporting should become the principal information delivery layer of Vimbai, making authoritative financial and operational information accessible without requiring users to understand the underlying complexity.

The most urgent priority is to make existing reports and dashboards genuinely functional. Currently, important services return placeholder report URLs, empty or zero-valued dashboards and unsupported generation or delivery statuses.

I inspected the actual repository at commit `c65aa870311647b3a755494224898b54a9c720a0`. However, I have not exhaustively inspected every neighbouring implementation, database definition, API consumer, test body or repository governance document. Part of the automation source retrieval was truncated. The proposed directory allocation therefore requires further cross-crate reconciliation before D4.

Once implemented and verified, Vimbai Reporting should allow users to obtain meaningful, secure and independently verifiable reports at any time, from a single offline personal Book to globally distributed institutions, without duplicating Ledger Core, Accounting or Reporting Calculations.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 100 reconciliation.** Do not promote heuristic scores or valuation/profit parity results to audit assurance, posted effects or verified operational facts. See [xtask companion coverage](../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).

**Batch 099 reconciliation.** Do not promote heuristic scores or valuation/profit parity results to audit assurance, posted effects or verified operational facts. See [xtask companion coverage](../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).

**Batch 098 reconciliation.** Do not promote heuristic scores or valuation/profit parity results to audit assurance, posted effects or verified operational facts. See [xtask companion coverage](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).

**Batch 097 reconciliation.** Do not promote heuristic scores or valuation/profit parity results to audit assurance, posted effects or verified operational facts. See [xtask companion coverage](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

**Batch 096 reconciliation.** Do not promote heuristic scores or valuation/profit parity results to audit assurance, posted effects or verified operational facts. See [xtask companion coverage](../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).

**Batch 092 implementation handoff reconciliation.** Scope statements and derive actual open amounts from comparable exact journal cuts. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 091 implementation handoff reconciliation.** Report business expenses, owner financing classification and cash separately under access policy and same-cut evidence. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 090 implementation handoff reconciliation.** Publish USD3.67 successor margin only on comparable qualified corrections; preserve original USD6.59. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Render gross-margin amount only at comparable qualified posted cuts, never as net profit. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Do not use DraftAccepted, HTTP status or numerical agreement as evidence of Posted. See [operation contracts](../../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 085 implementation handoff reconciliation.** Treat local capture, transport acceptance and posted financial effect as distinct measures. See [operation contracts](../../../../review/BATCH-085-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-085-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 083 implementation handoff reconciliation.** Keep observed reading, work status, cost qualification and accounting outcome separate in a pinned view. See [operation contracts](../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** Total cost, member settlement and outstanding balances use separate indicators and same-cut evidence. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Report scheduled remaining and same-cut posted carrying value as separate evidence classes. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Separate interim actual movement from expected result and pin the period and journal cut. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** A paged expense summary is not a completeness or settlement assertion. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 078 implementation handoff reconciliation.** Report evidence class and scope with every displayed or exported cash value. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Scope exported data to an explicit cut and permitted relationships; an export is neither the full Book nor a regenerated certified report. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Separate dispatched, accepted, unresolved, returned, billable candidate, issued, paid and posted fields at explicit cuts. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Report due commitments, actual matched payments and posted carrying balances at named cuts; distinguish analytical projections. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Show gross, net, posted allowance, estimated allowance, write-off and recovery separately at named compatible cuts. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Summarize known balance, completeness, reconciled status and posting separately under immutable cuts. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Show owned and consigned quantities, gross receipt, owner obligation and earned amount separately at compatible cuts. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Keep native legs, qualified functional bridge, itemized fees and posted status separately visible on named cuts. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Show physical quantities, policy-equivalent units, allocated valuation and Ledger status separately at qualified cuts. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Distinguish next due estimate, pending backlog, durable draft, issued and delivered; do not infer outcome from active schedule/status. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Show original deposit, application and refund on their own cut; track available credit, AR, net observed cash and earned revenue independently. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Publish gross member values and scoped group-only elimination as distinct records; mismatched cuts remain qualified incomplete. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Show pledged, independently received, attributed, held, eligible used and remaining restricted as distinct scoped measures. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** Expose original and adjusted valuation cuts separately; no recalculation silently changes issued COGS or physical stock. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Opening summary and historical original reports stay independently reproducible; cutover requires exact controls, not summed historical cash. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Distinguish requested, rendered, reviewed, issued, withdrawn and corrected report; issued bytes and meaning are immutable. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Render held-for-sale, retired, measured, posted and received as distinct observations at named cuts. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Separate original, corrected and paid views by snapshot and owner evidence; gross-to-net equality alone is not financial completion. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Show exact amounts with currency role and cut; distinguish candidate realized difference, recorded gain or loss and unapplied valuation. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Report exact budget authority, held, actual and available at one source cut; issued report and accounting evidence remain independent. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** Preserve original gross, tender and provider payout, then show later principal, fee, matched debit and possible recovery as separately scoped measures. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Report separate gross sales, actual qualified cash, provider captures, explicitly itemized fees, expected net and separately confirmed bank receipts; do not add them as separate sales. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Display the gross bill, exact consumed capacities by type, residual, distinct cash flows, disputes and posting status at reproducible owner cuts. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Recognize as-of measures separately and distinguish fulfilled stock slice from delivery, journal and report publishing evidence. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Show source, transit and exact destination classifications under a shared qualified cut with no double count. Do not use latest snapshot as fallback for qualified history. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Display observed variance, applied stock effect, valued effect and recognized journal using separately qualified coverage and historic cutoff references. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Net sales, recognized COGS and cash outflows align explicit cuts independently. Report-shaped responses are not artifact evidence. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Distinguish a historical report reference from metered artifact bytes and current release authority. Restore cannot create a report job or replay old dispatch. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Freeze the owner cut and publication revision. Legacy generated/active responses do not establish byte custody or execution of a scheduled task. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Pinned facade describes generate/schedule without durable artifact or scheduled task. Preserve response compatibility but qualify actual Report/Document effects separately. Restatement appends an approved successor, keeping the original report/cut. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 042 reconciliation.** Added 20 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Legacy report-shaped responses, render confirmations or schedule acknowledgments do not independently prove durable report creation or execution. Preserve response compatibility without upgrading its authority. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.

**Batch 104 reconciliation.** Distinguish generation, immutable publication, delivery and regulatory acknowledgment. Bind publication to the approved source cut, manifest and actual bytes. See [depth review](../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the design for report editions, completeness, publication eligibility and delivery status.

# Does not own

This file does not own numerical methods, posting, policy grants or object storage.

# Invariants

Observed pinned source `rust/crates/domains/reporting/src/reports.rs:65` (`pub fn generate_report(payload: &Value) -> Result<Value, StoreError> {`): The legacy report generation entry point returns a response independently of schedule and distribution records.

Revision 76 source evidence: Pinned source rust/crates/domains/reporting/REPORTING-DESIGN.md (blob 8f2ddade9300866c859edf346910ebaabbdc39e0): Pinned master separates generation, publication, distribution, approvals, and retained restatements.

Required behavior: Make authorizations and exact artifact proof independently verifiable without fabricating Accounting or provider evidence.

Revision 54 source observation at 2187ba166dcc (blob 8f2ddade9300866c859edf346910ebaabbdc39e0): The crate has separate legacy report, automation and distribution modules.

Proposed protected behavior: An approved edition binds signed-off facts and byte digest; each destination needs separate delivery permission and receipt.

Revision 53 source observation at 2187ba166dcc (blob 8f2ddade9300866c859edf346910ebaabbdc39e0): Report domain separates template, run, artifact and distribution records.

Proposed protected behavior: Pin disclosure coverage and artifact bytes independently of approval, issue and actual delivery.

Revision 42 source observation at 2187ba166dcc (blob 8f2ddade9300866c859edf346910ebaabbdc39e0): Reporting includes independent dashboard, automation, distribution and placeholder report paths.

Proposed protected behavior: Version qualified input generations and distinguish computed, rendered, approved, published, delivery-attempted and confirmed.

Revision 37 source observation at 2187ba166dcc (blob 8f2ddade9300866c859edf346910ebaabbdc39e0): Protected statutory controls and Treasury cuts are separate from the report layer; retained reporting master remains in place.

Proposed protected behavior: Build report from complete scope, versioned classifications and individually qualified owners' cuts. Keep corrected editions linked without rewriting original distribution evidence.

Current scope and qualified owner evidence are required before protected effects. History and independent authorities are not replaced by descriptive statuses.

Reconciliation rule: Distinguish report request, immutable result edition, independently observed artifact, approval and delivery in owner architecture.

# Integration

```text
authorized source cuts and treatment
   ↓
report composition and edition
   ↓
Documents and approved recipient delivery
```

# Scalability

No semantic limit is imposed on the legitimate number of scoped records or operations supported by this design. Bound working-set size, staged bytes and concurrent tasks by explicit policy; unfinished work has an incomplete state.

# Determinism

Bind version, exact inputs and stable operation identity before effects; resolve equivalent retries to the original qualified result.

# Resource safety

Use bounded, restartable work. Clean up temporary state without deleting committed evidence; do not emit sensitive bytes in logs.

# Errors

Separate refusal, conflict, incomplete evidence and unknown outcome. Preserve existing caller compatibility and do not infer commit from timeout.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

Protected representation: Report includes publication status, basis, currency partitions or qualifying FX, member scope and explicit missing coverage.

Use the declared versioned owner formats. Keep stable IDs, exact typed values and immutable evidence references; a projection is not a replacement for originals.

# Testing

File-specific proposed acceptance (NotRun): Given synthetic report request R with placeholder response and no bytes, preserve request and draft metadata only; no artifact, release or delivery receipt is asserted.

Proposed acceptance IDs ASX08, ASX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs GCX05, GCX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AR08, AR13, AR14, AR15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PF08, PF09, PF10, PF13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Use the detailed acceptance and compatibility cases below. Observe owner state independently and include one realistic refusal. Proposed cases remain NotRun.

AR76-02 (NotRun): Two snapshots combine assets at 10:00 and liabilities at 10:05. Expected: Block qualified point-in-time statement or label mixed-cut partial view; record both cuts and missing compatible source. AR76-09 (NotRun): A generated report is reviewed, changes before approval, and publication is attempted. Expected: Old review/approval cannot authorize changed content. Keep generated, approved, published and independent assurance separate. AR76-10 (NotRun): A send targets two authorised recipients and provider confirms only one, with second reply unknown. Expected: Record exact individual outcomes. No complete delivery claim, and retries reconcile original request before re-sending. AR76-11 (NotRun): An issued report gets a source correction after period close. Expected: Create linked restatement with reason, rebased evidence and independent approval. Original edition and receipts remain readable.


---

[Original pinned companion retained verbatim above.]
---

## Revision 13: report edition, publication and delivery

**Repository compatibility.** The [legacy generate and schedule helpers](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/reporting/src/reports.rs#L65) return placeholders; preserve their existing output shape and never infer an artifact or active schedule from them. The [automation path](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/reporting/src/automation.rs#L272) records a Book-scoped run and labels addressed output delivered. That is a stored run, not transport confirmation. The [distribution record](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/reporting/src/distribution.rs#L240) preserves recipient history, not proof of receipt. Preserve historical labels as legacy observations; do not silently reinterpret them as verified publication or delivery.

**Request.** The prospective composition command binds a report type/revision, authoritative tenant/Book perimeter, exact cutoff, period and calendar version, basis/currency, scope of intended disclosure, selected template, evidence requirements and original operation identity. A group perimeter includes an explicit authorized list of member Books and separate source cut proofs; equal amounts or a common representative do not qualify a member. Resource budgets are explicit; if any page or member is absent, mark Incomplete with a reason visible only to authorized reviewers. Never aggregate unlike currencies without a versioned approved conversion basis. No report operation posts or adjusts a journal.

| Transition | Authorized effect and independent check |
|---|---|
| Planned to Generated | Freeze the logical snapshot and evidence digest. Generate once per scoped original key with matching input digest; changed input conflicts. Record source coverage and ordered missing-source reasons. An incomplete projection cannot advance as Final. |
| Generated to Approved | A separately qualified reviewer binds approval to exact edition, source evidence digest, approved disclosure policy revision and permitted audience class. Changing any bound field creates a new candidate. |
| Approved to Published | Documents stages and verifies projected artifact bytes and media type; Reporting records immutable edition, byte digest and owner receipt after rechecking current policy and scope. If record and storage cannot share a transaction, leave unlinked staging private until qualified commit, and resume by original key. |
| Published to Delivery pending | A separately authorized recipient decision per audience binds edition digest, delivery channel and current recipient identity. Freeze exact scope; do not derive recipients from old delivery logs. |
| Delivery pending to Accepted or Unknown | Use a stable per-recipient attempt identity; qualify downstream acceptance separately, without claiming the recipient opened it. Loss after send is Unknown; look up that attempt by ID and do not blindly send a second copy. A revoked channel or recipient permission stops later attempts. |
| Superseded | Retain the original issued edition and access rules. A later correction requires independent source basis and new approval; do not silently replace bytes, generate a duplicate financial effect or widen readership. |

A scope revocation may block future retrieval without erasing owner history. Public or irreversible export already in another party's custody cannot be remotely recalled by revoking a local link; distinguish future access from past disclosure. For rendition rules see [Documents](../../platform/documents/VIMBAI-DOCUMENTS-DESIGN.md); for request, generation, retrieval and release checks see [access policy](../../platform/access-control/ACCESS-CONTROL-CONTRACT.md) and [Book acceptance](../../platform/books/PROFILE-ACCEPTANCE.md).


---

## Revision 42: verified report lifecycle

**Inputs.** Request binds target Book, audience, source cut and owner receipts, template and measurement revisions, inclusion policy, unit/currency and artifact schema. Results use explicit Computed(value), ComputedEmpty, NotComputed, Incomplete, Withheld or Failed classes. A computed zero requires complete inputs and verified arithmetic; the nil dashboard layout, sample receipt URL, static rating and placeholder schedule remain compatibility only. Keep issuance cut and subsequent correction as distinct editions; late measurements cannot mutate previously issued bytes.

**Boundaries.** Calculation produces candidate, rendering emits an identified artifact digest and media type, approval binds the exact digest, publication commits the active version under authorized audience, and delivery submits to a known channel under revalidated permission. Filing receipt needs independent authority; taxonomy check alone is not filing. Use edition- and recipient-scoped stable effect identities and atomic owner receipts. Retries resolve Unknown under original key. Do not re-send from a new identity when response is lost. A channel accepting bytes is separate from recipient readback. Keep approved projection and delivery history independent of future template edits. Prevent caches and queued sends from bypassing current scope. AR08, AR10 and AR13–AR16 are proposed fixtures.


### Revision 76: Qualified query and report evidence

Pinned source rust/crates/domains/reporting/REPORTING-DESIGN.md (blob 8f2ddade9300866c859edf346910ebaabbdc39e0): Pinned master separates generation, publication, distribution, approvals, and retained restatements.

Proposed: Make authorizations and exact artifact proof independently verifiable without fabricating Accounting or provider evidence.

Acceptance: AR76-02 (NotRun): Two snapshots combine assets at 10:00 and liabilities at 10:05. Expected: Block qualified point-in-time statement or label mixed-cut partial view; record both cuts and missing compatible source. AR76-09 (NotRun): A generated report is reviewed, changes before approval, and publication is attempted. Expected: Old review/approval cannot authorize changed content. Keep generated, approved, published and independent assurance separate. AR76-10 (NotRun): A send targets two authorised recipients and provider confirms only one, with second reply unknown. Expected: Record exact individual outcomes. No complete delivery claim, and retries reconcile original request before re-sending. AR76-11 (NotRun): An issued report gets a source correction after period close. Expected: Create linked restatement with reason, rebased evidence and independent approval. Original edition and receipts remain readable.

### Revision 76: Reproducible report editions and truthful delivery

Request identity binds authorized target audience, Book scope, report definition and template version, exact source cut and material request digest. A compatible snapshot requires the authoritative owners' exact cuts or explicit report limitations; a mixed 10:00/10:05 cut cannot pass as a single reconciled 10:00 statement. Keep amount basis and currency independently typed, and render a missing result as missing.

Store the durable edition and actual artifact digest separately from generation attempts. Bind review and approval to exact edition, disclosed fields, requested audience and version. Publication records a distinct authoritative release event, and distribution is independently evidenced per recipient. The legacy sent log is not a provider confirmation; on lost reply, query original owner operation and exact artifact or delivery reference before resending. Current auth gates apply at data access, issuance, public/private publication, retrieval and drill-through. A user authorized to see aggregate does not automatically get every underlying receipt or private input.

A source correction may create a linked restatement with newly qualified Accounting evidence and approved exact revision; preserve prior report bytes, disclosure decisions and receipts. Offline cached reads remain historical or provisional as applicable, not new issuance or regulator acceptance. Budget exhaustion and interrupted rendering retain explicit partial work, unable to qualify generated until exact durable output exists.

## Rev155: Reporting file-level implementation readiness

The pinned map contains 1,304 Rust paths. This overlay adds 1,197 colocated contracts for the selected scope and preserves original source and design content. [Acceptance and compatibility](REPORTING-ACCEPTANCE-155.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
