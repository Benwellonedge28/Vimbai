Worked for 46s

### VIMBAI — Universal Regulatory Compliance, Governance, Obligations and Conformance Infrastructure

### COMPLIANCE-DESIGN.md

| Property                | Specification                                                        |
| ----------------------- | -------------------------------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                                               |
| Crate directory         | rust/crates/domains/compliance/                                      |
| Architecture layer      | Domain                                                               |
| Implementation language | Safe Rust                                                            |
| Target design readiness | D4                                                                   |
| Design approach         | Expand and strengthen the existing crate                             |
| Deployment              | Offline-first, self-hosted, cloud, distributed and federated         |
| Intended scale          | Individuals to sovereign governments and international organisations |
| Jurisdiction coverage   | Global and extensible                                                |
| Compliance processing   | Continuous                                                           |
| Design status           | Proposed architectural expansion                                     |

### 1\. Actual repository inspection

I have accessed the actual Vimbai repository through the Repository Manager.

The inspection is pinned to commit:

```text
680ad5002d60793c0eb314353905c4f0f3be9f0e
```

[View the existing Compliance crate at this commit](https://github.com/Benwellonedge28/Vimbai/tree/680ad5002d60793c0eb314353905c4f0f3be9f0e/rust/crates/domains/compliance?utm_source=chatgpt.com).

### 1.1 Verified existing directory structure

```text
rust/crates/domains/compliance/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── privacy.rs
    ├── regulation.rs
    ├── risks.rs
    └── sox.rs
```

| Existing file | Size         |
| ------------- | ------------ |
| Cargo.toml    | 382 bytes    |
| lib.rs        | 1,097 bytes  |
| privacy.rs    | 15,158 bytes |
| regulation.rs | 15,615 bytes |
| risks.rs      | 16,267 bytes |
| sox.rs        | 21,402 bytes |
| Total         | 69,921 bytes |

The Compliance crate already exists and contains substantial source code.

There is no `COMPLIANCE-DESIGN.md` in the inspected directory.

The existing implementation shall be expanded rather than replaced by a separate Compliance V2 crate.

### 1.2 Verified package identity

```toml
[package]
name = "vimbai_service_compliance"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
description = "Compliance services: the SOX controls a Book tests and the risks it carries."

[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing package identity, `vimbai_service_compliance`, shall be retained.

The current `lib.rs` already enforces:

```rust
#![forbid(unsafe_code)]

pub mod privacy;
pub mod regulation;
pub mod risks;
pub mod sox;
```

The crate currently provides four services:

| Service    | Existing responsibility                             |
| ---------- | --------------------------------------------------- |
| Privacy    | Data subject requests and consent records           |
| Regulation | Regulatory registers and compliance dashboards      |
| Risks      | Risk registers, likelihood and impact scoring       |
| SOX        | Internal controls, control testing and deficiencies |

The existing Risk service requires particular architectural reconciliation because Vimbai's separate Risk domain is intended to own enterprise risk assessment.

Compliance shall retain compliance-specific exposure and regulatory risk references, but it shall not maintain a competing enterprise risk engine.

### 1.3 Verified existing weaknesses

| Source        | Existing behaviour                                        | Required correction                                  |
| ------------- | --------------------------------------------------------- | ---------------------------------------------------- |
| privacy.rs    | Only four recognised request types                        | Extensible jurisdiction-specific rights              |
| privacy.rs    | Status updates can erase existing notes                   | Preserve amendment history                           |
| privacy.rs    | Consent identified by email and data type                 | Stable subject identity and purpose-specific consent |
| privacy.rs    | Caller-supplied timestamps accepted                       | Distinguish claimed and authoritative timestamps     |
| regulation.rs | No regulations produces 100% compliance                   | Report unassessed coverage instead                   |
| regulation.rs | Invalid status changes ignored while review date advances | Reject invalid transitions                           |
| regulation.rs | Missing regulatory risk defaults to medium                | Explicit unassessed risk                             |
| risks.rs      | Fixed risk scoring thresholds                             | Delegate to versioned Risk methodologies             |
| risks.rs      | Fixed retrieval limit of 500 records                      | Complete paginated retrieval                         |
| risks.rs      | Fixed risk categories                                     | Shared extensible classification                     |
| sox.rs        | Universal 10% control-test failure threshold              | Evidence-based testing criteria                      |
| sox.rs        | Universal 20% significant-deficiency threshold            | Contextual deficiency assessment                     |
| sox.rs        | Automatically generated remediation plan is TBD           | Explicit remediation-required state                  |
| sox.rs        | Missing test result defaults to pass                      | Explicit unassessed result                           |

Sources: [privacy.rs](https://github.com/Benwellonedge28/Vimbai/blob/680ad5002d60793c0eb314353905c4f0f3be9f0e/rust/crates/domains/compliance/src/privacy.rs?utm_source=chatgpt.com), [regulation.rs](https://github.com/Benwellonedge28/Vimbai/blob/680ad5002d60793c0eb314353905c4f0f3be9f0e/rust/crates/domains/compliance/src/regulation.rs?utm_source=chatgpt.com), [risks.rs](https://github.com/Benwellonedge28/Vimbai/blob/680ad5002d60793c0eb314353905c4f0f3be9f0e/rust/crates/domains/compliance/src/risks.rs?utm_source=chatgpt.com), [sox.rs](https://github.com/Benwellonedge28/Vimbai/blob/680ad5002d60793c0eb314353905c4f0f3be9f0e/rust/crates/domains/compliance/src/sox.rs?utm_source=chatgpt.com).

These are existing behaviours documented or implemented in the inspected source, rather than assumptions about missing functionality.

### 1.4 Additional verified architectural findings

I also inspected the existing Standards and Risk design documents and the actual Ledger Core public interface at the same repository commit.

| Component             | Verified finding                                                                                       |
| --------------------- | ------------------------------------------------------------------------------------------------------ |
| Common Standards      | Already designed to own standards registration, identification, versioning and historical preservation |
| Risk                  | Already designed to own enterprise risk assessment, measurement, mitigation and monitoring             |
| Ledger Core           | Owns double-entry validation, hash chains and reversal validation                                      |
| Compliance Privacy    | Supports physical deletion of privacy-request records                                                  |
| Compliance Regulation | Retrieves a maximum of 500 records before company filtering                                            |
| Compliance SOX        | Retrieves a maximum of 500 controls, tests and deficiencies per respective query                       |
| Compliance SOX        | Zero exceptions produces a pass even when the sample size is zero                                      |

The physical deletion of privacy requests requires reconciliation with applicable retention obligations, legal holds, privacy rights and evidence-preservation requirements.

The existing source establishes a useful foundation, but its legacy behaviours must not automatically become permanent institutional compliance rules.

### 2\. Institutional purpose

Vimbai Compliance shall become universal infrastructure for identifying, interpreting, registering, evaluating, monitoring and demonstrating applicable obligations across financial and non-financial activities.

It shall support individuals, households, communities, sole traders, companies, multinational corporations, financial institutions, insurance companies, pension funds, foundations, governments and international organisations.

Its capabilities shall include:

* Regulatory compliance.

* Statutory obligations.

* Financial reporting compliance.

* Internal controls.

* Corporate governance obligations.

* Data protection and privacy compliance.

* Financial crime compliance.

* Tax compliance monitoring.

* Employment and labour compliance.

* Environmental compliance.

* Contractual compliance.

* Licensing and permit obligations.

* Regulatory reporting.

* Compliance evidence management.

* Continuous compliance monitoring.

* Regulatory change management.

* Remediation and corrective actions.

* Cross-border compliance.

* Historical compliance reconstruction.

* Independent assurance integration.

* Explainable compliance intelligence.

Compliance shall operate continuously rather than only during annual audits or regulatory reporting periods.

It shall not require artificial intelligence to perform its fundamental responsibilities.

### 3\. Fundamental architectural separation

Compliance shall answer:

> What obligations apply, what must be done, whether sufficient evidence demonstrates fulfilment, and what corrective action remains outstanding.

| Component    | Fundamental responsibility                         |
| ------------ | -------------------------------------------------- |
| Compliance   | Applicable obligations and demonstrated fulfilment |
| Standards    | Authoritative standards references                 |
| Jurisdiction | Countries, territories and legal jurisdictions     |
| Risk         | Risk assessment and exposure                       |
| Security     | Authorisation and technical protection             |
| Audit        | Independent examination and assurance              |
| Accounting   | Financial recognition, measurement and reporting   |
| Ledger Core  | Financial recording integrity                      |
| Contracts    | Contractual terms, rights and obligations          |
| Automation   | Workflow execution                                 |
| Intelligence | Explainable recommendations                        |

Compliance shall not become another Accounting, Risk, Audit, Security or Ledger Core implementation.

### 4\. Universal compliance coverage

| Category       | Coverage                                              |
| -------------- | ----------------------------------------------------- |
| International  | International standards and treaties                  |
| Regional       | Regional economic and regulatory frameworks           |
| National       | National legislation and regulations                  |
| Subnational    | Provincial, state and municipal requirements          |
| Industry       | Sector-specific regulatory requirements               |
| Professional   | Professional obligations                              |
| Organisational | Internal policies and governance                      |
| Contractual    | Agreements and contractual commitments                |
| Financial      | Accounting and financial obligations                  |
| Technical      | Information technology and cybersecurity requirements |
| Environmental  | Environmental and sustainability obligations          |
| Individual     | Personal statutory obligations                        |
| Custom         | Independently registered compliance frameworks        |

No jurisdiction shall be permanently excluded.

However, global architectural support shall not be represented as complete legal coverage until the applicable rules have been sourced, interpreted, implemented and verified.

### 5\. Comprehensive expanded directory structure

### 5.1 Crate root

```text
rust/crates/domains/compliance/
├── Cargo.toml
├── README.md
├── COMPLIANCE-DESIGN.md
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

### 5.2 Main source architecture

```text
src/
├── lib.rs
├── error.rs
├── foundation/
├── context/
├── configuration/
├── regulation/
├── regulatory_authorities/
├── frameworks/
├── obligations/
├── applicability/
├── interpretation/
├── requirements/
├── rule_engine/
├── compliance_register/
├── compliance_profiles/
├── compliance_calendar/
├── assessments/
├── controls/
├── control_testing/
├── sox/
├── deficiencies/
├── findings/
├── remediation/
├── exceptions/
├── waivers/
├── governance/
├── policies/
├── procedures/
├── accountability/
├── risks/
├── regulatory_changes/
├── statutory/
├── financial/
├── financial_crime/
├── taxation/
├── privacy/
├── cybersecurity/
├── employment/
├── environmental/
├── consumer_protection/
├── contractual/
├── licensing/
├── procurement/
├── trade/
├── industry/
├── public_sector/
├── international/
├── third_party/
├── due_diligence/
├── declarations/
├── certifications/
├── attestations/
├── regulatory_reporting/
├── regulatory_submissions/
├── investigations/
├── incidents/
├── enforcement/
├── penalties/
├── disputes/
├── complaints/
├── whistleblowing/
├── training/
├── monitoring/
├── compliance_metrics/
├── dashboards/
├── notifications/
├── workflows/
├── evidence/
├── assurance/
├── integration/
├── economic_events/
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

All expanded structures below are proposed targets, not claims that these files already exist.

### 6\. Foundation

```text
src/foundation/
├── mod.rs
├── compliance_id.rs
├── regulation_reference.rs
├── requirement_id.rs
├── obligation_id.rs
├── assessment_id.rs
├── control_id.rs
├── control_test_id.rs
├── deficiency_id.rs
├── finding_id.rs
├── remediation_id.rs
├── exception_id.rs
├── evidence_reference.rs
├── submission_id.rs
├── compliance_scope.rs
├── compliance_status.rs
├── revision.rs
├── effective_time.rs
├── invariants.rs
└── extensions.rs
```

Responsibilities include stable identities, typed references, compliance-specific invariants and historical revisions.

Shared identity generation shall not be duplicated.

### 7\. Context and configuration

```text
src/context/
├── mod.rs
├── compliance_context.rs
├── book_context.rs
├── organisation_context.rs
├── jurisdiction_context.rs
├── industry_context.rs
├── regulatory_context.rs
├── operational_context.rs
├── reporting_context.rs
├── authority_context.rs
└── assessment_context.rs

src/configuration/
├── mod.rs
├── compliance_configuration.rs
├── framework_configuration.rs
├── applicability_configuration.rs
├── assessment_configuration.rs
├── control_configuration.rs
├── testing_configuration.rs
├── evidence_configuration.rs
├── remediation_configuration.rs
├── reporting_configuration.rs
├── retention_configuration.rs
├── resource_configuration.rs
├── configuration_validation.rs
└── configuration_revision.rs
```

No universal legal deadline, risk threshold, regulatory reporting period, monetary threshold or compliance score shall be hardcoded.

Applicable values shall originate from versioned legal requirements, organisational policies or authorised configuration.

### 8\. Regulatory infrastructure

Expand the existing `regulation.rs`.

```text
src/regulation/
├── mod.rs
├── regulation.rs
├── regulation_identity.rs
├── regulation_reference.rs
├── regulation_registry.rs
├── regulation_scope.rs
├── regulation_category.rs
├── regulation_version.rs
├── regulation_status.rs
├── regulation_relationship.rs
│
├── sources/
│   ├── mod.rs
│   ├── legislation_reference.rs
│   ├── regulatory_notice_reference.rs
│   ├── statutory_instrument_reference.rs
│   ├── treaty_reference.rs
│   ├── judicial_decision_reference.rs
│   └── official_publication_reference.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── proposed_regulation.rs
│   ├── enacted_regulation.rs
│   ├── effective_regulation.rs
│   ├── transitional_regulation.rs
│   ├── amended_regulation.rs
│   ├── repealed_regulation.rs
│   └── superseded_regulation.rs
│
└── queries/
    ├── mod.rs
    ├── regulation_query.rs
    ├── regulation_search.rs
    ├── regulation_filter.rs
    └── historical_regulation_query.rs
```

Common Standards shall own authoritative document and edition references.

Compliance shall own the operational obligations derived from those references.

### 9\. Regulatory authorities

```text
src/regulatory_authorities/
├── mod.rs
├── regulatory_authority_reference.rs
├── authority_mandate.rs
├── supervisory_scope.rs
├── authority_relationship.rs
├── reporting_authority.rs
├── licensing_authority.rs
├── enforcement_authority.rs
├── authority_contact_reference.rs
├── submission_endpoint_reference.rs
└── authority_provenance.rs
```

Compliance shall support multiple regulators supervising the same organisation.

Regulatory authority shall not be confused with internal Vimbai access authority.

### 10\. Compliance frameworks

```text
src/frameworks/
├── mod.rs
├── compliance_framework.rs
├── framework_reference.rs
├── framework_registry.rs
├── framework_version.rs
├── framework_profile.rs
├── framework_requirement_mapping.rs
├── framework_relationship.rs
├── framework_adoption.rs
├── framework_coverage.rs
│
├── categories/
│   ├── mod.rs
│   ├── financial_framework.rs
│   ├── privacy_framework.rs
│   ├── governance_framework.rs
│   ├── security_framework.rs
│   ├── environmental_framework.rs
│   ├── industry_framework.rs
│   └── custom_framework.rs
│
└── validation/
    ├── mod.rs
    ├── framework_validation.rs
    ├── framework_conflict.rs
    └── framework_compatibility.rs
```

Introducing a new compliance framework shall not require rewriting the entire crate.

Framework definitions shall be independently versioned and extensible.

### 11\. Obligations

```text
src/obligations/
├── mod.rs
├── compliance_obligation.rs
├── obligation_definition.rs
├── obligation_source.rs
├── obligation_owner.rs
├── obligation_scope.rs
├── obligation_category.rs
├── obligation_priority.rs
├── obligation_effective_period.rs
├── obligation_dependency.rs
├── obligation_frequency.rs
├── obligation_deadline.rs
├── obligation_status.rs
│
├── categories/
│   ├── mod.rs
│   ├── mandatory_obligation.rs
│   ├── conditional_obligation.rs
│   ├── recurring_obligation.rs
│   ├── event_triggered_obligation.rs
│   ├── reporting_obligation.rs
│   ├── payment_obligation_reference.rs
│   ├── disclosure_obligation.rs
│   ├── recordkeeping_obligation.rs
│   └── contractual_obligation_reference.rs
│
└── lifecycle/
    ├── mod.rs
    ├── obligation_creation.rs
    ├── obligation_activation.rs
    ├── obligation_assignment.rs
    ├── obligation_fulfilment.rs
    ├── obligation_breach.rs
    ├── obligation_expiry.rs
    └── obligation_supersession.rs
```

A compliance obligation shall not automatically constitute an accounting liability.

Accounting shall independently determine whether financial recognition is required.

### 12\. Applicability engine

```text
src/applicability/
├── mod.rs
├── applicability_request.rs
├── applicability_context.rs
├── applicability_rule.rs
├── applicability_condition.rs
├── applicability_result.rs
├── applicability_explanation.rs
│
├── criteria/
│   ├── mod.rs
│   ├── jurisdiction_criteria.rs
│   ├── entity_type_criteria.rs
│   ├── industry_criteria.rs
│   ├── activity_criteria.rs
│   ├── revenue_threshold.rs
│   ├── asset_threshold.rs
│   ├── employee_threshold.rs
│   ├── transaction_threshold.rs
│   ├── residency_criteria.rs
│   ├── listing_status_criteria.rs
│   └── licence_criteria.rs
│
├── relationships/
│   ├── mod.rs
│   ├── parent_entity_applicability.rs
│   ├── subsidiary_applicability.rs
│   ├── group_applicability.rs
│   ├── extraterritorial_applicability.rs
│   └── cross_border_applicability.rs
│
└── resolution/
    ├── mod.rs
    ├── applicability_resolution.rs
    ├── conflicting_requirements.rs
    ├── exemption_reference.rs
    ├── transitional_relief.rs
    └── legal_review_required.rs
```

Applicability results shall include:

| Result                   | Meaning                                 |
| ------------------------ | --------------------------------------- |
| Applicable               | Requirement applies                     |
| Not applicable           | Evidence establishes exclusion          |
| Conditionally applicable | Additional conditions must be evaluated |
| Exempt                   | Valid exemption established             |
| Pending determination    | Required information unavailable        |
| Conflicting              | Requirements require resolution         |
| Legal review required    | Automated determination is insufficient |

An unknown requirement shall never automatically become not applicable.

### 13\. Regulatory interpretation

```text
src/interpretation/
├── mod.rs
├── interpretation.rs
├── interpretation_reference.rs
├── interpretation_scope.rs
├── interpretation_authority.rs
├── interpretation_version.rs
├── interpretation_rationale.rs
├── legal_opinion_reference.rs
├── professional_judgement.rs
├── interpretation_conflict.rs
├── interpretation_review.rs
└── interpretation_evidence.rs
```

Vimbai shall distinguish official legislation, regulatory guidance, judicial interpretation, professional opinion and internal organisational interpretation.

Automated evaluation shall not be represented as binding legal advice.

### 14\. Compliance requirements

```text
src/requirements/
├── mod.rs
├── compliance_requirement.rs
├── requirement_reference.rs
├── requirement_statement.rs
├── requirement_objective.rs
├── requirement_scope.rs
├── requirement_condition.rs
├── requirement_dependency.rs
├── requirement_version.rs
├── requirement_evidence_profile.rs
├── requirement_control_mapping.rs
├── requirement_assessment_method.rs
├── requirement_exception_policy.rs
└── requirement_validation.rs
```

Every operational requirement shall preserve:

* Authoritative source and edition.

* Relevant section or provision.

* Effective dates.

* Applicable entities and activities.

* Required actions.

* Acceptable evidence.

* Assessment methodology.

* Interpretation provenance.

### 15\. Deterministic compliance rule engine

```text
src/rule_engine/
├── mod.rs
├── compliance_rule.rs
├── rule_identity.rs
├── rule_version.rs
├── rule_registry.rs
├── rule_context.rs
├── rule_input.rs
├── rule_output.rs
│
├── conditions/
│   ├── mod.rs
│   ├── monetary_condition.rs
│   ├── temporal_condition.rs
│   ├── quantity_condition.rs
│   ├── classification_condition.rs
│   ├── evidence_condition.rs
│   ├── authority_condition.rs
│   └── compound_condition.rs
│
├── execution/
│   ├── mod.rs
│   ├── rule_evaluation.rs
│   ├── dependency_resolution.rs
│   ├── rule_priority.rs
│   ├── conflict_detection.rs
│   ├── deterministic_execution.rs
│   ├── incremental_evaluation.rs
│   └── execution_trace.rs
│
└── results/
    ├── mod.rs
    ├── rule_result.rs
    ├── rule_violation.rs
    ├── missing_evidence.rs
    ├── indeterminate_result.rs
    └── rule_explanation.rs
```

Rules shall be declarative, validated, versioned and resource-bounded.

General expression evaluation shall reuse authoritative shared infrastructure where available.

Compliance rules shall not execute arbitrary untrusted code.

### 16\. Compliance register and profiles

```text
src/compliance_register/
├── mod.rs
├── compliance_register.rs
├── register_entry.rs
├── register_scope.rs
├── register_index.rs
├── register_query.rs
├── register_search.rs
├── register_filter.rs
├── register_snapshot.rs
└── register_reconciliation.rs

src/compliance_profiles/
├── mod.rs
├── compliance_profile.rs
├── entity_profile.rs
├── jurisdiction_profile.rs
├── industry_profile.rs
├── activity_profile.rs
├── reporting_profile.rs
├── book_profile.rs
├── custom_profile.rs
└── profile_validation.rs
```

Profiles shall determine applicable obligations without embedding every jurisdiction's legislation into application code.

### 17\. Compliance calendar

```text
src/compliance_calendar/
├── mod.rs
├── compliance_schedule.rs
├── compliance_deadline.rs
├── statutory_deadline.rs
├── recurring_obligation_schedule.rs
├── event_triggered_deadline.rs
├── reporting_schedule.rs
├── licence_renewal_schedule.rs
├── review_schedule.rs
├── deadline_extension.rs
├── deadline_suspension.rs
├── overdue_obligation.rs
└── calendar_evidence.rs
```

Common Calendar shall own date arithmetic, time zones, holidays, recurrence and business-day calculations.

Compliance shall determine which legal deadline rules apply.

A statutory deadline shall not be extended merely because it falls on a weekend unless the applicable rule permits that adjustment.

### 18\. Compliance assessments

```text
src/assessments/
├── mod.rs
├── compliance_assessment.rs
├── assessment_request.rs
├── assessment_scope.rs
├── assessment_plan.rs
├── assessment_methodology.rs
├── assessment_criteria.rs
├── assessment_period.rs
├── assessment_snapshot.rs
├── assessment_result.rs
├── assessment_explanation.rs
│
├── methods/
│   ├── mod.rs
│   ├── self_assessment.rs
│   ├── automated_assessment.rs
│   ├── documentary_assessment.rs
│   ├── control_based_assessment.rs
│   ├── transaction_based_assessment.rs
│   └── independent_assessment_reference.rs
│
└── lifecycle/
    ├── mod.rs
    ├── assessment_creation.rs
    ├── assessment_execution.rs
    ├── assessment_review.rs
    ├── assessment_approval.rs
    ├── assessment_expiry.rs
    └── assessment_supersession.rs
```

### 18.1 Compliance conclusions

| Conclusion          | Meaning                                    |
| ------------------- | ------------------------------------------ |
| Compliant           | Sufficient evidence supports fulfilment    |
| Non-compliant       | Evidence establishes a violation           |
| Partially compliant | Defined requirements remain unfulfilled    |
| Indeterminate       | Evidence is insufficient                   |
| Not assessed        | Assessment has not occurred                |
| Not applicable      | Applicability has been resolved negatively |
| Disputed            | Conclusion is under formal challenge       |

Assessment freshness, evidence quality, assurance level and applicability shall be represented separately rather than combined into one status.

### 19\. Internal controls

Expand the existing SOX control register into universal internal-control infrastructure.

```text
src/controls/
├── mod.rs
├── internal_control.rs
├── control_definition.rs
├── control_registry.rs
├── control_objective.rs
├── control_owner.rs
├── control_scope.rs
├── control_frequency.rs
├── control_dependency.rs
├── control_status.rs
├── control_version.rs
│
├── categories/
│   ├── mod.rs
│   ├── preventive_control.rs
│   ├── detective_control.rs
│   ├── corrective_control.rs
│   ├── compensating_control.rs
│   ├── manual_control.rs
│   ├── automated_control.rs
│   ├── financial_control.rs
│   ├── operational_control.rs
│   └── information_technology_control.rs
│
├── mappings/
│   ├── mod.rs
│   ├── requirement_control_mapping.rs
│   ├── risk_control_mapping.rs
│   ├── process_control_mapping.rs
│   └── framework_control_mapping.rs
│
└── lifecycle/
    ├── mod.rs
    ├── control_design.rs
    ├── control_implementation.rs
    ├── control_activation.rs
    ├── control_revision.rs
    ├── control_suspension.rs
    └── control_retirement.rs
```

Compliance shall register and evaluate controls.

Security and the relevant operational domains shall implement and enforce the actual controls.

### 20\. Control testing

```text
src/control_testing/
├── mod.rs
├── control_test.rs
├── control_test_plan.rs
├── control_test_scope.rs
├── control_test_period.rs
├── control_test_criteria.rs
├── control_test_methodology.rs
├── control_test_execution.rs
├── control_test_result.rs
│
├── methods/
│   ├── mod.rs
│   ├── inquiry.rs
│   ├── observation.rs
│   ├── inspection.rs
│   ├── reperformance_reference.rs
│   ├── walkthrough.rs
│   ├── automated_control_test.rs
│   └── continuous_control_test.rs
│
├── sampling/
│   ├── mod.rs
│   ├── population_reference.rs
│   ├── sampling_plan.rs
│   ├── sampling_method_reference.rs
│   ├── sample_selection_reference.rs
│   ├── sample_completeness.rs
│   ├── sample_exception.rs
│   └── sampling_evidence.rs
│
└── evaluation/
    ├── mod.rs
    ├── design_effectiveness.rs
    ├── operating_effectiveness.rs
    ├── exception_evaluation.rs
    ├── test_limitation.rs
    ├── test_conclusion.rs
    └── test_evidence.rs
```

Common Statistics shall own statistical sampling mathematics.

Audit shall own independent audit procedures.

Compliance shall own management compliance-testing requirements and associated evidence.

A zero-sized sample shall never automatically establish operating effectiveness.

### 21\. SOX compliance

Expand the existing `sox.rs` without making SOX the foundation of every compliance framework.

```text
src/sox/
├── mod.rs
├── sox_profile.rs
├── sox_applicability.rs
├── sox_requirement_mapping.rs
│
├── internal_control/
│   ├── mod.rs
│   ├── financial_reporting_control.rs
│   ├── entity_level_control.rs
│   ├── process_level_control.rs
│   ├── disclosure_control.rs
│   └── control_documentation.rs
│
├── it_general_controls/
│   ├── mod.rs
│   ├── access_control_reference.rs
│   ├── change_management_reference.rs
│   ├── system_operations_reference.rs
│   ├── backup_control_reference.rs
│   └── recovery_control_reference.rs
│
├── assessment/
│   ├── mod.rs
│   ├── management_assessment.rs
│   ├── control_effectiveness_assessment.rs
│   ├── deficiency_assessment.rs
│   ├── material_weakness_assessment.rs
│   └── annual_assessment.rs
│
└── reporting/
    ├── mod.rs
    ├── management_report.rs
    ├── certification_reference.rs
    ├── auditor_attestation_reference.rs
    └── sox_reporting_evidence.rs
```

SOX Sections 302, 404 and other applicable provisions shall be supported through versioned profiles.

The existing fixed 10% and 20% exception thresholds shall not be treated as universal SOX requirements.

Deficiency severity shall consider the nature of the control, potential magnitude of misstatement, likelihood, compensating controls and applicable professional requirements.

### 22\. Deficiencies and findings

```text
src/deficiencies/
├── mod.rs
├── control_deficiency.rs
├── deficiency_register.rs
├── deficiency_classification.rs
├── deficiency_severity.rs
├── deficiency_scope.rs
├── deficiency_cause.rs
├── deficiency_impact.rs
├── significant_deficiency.rs
├── material_weakness.rs
├── aggregated_deficiency.rs
├── compensating_control_reference.rs
├── deficiency_review.rs
└── deficiency_history.rs

src/findings/
├── mod.rs
├── compliance_finding.rs
├── finding_source.rs
├── finding_criteria.rs
├── finding_condition.rs
├── finding_cause.rs
├── finding_consequence.rs
├── finding_recommendation.rs
├── finding_response.rs
├── finding_status.rs
└── finding_evidence.rs
```

A Compliance finding and an independent Audit finding shall retain their respective identities and provenance.

Neither shall overwrite the other.

### 23\. Remediation

```text
src/remediation/
├── mod.rs
├── remediation_case.rs
├── remediation_plan.rs
├── remediation_action.rs
├── remediation_owner.rs
├── remediation_deadline.rs
├── remediation_priority.rs
├── remediation_dependency.rs
├── remediation_cost_reference.rs
│
├── actions/
│   ├── mod.rs
│   ├── corrective_action.rs
│   ├── preventive_action.rs
│   ├── compensating_action.rs
│   ├── control_redesign.rs
│   └── policy_revision_reference.rs
│
├── verification/
│   ├── mod.rs
│   ├── remediation_evidence.rs
│   ├── remediation_retest.rs
│   ├── effectiveness_verification.rs
│   ├── residual_exposure_reference.rs
│   └── closure_validation.rs
│
└── lifecycle/
    ├── mod.rs
    ├── remediation_assignment.rs
    ├── remediation_execution.rs
    ├── remediation_extension.rs
    ├── remediation_completion.rs
    ├── remediation_reopening.rs
    └── remediation_closure.rs
```

A deficiency shall not become resolved simply because its owner changes its status.

Closure shall require the applicable evidence, verification and authority.

### 24\. Exceptions and waivers

```text
src/exceptions/
├── mod.rs
├── compliance_exception.rs
├── exception_request.rs
├── exception_scope.rs
├── exception_reason.rs
├── exception_authority_reference.rs
├── exception_condition.rs
├── exception_expiry.rs
├── compensating_control_reference.rs
├── exception_review.rs
├── exception_revocation.rs
└── exception_evidence.rs

src/waivers/
├── mod.rs
├── regulatory_waiver.rs
├── waiver_authority.rs
├── waiver_reference.rs
├── waiver_condition.rs
├── waiver_effective_period.rs
├── waiver_validation.rs
└── waiver_history.rs
```

Internal management approval shall not override legislation.

A regulatory waiver shall require evidence from the competent authority where legally required.

### 25\. Governance

```text
src/governance/
├── mod.rs
├── governance_obligation.rs
├── governance_profile.rs
├── constitutional_requirement.rs
├── board_requirement.rs
├── trustee_requirement.rs
├── committee_requirement.rs
├── delegated_authority_requirement.rs
├── reserved_decision_requirement.rs
├── fiduciary_obligation.rs
├── conflict_of_interest_requirement.rs
├── related_party_requirement.rs
├── governance_review.rs
└── governance_evidence.rs
```

Compliance shall evaluate governance requirements.

It shall not become another organisational governance, voting or identity-management system.

### 26\. Policies, procedures and accountability

```text
src/policies/
├── mod.rs
├── compliance_policy.rs
├── policy_reference.rs
├── policy_requirement_mapping.rs
├── policy_version.rs
├── policy_approval_reference.rs
├── policy_acknowledgement.rs
├── policy_exception.rs
└── policy_review.rs

src/procedures/
├── mod.rs
├── compliance_procedure.rs
├── procedure_reference.rs
├── procedure_requirement_mapping.rs
├── procedure_execution_reference.rs
├── procedure_review.rs
└── procedure_evidence.rs

src/accountability/
├── mod.rs
├── obligation_assignment.rs
├── accountable_owner.rs
├── responsible_party_reference.rs
├── compliance_officer_reference.rs
├── data_protection_officer_reference.rs
├── escalation_authority.rs
├── responsibility_transfer.rs
└── accountability_history.rs
```

General policy enforcement, organisational roles and workflow execution shall remain with their authoritative components.

### 27\. Risk integration and migration

The existing `risks.rs` shall be reconciled with the separate Risk domain.

```text
src/risks/
├── mod.rs
├── compliance_risk_reference.rs
├── regulatory_exposure.rs
├── non_compliance_consequence.rs
├── obligation_risk_mapping.rs
├── control_risk_mapping.rs
├── compliance_risk_signal.rs
├── risk_assessment_request.rs
├── risk_assessment_reference.rs
├── residual_risk_reference.rs
├── risk_treatment_reference.rs
└── legacy_risk_adapter.rs
```

The following existing responsibilities shall migrate to Risk:

| Existing responsibility        | Target owner |
| ------------------------------ | ------------ |
| General risk register          | Risk         |
| Likelihood and impact scoring  | Risk         |
| Risk-level thresholds          | Risk         |
| Enterprise risk categories     | Risk         |
| Risk mitigation lifecycle      | Risk         |
| Risk dashboard calculations    | Risk         |
| Regulatory obligation exposure | Compliance   |
| Compliance breach consequences | Compliance   |
| Requirement-to-risk mapping    | Compliance   |

The migration shall preserve existing risk identities and references.

No second authoritative risk register shall be introduced.

### 28\. Regulatory change management

```text
src/regulatory_changes/
├── mod.rs
├── regulatory_change.rs
├── change_source.rs
├── change_detection.rs
├── change_verification.rs
├── change_classification.rs
├── change_effective_period.rs
├── amendment_comparison.rs
├── repeal_detection.rs
├── transitional_requirement.rs
│
├── impact/
│   ├── mod.rs
│   ├── affected_obligation.rs
│   ├── affected_control.rs
│   ├── affected_policy.rs
│   ├── affected_organisation.rs
│   ├── affected_reporting_requirement.rs
│   └── regulatory_impact_assessment.rs
│
└── implementation/
    ├── mod.rs
    ├── change_implementation_plan.rs
    ├── implementation_deadline.rs
    ├── implementation_assignment.rs
    ├── implementation_verification.rs
    └── change_history.rs
```

A regulatory amendment shall trigger reassessment of affected obligations rather than unnecessary reassessment of every organisation and every framework.

Authenticated updates shall be distributable to offline and self-hosted installations.

### 29\. Statutory compliance

```text
src/statutory/
├── mod.rs
├── statutory_obligation.rs
├── registration_requirement.rs
├── annual_return_requirement.rs
├── statutory_record_requirement.rs
├── statutory_disclosure_requirement.rs
├── statutory_payment_reference.rs
├── statutory_meeting_requirement.rs
├── statutory_deadline.rs
├── statutory_exemption.rs
└── statutory_compliance_assessment.rs
```

Applicable requirements shall be determined by jurisdiction, entity type, legal status and activities.

### 30\. Financial compliance

```text
src/financial/
├── mod.rs
├── financial_compliance_profile.rs
│
├── accounting/
│   ├── mod.rs
│   ├── accounting_framework_reference.rs
│   ├── accounting_requirement_mapping.rs
│   ├── recognition_compliance_reference.rs
│   ├── measurement_compliance_reference.rs
│   ├── presentation_compliance_reference.rs
│   ├── disclosure_compliance_reference.rs
│   └── accounting_assessment_evidence.rs
│
├── reporting/
│   ├── mod.rs
│   ├── financial_reporting_obligation.rs
│   ├── reporting_deadline.rs
│   ├── financial_statement_reference.rs
│   ├── disclosure_checklist.rs
│   └── reporting_completeness.rs
│
├── prudential/
│   ├── mod.rs
│   ├── capital_requirement.rs
│   ├── liquidity_requirement.rs
│   ├── solvency_requirement.rs
│   ├── exposure_limit_requirement.rs
│   ├── prudential_ratio_reference.rs
│   └── prudential_compliance_assessment.rs
│
└── markets/
    ├── mod.rs
    ├── securities_reporting_requirement.rs
    ├── market_disclosure_requirement.rs
    ├── investor_protection_requirement.rs
    ├── market_conduct_requirement.rs
    └── market_compliance_evidence.rs
```

Accounting shall calculate and produce authoritative financial results.

Risk, Treasury, Insurance and Actuarial shall provide applicable prudential measurements.

Compliance shall evaluate those results against the applicable requirements.

### 31\. Financial crime compliance

```text
src/financial_crime/
├── mod.rs
├── financial_crime_profile.rs
│
├── aml/
│   ├── mod.rs
│   ├── aml_obligation.rs
│   ├── aml_control_requirement.rs
│   ├── transaction_monitoring_requirement.rs
│   ├── suspicious_activity_case.rs
│   ├── suspicious_transaction_reference.rs
│   ├── reporting_obligation.rs
│   └── aml_assessment.rs
│
├── counter_terrorist_financing/
│   ├── mod.rs
│   ├── financing_risk_reference.rs
│   ├── monitoring_requirement.rs
│   ├── reporting_requirement.rs
│   └── compliance_evidence.rs
│
├── sanctions/
│   ├── mod.rs
│   ├── sanctions_regime_reference.rs
│   ├── sanctions_list_reference.rs
│   ├── screening_requirement.rs
│   ├── screening_request.rs
│   ├── potential_match.rs
│   ├── match_review.rs
│   ├── false_positive_resolution.rs
│   └── sanctions_decision_reference.rs
│
├── anti_bribery/
│   ├── mod.rs
│   ├── anti_bribery_requirement.rs
│   ├── gifts_and_hospitality_requirement.rs
│   ├── conflict_of_interest_reference.rs
│   ├── corruption_incident_reference.rs
│   └── anti_bribery_assessment.rs
│
└── fraud/
    ├── mod.rs
    ├── fraud_control_requirement.rs
    ├── fraud_signal_reference.rs
    ├── fraud_case_reference.rs
    ├── fraud_reporting_requirement.rs
    └── fraud_compliance_evidence.rs
```

Financial crime compliance shall be enabled according to actual legal applicability.

Vimbai shall not automatically classify every user as a regulated financial institution.

A potential sanctions match shall not automatically establish that a person is sanctioned. Screening shall preserve uncertainty, list freshness, matching evidence and authorised review.

Vimbai shall not need to become a bank, payment processor, broker or custodian to support these compliance capabilities.

### 32\. Tax compliance

```text
src/taxation/
├── mod.rs
├── tax_compliance_profile.rs
├── tax_registration_requirement.rs
├── tax_return_obligation.rs
├── tax_payment_obligation_reference.rs
├── tax_filing_deadline.rs
├── withholding_requirement.rs
├── indirect_tax_requirement.rs
├── payroll_tax_requirement.rs
├── transfer_pricing_requirement.rs
├── tax_documentation_requirement.rs
├── tax_clearance_reference.rs
├── tax_audit_reference.rs
└── tax_compliance_assessment.rs
```

Tax shall own tax calculations and applicable tax treatment.

Compliance shall own fulfilment monitoring, filing evidence, deadlines and outstanding obligations.

### 33\. Comprehensive privacy infrastructure

Expand the existing `privacy.rs`.

```text
src/privacy/
├── mod.rs
├── privacy_profile.rs
├── privacy_requirement.rs
├── privacy_jurisdiction.rs
├── privacy_compliance_assessment.rs
│
├── data_subjects/
│   ├── mod.rs
│   ├── data_subject_reference.rs
│   ├── subject_identity_verification.rs
│   ├── authorised_representative.rs
│   └── subject_relationship.rs
│
├── processing/
│   ├── mod.rs
│   ├── processing_activity.rs
│   ├── processing_purpose.rs
│   ├── lawful_basis.rs
│   ├── data_category_reference.rs
│   ├── processing_register.rs
│   ├── controller_reference.rs
│   ├── processor_reference.rs
│   └── processing_activity_review.rs
│
├── rights/
│   ├── mod.rs
│   ├── data_subject_request.rs
│   ├── access_request.rs
│   ├── correction_request.rs
│   ├── erasure_request.rs
│   ├── portability_request.rs
│   ├── restriction_request.rs
│   ├── objection_request.rs
│   ├── consent_withdrawal_request.rs
│   ├── automated_decision_review.rs
│   ├── custom_right_request.rs
│   ├── request_deadline.rs
│   ├── request_extension.rs
│   ├── request_response.rs
│   ├── request_refusal.rs
│   ├── request_appeal.rs
│   └── request_history.rs
│
├── consent/
│   ├── mod.rs
│   ├── consent_record.rs
│   ├── consent_purpose.rs
│   ├── consent_scope.rs
│   ├── consent_notice_version.rs
│   ├── consent_grant.rs
│   ├── consent_refusal.rs
│   ├── consent_withdrawal.rs
│   ├── consent_expiry.rs
│   ├── consent_validity.rs
│   ├── consent_receipt.rs
│   └── consent_history.rs
│
├── retention/
│   ├── mod.rs
│   ├── retention_requirement.rs
│   ├── retention_schedule.rs
│   ├── retention_exception.rs
│   ├── legal_hold_reference.rs
│   ├── deletion_eligibility.rs
│   ├── deletion_request.rs
│   ├── anonymisation_request.rs
│   └── disposition_evidence.rs
│
├── impact_assessments/
│   ├── mod.rs
│   ├── privacy_impact_assessment.rs
│   ├── data_protection_impact_assessment.rs
│   ├── processing_necessity.rs
│   ├── proportionality_assessment.rs
│   ├── privacy_risk_reference.rs
│   └── mitigation_reference.rs
│
├── transfers/
│   ├── mod.rs
│   ├── international_data_transfer.rs
│   ├── transfer_jurisdiction.rs
│   ├── transfer_legal_basis.rs
│   ├── transfer_safeguard_reference.rs
│   ├── transfer_impact_assessment.rs
│   └── transfer_compliance_evidence.rs
│
└── breaches/
    ├── mod.rs
    ├── privacy_breach_reference.rs
    ├── breach_assessment.rs
    ├── notification_requirement.rs
    ├── regulator_notification_reference.rs
    ├── subject_notification_reference.rs
    └── breach_compliance_history.rs
```

### 33.1 Privacy principles

Vimbai shall distinguish consent from other lawful bases for processing.

Consent withdrawal shall not automatically imply that every record must be deleted.

Applicable statutory retention obligations and legal holds shall be evaluated before disposition.

Security and Storage shall execute authorised technical deletion, anonymisation or access restriction. Compliance shall determine and record the applicable obligation and fulfilment evidence.

### 34\. Privacy and immutable financial records

This is a particularly important boundary for Vimbai.

| Requirement           | Architectural treatment                                      |
| --------------------- | ------------------------------------------------------------ |
| Financial integrity   | Preserve authoritative financial records as legally required |
| Data minimisation     | Avoid unnecessary personal information in ledger entries     |
| Erasure rights        | Evaluate applicable legal grounds and exceptions             |
| Legal holds           | Prevent unauthorised destruction                             |
| Personal identifiers  | Prefer separately protected references                       |
| Retention expiry      | Execute authorised disposition                               |
| Evidence preservation | Retain only necessary and lawfully justified evidence        |

Compliance shall not directly rewrite Ledger Core history.

The financial recording architecture must minimise personal information embedded in immutable structures from the outset.

Cryptographic erasure or pseudonymisation shall not automatically be represented as legally sufficient anonymisation.

### 35\. Cybersecurity compliance

```text
src/cybersecurity/
├── mod.rs
├── cybersecurity_compliance_profile.rs
├── security_framework_mapping.rs
├── access_control_requirement.rs
├── authentication_requirement.rs
├── encryption_requirement.rs
├── key_management_requirement.rs
├── vulnerability_management_requirement.rs
├── security_monitoring_requirement.rs
├── incident_response_requirement.rs
├── backup_requirement.rs
├── disaster_recovery_requirement.rs
├── business_continuity_requirement.rs
├── supplier_security_requirement.rs
├── security_assessment_reference.rs
└── cybersecurity_compliance_evidence.rs
```

Compliance shall evaluate whether required technical controls are established and evidenced.

Security shall implement authentication, encryption, access control, zero-trust enforcement and technical protection.

### 36\. Employment compliance

```text
src/employment/
├── mod.rs
├── employment_compliance_profile.rs
├── employment_contract_requirement.rs
├── minimum_wage_requirement.rs
├── working_time_requirement.rs
├── overtime_requirement.rs
├── leave_requirement.rs
├── employee_benefit_requirement.rs
├── pension_contribution_requirement.rs
├── workplace_safety_requirement.rs
├── employee_record_requirement.rs
├── employment_reporting_requirement.rs
└── employment_compliance_assessment.rs
```

Payroll, Pensions and applicable operational domains shall calculate and administer actual employee entitlements.

Compliance shall evaluate whether obligations have been fulfilled.

### 37\. Environmental compliance

```text
src/environmental/
├── mod.rs
├── environmental_compliance_profile.rs
├── environmental_permit_requirement.rs
├── emissions_limit_requirement.rs
├── pollution_control_requirement.rs
├── waste_management_requirement.rs
├── water_use_requirement.rs
├── land_use_requirement.rs
├── biodiversity_requirement.rs
├── restoration_requirement.rs
├── environmental_disclosure_requirement.rs
├── carbon_reporting_requirement.rs
├── environmental_assessment_reference.rs
└── environmental_compliance_evidence.rs
```

Environmental shall own ecological measurements, emissions methodologies and environmental observations.

Compliance shall evaluate those measurements against applicable legal limits and reporting obligations.

### 38\. Consumer protection

```text
src/consumer_protection/
├── mod.rs
├── consumer_protection_profile.rs
├── fair_treatment_requirement.rs
├── pricing_disclosure_requirement.rs
├── product_disclosure_requirement.rs
├── consumer_contract_requirement.rs
├── refund_requirement.rs
├── complaint_handling_requirement.rs
├── vulnerable_consumer_requirement.rs
└── consumer_compliance_assessment.rs
```

Actual refunds and financial transactions shall remain with their authoritative operational and financial domains.

### 39\. Contractual compliance

```text
src/contractual/
├── mod.rs
├── contractual_compliance_profile.rs
├── contract_reference.rs
├── contractual_obligation_reference.rs
├── covenant_requirement.rs
├── service_level_requirement.rs
├── contractual_deadline.rs
├── contractual_restriction.rs
├── contractual_breach.rs
├── contractual_waiver_reference.rs
└── contractual_compliance_evidence.rs
```

Common Contracts shall own contractual definitions.

Compliance shall monitor fulfilment and breaches.

### 40\. Licensing and permits

```text
src/licensing/
├── mod.rs
├── licence_reference.rs
├── licence_requirement.rs
├── licence_scope.rs
├── licence_condition.rs
├── licence_validity.rs
├── licence_renewal.rs
├── licence_expiry.rs
├── licence_suspension.rs
├── licence_revocation.rs
├── permit_reference.rs
├── permit_requirement.rs
└── licensing_compliance_assessment.rs
```

An organisation shall be able to monitor multiple licences and permits across different jurisdictions and activities.

### 41\. Procurement and trade compliance

```text
src/procurement/
├── mod.rs
├── procurement_compliance_profile.rs
├── tender_requirement.rs
├── competitive_bidding_requirement.rs
├── supplier_eligibility_requirement.rs
├── procurement_threshold.rs
├── procurement_approval_requirement.rs
├── procurement_conflict_requirement.rs
├── expenditure_authority_reference.rs
└── procurement_compliance_assessment.rs

src/trade/
├── mod.rs
├── trade_compliance_profile.rs
├── import_requirement.rs
├── export_requirement.rs
├── customs_requirement.rs
├── tariff_classification_reference.rs
├── trade_restriction_reference.rs
├── origin_requirement.rs
├── trade_documentation_requirement.rs
└── trade_compliance_assessment.rs
```

Compliance shall not administer purchase orders, customs payments, stock movements or budget appropriations.

It shall evaluate their applicable requirements.

### 42\. Industry-specific compliance

```text
src/industry/
├── mod.rs
├── industry_compliance_profile.rs
├── industry_requirement_mapping.rs
│
├── financial_services/
│   ├── mod.rs
│   ├── banking_profile.rs
│   ├── investment_profile.rs
│   ├── insurance_profile.rs
│   ├── pension_profile.rs
│   └── microfinance_profile.rs
│
├── healthcare/
│   ├── mod.rs
│   ├── healthcare_profile.rs
│   ├── patient_privacy_requirement.rs
│   └── healthcare_reporting_requirement.rs
│
├── extractive/
│   ├── mod.rs
│   ├── mining_profile.rs
│   ├── oil_and_gas_profile.rs
│   └── extractive_reporting_requirement.rs
│
├── nonprofit/
│   ├── mod.rs
│   ├── charity_profile.rs
│   ├── donor_requirement.rs
│   └── restricted_funding_requirement.rs
│
└── custom/
    ├── mod.rs
    ├── custom_industry_profile.rs
    └── industry_profile_validation.rs
```

These profiles are examples of initial adapters, not a closed list of supported industries.

Additional industries shall be registerable without modifying the core evaluation engine.

### 43\. Public-sector compliance

```text
src/public_sector/
├── mod.rs
├── public_sector_profile.rs
├── constitutional_requirement.rs
├── public_finance_requirement.rs
├── appropriation_requirement.rs
├── expenditure_authority_requirement.rs
├── fiscal_responsibility_requirement.rs
├── public_procurement_requirement.rs
├── public_asset_requirement.rs
├── public_debt_requirement.rs
├── public_disclosure_requirement.rs
├── public_accountability_requirement.rs
├── parliamentary_reporting_requirement.rs
└── public_sector_compliance_assessment.rs
```

Budgeting shall own appropriation control.

Treasury shall own debt and liquidity administration.

Accounting shall own financial statements.

Compliance shall evaluate the applicable public-finance obligations.

### 44\. International and cross-border compliance

```text
src/international/
├── mod.rs
├── international_compliance_profile.rs
├── cross_border_activity.rs
├── multinational_obligation.rs
├── treaty_requirement_reference.rs
├── regional_framework_reference.rs
├── extraterritorial_requirement.rs
├── regulatory_equivalence.rs
├── mutual_recognition_reference.rs
├── jurisdiction_conflict.rs
├── international_reporting_requirement.rs
└── cross_border_assessment.rs
```

Vimbai shall not assume that the law of the organisation's headquarters governs every operation.

Conflicting requirements shall be explicitly represented and escalated where necessary.

### 45\. Third-party compliance and due diligence

```text
src/third_party/
├── mod.rs
├── third_party_reference.rs
├── supplier_compliance_profile.rs
├── customer_compliance_profile.rs
├── service_provider_profile.rs
├── outsourcing_requirement.rs
├── third_party_control_reference.rs
├── third_party_assessment.rs
├── third_party_monitoring.rs
└── third_party_evidence.rs

src/due_diligence/
├── mod.rs
├── due_diligence_case.rs
├── due_diligence_profile.rs
├── identity_verification_reference.rs
├── customer_due_diligence.rs
├── enhanced_due_diligence.rs
├── simplified_due_diligence.rs
├── beneficial_owner_reference.rs
├── politically_exposed_person_reference.rs
├── source_of_funds_evidence.rs
├── source_of_wealth_evidence.rs
├── due_diligence_review.rs
└── due_diligence_conclusion.rs
```

Identity shall own identity verification.

Ownership shall own beneficial ownership relationships.

Risk shall own risk assessment.

Compliance shall own the applicable due-diligence obligation and its fulfilment evidence.

### 46\. Declarations, certifications and attestations

```text
src/declarations/
├── mod.rs
├── compliance_declaration.rs
├── conflict_of_interest_declaration.rs
├── related_party_declaration.rs
├── beneficial_ownership_declaration.rs
├── regulatory_declaration.rs
├── declaration_review.rs
└── declaration_evidence.rs

src/certifications/
├── mod.rs
├── certification_reference.rs
├── certification_requirement.rs
├── certification_scope.rs
├── certification_authority.rs
├── certification_validity.rs
├── certification_renewal.rs
└── certification_verification.rs

src/attestations/
├── mod.rs
├── compliance_attestation.rs
├── management_attestation.rs
├── control_owner_attestation.rs
├── independent_attestation_reference.rs
├── attestation_scope.rs
├── attestation_signature_reference.rs
├── attestation_limitation.rs
└── attestation_verification.rs
```

Self-assessment shall not be represented as independent certification.

Vimbai shall not issue regulatory or professional certifications unless the issuing authority and applicable legal requirements permit it.

### 47\. Regulatory reporting

```text
src/regulatory_reporting/
├── mod.rs
├── regulatory_report.rs
├── reporting_obligation.rs
├── reporting_profile.rs
├── reporting_template_reference.rs
├── reporting_period.rs
├── reporting_deadline.rs
├── reporting_data_requirement.rs
├── reporting_data_mapping.rs
├── reporting_snapshot.rs
├── reporting_validation.rs
├── reporting_approval_reference.rs
├── reporting_correction.rs
└── reporting_evidence.rs
```

Compliance shall determine what must be reported, when, to whom and with what evidence.

Reporting and Accounting shall produce the applicable authoritative information.

### 48\. Regulatory submissions

```text
src/regulatory_submissions/
├── mod.rs
├── submission.rs
├── submission_request.rs
├── submission_package.rs
├── submission_authority_reference.rs
├── submission_channel_reference.rs
├── submission_validation.rs
├── submission_approval.rs
├── submission_receipt.rs
├── submission_acknowledgement.rs
├── submission_rejection.rs
├── submission_correction.rs
├── submission_resubmission.rs
└── submission_history.rs
```

Submission states shall distinguish:

| State               | Meaning                                 |
| ------------------- | --------------------------------------- |
| Prepared            | Submission assembled                    |
| Validated           | Required checks completed               |
| Approved            | Authorised for transmission             |
| Queued              | Awaiting transmission                   |
| Transmitted         | Sent through applicable channel         |
| Acknowledged        | External authority confirmed receipt    |
| Accepted            | External authority confirmed acceptance |
| Rejected            | External authority rejected submission  |
| Correction required | Further action necessary                |

An offline queued submission shall never be represented as accepted by a regulator.

### 49\. Investigations and incidents

```text
src/investigations/
├── mod.rs
├── compliance_investigation.rs
├── investigation_scope.rs
├── investigation_authority.rs
├── investigation_assignment.rs
├── investigation_evidence_reference.rs
├── investigation_finding.rs
├── investigation_response.rs
├── investigation_conclusion.rs
└── investigation_history.rs

src/incidents/
├── mod.rs
├── compliance_incident.rs
├── incident_source.rs
├── incident_classification.rs
├── incident_scope.rs
├── incident_impact_reference.rs
├── incident_notification_requirement.rs
├── incident_escalation.rs
├── incident_remediation_reference.rs
└── incident_history.rs
```

Security shall own technical incident response.

Audit shall own independent investigative procedures where applicable.

Compliance shall own the regulatory and organisational obligations arising from incidents.

### 50\. Enforcement, penalties and disputes

```text
src/enforcement/
├── mod.rs
├── enforcement_action.rs
├── enforcement_authority.rs
├── regulatory_notice.rs
├── corrective_order.rs
├── restriction_order.rs
├── enforcement_deadline.rs
├── enforcement_response.rs
└── enforcement_history.rs

src/penalties/
├── mod.rs
├── penalty_reference.rs
├── penalty_notice.rs
├── penalty_basis.rs
├── penalty_amount_reference.rs
├── penalty_due_date.rs
├── penalty_payment_reference.rs
├── penalty_dispute_reference.rs
└── penalty_compliance_status.rs

src/disputes/
├── mod.rs
├── compliance_dispute.rs
├── disputed_requirement.rs
├── disputed_assessment.rs
├── appeal_reference.rs
├── dispute_evidence.rs
├── dispute_resolution.rs
└── dispute_history.rs
```

Compliance shall not automatically post penalties, provisions or contingent liabilities.

Accounting shall determine the applicable financial recognition.

Actuarial and Risk may provide relevant estimates and exposure assessments.

### 51\. Complaints and whistleblowing

```text
src/complaints/
├── mod.rs
├── compliance_complaint.rs
├── complaint_category.rs
├── complaint_subject_reference.rs
├── complaint_deadline.rs
├── complaint_assignment.rs
├── complaint_response.rs
├── complaint_escalation.rs
└── complaint_resolution.rs

src/whistleblowing/
├── mod.rs
├── protected_disclosure.rs
├── confidential_report.rs
├── anonymous_report.rs
├── reporter_protection_requirement.rs
├── disclosure_access_policy_reference.rs
├── investigation_reference.rs
├── retaliation_monitoring_requirement.rs
└── protected_disclosure_evidence.rs
```

Whistleblower identities shall receive appropriately restricted access.

General compliance dashboards shall not expose protected identities or confidential allegations.

### 52\. Compliance training

```text
src/training/
├── mod.rs
├── training_requirement.rs
├── training_profile.rs
├── training_assignment.rs
├── training_material_reference.rs
├── training_completion_reference.rs
├── competency_evidence.rs
├── training_expiry.rs
├── refresher_requirement.rs
└── training_compliance_assessment.rs
```

Compliance shall determine required training and monitor fulfilment.

It shall not implement an independent learning-management system.

### 53\. Continuous compliance monitoring

```text
src/monitoring/
├── mod.rs
├── compliance_monitor.rs
├── monitoring_profile.rs
├── monitoring_scope.rs
├── monitoring_schedule.rs
├── monitoring_snapshot.rs
│
├── signals/
│   ├── mod.rs
│   ├── obligation_breach_signal.rs
│   ├── overdue_obligation_signal.rs
│   ├── control_failure_signal.rs
│   ├── evidence_expiry_signal.rs
│   ├── licence_expiry_signal.rs
│   ├── regulatory_change_signal.rs
│   ├── remediation_delay_signal.rs
│   └── incomplete_assessment_signal.rs
│
└── execution/
    ├── mod.rs
    ├── event_triggered_monitoring.rs
    ├── incremental_monitoring.rs
    ├── scheduled_monitoring.rs
    ├── historical_monitoring.rs
    ├── monitoring_watermark.rs
    └── monitoring_evidence.rs
```

### Continuous compliance lifecycle

Economic or operational event

Authoritative domain produces evidence

Applicability resolution

Identify affected obligations

Compliance evaluation

Evaluate versioned requirements

Control or reporting decision

Record result and supporting evidence

Remediation and escalation

Address outstanding requirements

Continuous monitoring

Reassess affected obligations

Users shall be able to view compliance information at any supported date or time without waiting for the end of an accounting period.

External reporting deadlines, independent reviews and regulatory acceptance shall retain their actual timing requirements.

### 54\. Compliance metrics

```text
src/compliance_metrics/
├── mod.rs
├── compliance_metric.rs
├── compliance_coverage.rs
├── assessment_coverage.rs
├── evidence_coverage.rs
├── obligation_fulfilment_rate.rs
├── assessed_compliance_rate.rs
├── control_effectiveness_rate.rs
├── overdue_obligation_rate.rs
├── remediation_completion_rate.rs
├── regulatory_submission_rate.rs
├── privacy_response_metric.rs
├── compliance_metric_definition.rs
└── metric_evidence.rs
```

### 54.1 Correct compliance measurement

Let:

N_a=\\text{Applicable obligations}N_s=\\text{Applicable obligations assessed}N_c=\\text{Applicable obligations assessed as compliant}

Assessment coverage:

C_a=\\frac{N_s}{N_a}\\times100

Compliance among assessed obligations:

C_s=\\frac{N_c}{N_s}\\times100

Demonstrated compliance coverage:

C_d=\\frac{N_c}{N_a}\\times100

Zero denominators shall produce an explicitly undefined or not-applicable metric.

### Compliance coverage demonstration

Applicable obligations100

Assessed obligations80

Compliant obligations72

Assessment coverage

### 80.0%

Compliance among assessed

### 90.0%

Demonstrated compliance

### 72.0%

Unassessed obligations

### 20

● Compliant● Other assessed● Unassessed

Illustrative simplified assessment. Actual reporting shall distinguish partial, disputed and indeterminate conclusions.

The existing behaviour that reports 100% compliance when no regulations exist shall be eliminated.

A high aggregate compliance percentage shall never conceal an unresolved material violation.

### 55\. Dashboards and notifications

```text
src/dashboards/
├── mod.rs
├── compliance_dashboard.rs
├── obligation_dashboard.rs
├── regulatory_dashboard.rs
├── control_dashboard.rs
├── privacy_dashboard.rs
├── remediation_dashboard.rs
├── executive_dashboard.rs
├── dashboard_query.rs
└── dashboard_snapshot.rs

src/notifications/
├── mod.rs
├── compliance_notification_request.rs
├── obligation_deadline_alert.rs
├── regulatory_change_alert.rs
├── control_failure_alert.rs
├── licence_expiry_alert.rs
├── evidence_expiry_alert.rs
├── remediation_alert.rs
├── privacy_deadline_alert.rs
└── notification_receipt_reference.rs
```

Communication infrastructure shall deliver notifications.

Compliance shall identify the underlying conditions.

### 56\. Compliance workflows

```text
src/workflows/
├── mod.rs
├── compliance_workflow_reference.rs
├── obligation_assignment_workflow.rs
├── assessment_review_workflow.rs
├── control_testing_workflow.rs
├── remediation_workflow.rs
├── privacy_request_workflow.rs
├── regulatory_submission_workflow.rs
├── exception_approval_workflow.rs
├── regulatory_change_workflow.rs
└── escalation_workflow.rs
```

Automation shall own general workflow execution.

Compliance shall own the valid domain-specific transitions and conditions.

### 57\. Compliance evidence

```text
src/evidence/
├── mod.rs
├── compliance_evidence.rs
├── evidence_reference.rs
├── evidence_type.rs
├── evidence_scope.rs
├── evidence_source.rs
├── evidence_collection_request.rs
├── evidence_effective_period.rs
├── evidence_validity.rs
├── evidence_quality.rs
├── evidence_completeness.rs
├── evidence_integrity_reference.rs
│
├── categories/
│   ├── mod.rs
│   ├── documentary_evidence.rs
│   ├── financial_evidence.rs
│   ├── control_evidence.rs
│   ├── operational_evidence.rs
│   ├── technical_evidence.rs
│   ├── regulatory_receipt_evidence.rs
│   └── independent_assurance_evidence.rs
│
└── verification/
    ├── mod.rs
    ├── evidence_validation.rs
    ├── evidence_authenticity_reference.rs
    ├── evidence_conflict.rs
    ├── evidence_expiry.rs
    ├── evidence_supersession.rs
    └── evidence_manifest.rs
```

Compliance shall preserve the relationship between an obligation, the evidence examined, the assessment criteria and the resulting conclusion.

General document storage, cryptographic hashing and signature verification shall remain with authoritative infrastructure.

### 58\. Independent assurance

```text
src/assurance/
├── mod.rs
├── assurance_requirement.rs
├── assurance_engagement_reference.rs
├── assurance_provider_reference.rs
├── assurance_scope.rs
├── assurance_level.rs
├── assurance_conclusion_reference.rs
├── assurance_limitation.rs
├── assurance_validity.rs
└── assurance_evidence.rs
```

Compliance and Audit shall remain independent responsibilities.

| Compliance                         | Audit                                      |
| ---------------------------------- | ------------------------------------------ |
| Identifies applicable obligations  | Independently examines relevant evidence   |
| Maintains compliance registers     | Establishes audit procedures               |
| Coordinates management assessments | Performs independent assessments           |
| Tracks corrective actions          | Evaluates corrective-action effectiveness  |
| Produces management conclusions    | Produces independent findings and opinions |

### 59\. Comprehensive cross-crate integration

Integration directories shall contain typed Compliance-specific ports, requests, references and evidence contracts.

They shall not introduce prohibited direct domain-to-domain dependencies.

```text
src/integration/
├── mod.rs
│
├── accounting/
│   ├── mod.rs
│   ├── accounting_framework_reference.rs
│   ├── accounting_compliance_request.rs
│   ├── accounting_assessment_reference.rs
│   ├── financial_statement_reference.rs
│   ├── disclosure_evidence.rs
│   └── accounting_compliance_evidence.rs
│
├── ledger/
│   ├── mod.rs
│   ├── ledger_transaction_reference.rs
│   ├── ledger_snapshot_reference.rs
│   ├── ledger_integrity_report_reference.rs
│   ├── ledger_reversal_reference.rs
│   └── ledger_compliance_evidence.rs
│
├── audit/
│   ├── mod.rs
│   ├── audit_engagement_reference.rs
│   ├── audit_finding_reference.rs
│   ├── audit_evidence_reference.rs
│   ├── audit_opinion_reference.rs
│   └── remediation_verification_reference.rs
│
├── risk/
│   ├── mod.rs
│   ├── risk_assessment_reference.rs
│   ├── compliance_exposure_signal.rs
│   ├── risk_treatment_reference.rs
│   └── risk_evidence.rs
│
├── security/
│   ├── mod.rs
│   ├── compliance_resource_descriptor.rs
│   ├── security_control_reference.rs
│   ├── security_decision_reference.rs
│   ├── access_evidence_reference.rs
│   └── security_compliance_evidence.rs
│
├── identity/
│   ├── mod.rs
│   ├── subject_identity_reference.rs
│   ├── identity_verification_reference.rs
│   ├── representative_authority_reference.rs
│   └── identity_evidence.rs
│
├── ownership/
│   ├── mod.rs
│   ├── ownership_reference.rs
│   ├── beneficial_owner_reference.rs
│   ├── controlling_interest_reference.rs
│   └── ownership_evidence.rs
│
├── budgeting/
│   ├── mod.rs
│   ├── appropriation_reference.rs
│   ├── expenditure_control_reference.rs
│   ├── budget_authority_reference.rs
│   └── budget_compliance_evidence.rs
│
├── treasury/
│   ├── mod.rs
│   ├── liquidity_measurement_reference.rs
│   ├── funding_reference.rs
│   ├── debt_obligation_reference.rs
│   └── treasury_compliance_evidence.rs
│
├── investment/
│   ├── mod.rs
│   ├── investment_restriction_reference.rs
│   ├── portfolio_measurement_reference.rs
│   └── investment_compliance_evidence.rs
│
├── insurance/
│   ├── mod.rs
│   ├── insurance_obligation_reference.rs
│   ├── solvency_measurement_reference.rs
│   └── insurance_compliance_evidence.rs
│
├── pensions/
│   ├── mod.rs
│   ├── pension_obligation_reference.rs
│   ├── contribution_evidence_reference.rs
│   └── pension_compliance_evidence.rs
│
├── actuarial/
│   ├── mod.rs
│   ├── actuarial_valuation_reference.rs
│   ├── actuarial_assumption_reference.rs
│   ├── actuarial_projection_reference.rs
│   ├── model_validation_reference.rs
│   └── actuarial_compliance_evidence.rs
│
├── assets/
│   ├── mod.rs
│   ├── asset_register_reference.rs
│   ├── asset_valuation_reference.rs
│   └── asset_compliance_evidence.rs
│
├── liabilities/
│   ├── mod.rs
│   ├── liability_reference.rs
│   ├── obligation_measurement_reference.rs
│   └── liability_compliance_evidence.rs
│
├── environmental/
│   ├── mod.rs
│   ├── environmental_measurement_reference.rs
│   ├── emissions_report_reference.rs
│   ├── restoration_obligation_reference.rs
│   └── environmental_compliance_evidence.rs
│
├── payroll/
│   ├── mod.rs
│   ├── payroll_record_reference.rs
│   ├── employee_entitlement_reference.rs
│   └── payroll_compliance_evidence.rs
│
├── taxation/
│   ├── mod.rs
│   ├── tax_calculation_reference.rs
│   ├── tax_return_reference.rs
│   ├── tax_payment_reference.rs
│   └── tax_compliance_evidence.rs
│
├── procurement/
│   ├── mod.rs
│   ├── procurement_record_reference.rs
│   ├── tender_reference.rs
│   └── procurement_compliance_evidence.rs
│
├── banking/
│   ├── mod.rs
│   ├── bank_record_reference.rs
│   ├── transaction_reference.rs
│   └── banking_compliance_evidence.rs
│
├── automation/
│   ├── mod.rs
│   ├── compliance_action_descriptor.rs
│   ├── compliance_trigger_descriptor.rs
│   ├── workflow_execution_reference.rs
│   └── automation_receipt.rs
│
├── intelligence/
│   ├── mod.rs
│   ├── compliance_signal.rs
│   ├── regulatory_change_signal.rs
│   ├── unusual_activity_signal.rs
│   ├── compliance_recommendation.rs
│   └── recommendation_explanation.rs
│
├── analytics/
│   ├── mod.rs
│   ├── compliance_dataset.rs
│   ├── compliance_metric_descriptor.rs
│   └── analytical_evidence.rs
│
├── multimodal/
│   ├── mod.rs
│   ├── regulatory_document_reference.rs
│   ├── extracted_requirement_reference.rs
│   ├── extracted_evidence_reference.rs
│   └── extraction_validation.rs
│
├── monetization/
│   ├── mod.rs
│   ├── compliance_capability.rs
│   ├── entitlement_reference.rs
│   ├── book_capability_profile.rs
│   └── entitlement_decision_reference.rs
│
└── reporting/
    ├── mod.rs
    ├── compliance_report_request.rs
    ├── obligation_report_dataset.rs
    ├── control_report_dataset.rs
    ├── regulatory_report_dataset.rs
    └── report_snapshot_reference.rs
```

### 60\. Actuarial compliance integration

Compliance shall consume actuarial measurements without implementing actuarial mathematics.

| Actuarial capability    | Compliance application                       |
| ----------------------- | -------------------------------------------- |
| Insurance reserving     | Regulatory reserve requirements              |
| Mortality assumptions   | Pension and insurance valuation requirements |
| Longevity projections   | Long-term pension obligations                |
| Claims modelling        | Insurance regulatory assessments             |
| Solvency projections    | Prudential compliance                        |
| Model validation        | Actuarial governance requirements            |
| Assumption sensitivity  | Required risk disclosures                    |
| Reinsurance projections | Regulatory reinsurance requirements          |

Compliance shall evaluate whether applicable actuarial requirements have been satisfied.

Actuarial shall calculate the estimates. Risk shall evaluate exposure. Accounting shall determine financial recognition.

### 61\. Intelligence without mandatory AI

Vimbai Compliance shall support deterministic intelligence through:

* Regulatory applicability rules.

* Missing-evidence detection.

* Control-failure detection.

* Deadline monitoring.

* Contradictory obligation detection.

* Repeated breach identification.

* Expired licence detection.

* Unresolved remediation detection.

* Regulatory change impact analysis.

* Unusual compliance-status changes.

* Inconsistent consent records.

* Missing regulatory submission receipts.

AI may assist with document interpretation, discovery and recommendations.

It shall not independently declare an organisation legally compliant, invent obligations or silently amend authoritative rules.

### 62\. Multimodal and OCR+ integration

Vimbai shall support extracting candidate obligations and evidence from physical and digital documents.

Applicable documents include legislation, regulatory notices, licences, contracts, audit reports, policies, certificates, tax returns and historical compliance registers.

Physical or digital regulatory document

Multimodal and OCR+ extraction

Candidate requirements and source references

Validation and authorised interpretation

Versioned Compliance obligations

Extracted text shall not automatically become an authoritative legal requirement.

### 63\. Universal Book support

| Book                       | Applicable compliance capabilities                     |
| -------------------------- | ------------------------------------------------------ |
| Personal                   | Personal statutory obligations and privacy rights      |
| Household                  | Applicable household and contractual obligations       |
| Community                  | Governance, contributions and reporting obligations    |
| Sole trader                | Business registration, taxation and licensing          |
| Company                    | Corporate, financial and regulatory compliance         |
| Financial institution      | Applicable prudential and financial crime requirements |
| Government                 | Public finance and statutory accountability            |
| International organisation | Cross-border, treaty and programme obligations         |

Adding another Book shall require a capability profile and applicable integration rather than rewriting the Compliance engine.

Monetization shall own commercial entitlement decisions.

Access to legally required privacy rights, records and protective mechanisms shall not be denied solely because a user has not purchased an optional subscription.

### 64\. Economic events

```text
src/economic_events/
├── mod.rs
├── obligation_registered.rs
├── obligation_activated.rs
├── obligation_fulfilled.rs
├── obligation_breached.rs
├── assessment_completed.rs
├── control_registered.rs
├── control_test_completed.rs
├── deficiency_identified.rs
├── remediation_assigned.rs
├── remediation_verified.rs
├── regulatory_change_registered.rs
├── regulatory_submission_completed.rs
├── privacy_request_received.rs
├── privacy_request_resolved.rs
├── consent_withdrawn.rs
├── enforcement_action_registered.rs
├── event_correlation.rs
└── event_provenance.rs
```

These events shall use authoritative shared event contracts.

A compliance event shall not automatically become a financial journal entry.

### 65\. Historical reconstruction and provenance

```text
src/history/
├── mod.rs
├── obligation_history.rs
├── regulation_history.rs
├── assessment_history.rs
├── control_history.rs
├── deficiency_history.rs
├── remediation_history.rs
├── consent_history.rs
├── submission_history.rs
├── effective_time_query.rs
├── recorded_time_query.rs
└── historical_reconstruction.rs

src/provenance/
├── mod.rs
├── requirement_provenance.rs
├── regulation_provenance.rs
├── interpretation_provenance.rs
├── evidence_provenance.rs
├── assessment_provenance.rs
├── decision_provenance.rs
├── source_authenticity_reference.rs
└── provenance_manifest.rs
```

Vimbai shall distinguish:

| Temporal dimension | Meaning                                       |
| ------------------ | --------------------------------------------- |
| Publication time   | When a requirement was published              |
| Effective time     | When it legally applies                       |
| Recorded time      | When Vimbai learned about it                  |
| Assessment time    | When compliance was evaluated                 |
| Evidence time      | When supporting evidence was produced         |
| Decision time      | When an authorised conclusion was established |

Historical reports shall support both what was known at the time and subsequently corrected information.

### 66\. Validation

```text
src/validation/
├── mod.rs
├── regulation_validation.rs
├── obligation_validation.rs
├── applicability_validation.rs
├── requirement_validation.rs
├── interpretation_validation.rs
├── rule_validation.rs
├── assessment_validation.rs
├── control_validation.rs
├── control_test_validation.rs
├── deficiency_validation.rs
├── remediation_validation.rs
├── exception_validation.rs
├── privacy_request_validation.rs
├── consent_validation.rs
├── submission_validation.rs
├── evidence_validation.rs
├── scope_validation.rs
└── validation_report.rs
```

Malformed inputs, missing evidence, invalid transitions and unauthorised changes shall produce explicit errors.

They shall never silently become successful compliance results.

### 67\. Persistence

```text
src/persistence/
├── mod.rs
├── regulation_repository.rs
├── obligation_repository.rs
├── assessment_repository.rs
├── control_repository.rs
├── control_test_repository.rs
├── deficiency_repository.rs
├── remediation_repository.rs
├── privacy_request_repository.rs
├── consent_repository.rs
├── submission_repository.rs
├── evidence_repository.rs
├── query_contract.rs
├── pagination.rs
├── streaming_query.rs
├── atomic_operation_contract.rs
└── persistence_error.rs
```

The existing `vimbai_store` dependency shall be retained and strengthened.

Compliance shall not implement another database engine.

Fixed 500-record retrieval limits shall be replaced with complete, snapshot-consistent pagination and streaming.

### 68\. Concurrency

```text
src/concurrency/
├── mod.rs
├── compliance_revision.rs
├── obligation_revision.rs
├── assessment_revision.rs
├── control_revision.rs
├── consent_revision.rs
├── remediation_revision.rs
├── concurrent_assessment.rs
├── concurrent_control_update.rs
├── concurrent_consent_update.rs
├── concurrent_submission.rs
├── expected_revision.rs
├── atomic_transition_contract.rs
└── concurrency_conflict.rs
```

Concurrent updates shall not silently overwrite:

* Consent withdrawals.

* Compliance findings.

* Regulatory submissions.

* Control-test results.

* Deficiency assessments.

* Remediation evidence.

* Regulatory exemptions.

A concurrent assessment shall retain its own evidence snapshot and applicable rule version.

### 69\. Idempotency and recovery

```text
src/idempotency/
├── mod.rs
├── compliance_operation_identity.rs
├── assessment_operation_identity.rs
├── control_test_operation_identity.rs
├── remediation_operation_identity.rs
├── privacy_request_operation_identity.rs
├── consent_operation_identity.rs
├── submission_operation_identity.rs
├── duplicate_request.rs
├── conflicting_payload.rs
└── operation_receipt.rs

src/recovery/
├── mod.rs
├── interrupted_assessment.rs
├── interrupted_control_test.rs
├── interrupted_remediation.rs
├── interrupted_privacy_request.rs
├── interrupted_consent_update.rs
├── uncertain_submission.rs
├── external_receipt_lookup.rs
├── evidence_reconciliation.rs
├── recovery_checkpoint.rs
└── recovery_evidence.rs
```

If a regulatory submission is transmitted but Vimbai loses connectivity before receiving confirmation, recovery shall determine its actual external status where supported.

It shall not blindly resubmit or falsely report acceptance.

### 70\. Offline-first compliance

```text
src/offline/
├── mod.rs
├── offline_compliance_context.rs
├── local_regulation_snapshot.rs
├── local_requirement_registry.rs
├── local_obligation_register.rs
├── local_assessment_execution.rs
├── local_control_testing.rs
├── local_evidence_collection.rs
├── local_privacy_request.rs
├── local_consent_record.rs
├── offline_authority_reference.rs
├── queued_submission.rs
├── pending_external_verification.rs
├── regulatory_snapshot_freshness.rs
└── offline_recovery.rs
```

| Capability                            | Offline support target                      |
| ------------------------------------- | ------------------------------------------- |
| View registered obligations           | Yes                                         |
| Perform local assessments             | Yes                                         |
| Register controls                     | Yes                                         |
| Record control tests                  | Yes                                         |
| Collect evidence                      | Yes                                         |
| Prepare regulatory reports            | Yes                                         |
| Record privacy requests               | Yes                                         |
| Record consent withdrawal             | Yes                                         |
| Confirm latest external regulations   | Requires an updated source                  |
| Confirm current sanctions-list status | Requires sufficiently current verified data |
| Confirm regulator acceptance          | Requires external evidence                  |

Offline operation shall preserve freshness and verification limitations.

A stale regulatory snapshot shall never silently be represented as current.

### 71\. Synchronisation, distribution and federation

```text
src/synchronisation/
├── mod.rs
├── compliance_sync_contract.rs
├── regulation_change.rs
├── obligation_change.rs
├── assessment_change.rs
├── control_change.rs
├── consent_change.rs
├── evidence_change.rs
├── remediation_change.rs
├── concurrent_revision_conflict.rs
├── regulatory_version_conflict.rs
├── consent_conflict.rs
└── synchronisation_evidence.rs

src/distributed/
├── mod.rs
├── organisation_partition.rs
├── jurisdiction_partition.rs
├── obligation_partition.rs
├── assessment_execution_partition.rs
├── monitoring_execution_partition.rs
├── worker_authority_reference.rs
├── partition_recovery.rs
└── distributed_evidence.rs

src/federation/
├── mod.rs
├── federated_compliance_context.rs
├── participating_organisation.rs
├── shared_framework_reference.rs
├── cross_organisation_obligation.rs
├── federated_assessment_reference.rs
├── federated_evidence_reference.rs
├── selective_disclosure.rs
└── federation_conflict.rs
```

General synchronisation and consensus shall remain outside Compliance.

Organisations shall retain sovereignty over their compliance records and evidence.

Failure in one organisation or regulatory integration shall not bring down the entire Vimbai system.

### 72\. Dynamic resource management

```text
src/resources/
├── mod.rs
├── compliance_resource_profile.rs
├── assessment_execution_budget.rs
├── rule_evaluation_budget.rs
├── monitoring_execution_budget.rs
├── evidence_processing_budget.rs
├── regulatory_import_budget.rs
├── memory_budget.rs
├── storage_budget.rs
├── computation_budget.rs
├── batch_policy.rs
├── streaming_policy.rs
├── execution_cancellation.rs
├── execution_checkpoint.rs
├── backpressure.rs
└── resource_exhaustion.rs
```

There shall be no arbitrary architectural maximum for regulations, obligations, jurisdictions, controls, assessments, evidence records or organisations.

Actual execution shall remain bounded by available resources and security policies.

### 73\. International standards and regulatory frameworks

The architecture shall accommodate, among others:

| Framework                              | Applicable purpose                                   |
| -------------------------------------- | ---------------------------------------------------- |
| IFRS                                   | Financial reporting compliance                       |
| IPSAS                                  | Public-sector financial reporting                    |
| National GAAP                          | National accounting obligations                      |
| SOX                                    | Applicable financial reporting controls              |
| COSO                                   | Internal control frameworks                          |
| ISO 37301                              | Compliance management systems                        |
| ISO 37001                              | Anti-bribery management systems                      |
| ISO 31000                              | Risk management references                           |
| ISO/IEC 27001                          | Information security management                      |
| ISO/IEC 27701                          | Privacy information management                       |
| GDPR                                   | Applicable European data protection obligations      |
| POPIA                                  | Applicable South African data protection obligations |
| Zimbabwean data protection legislation | Applicable Zimbabwean privacy obligations            |
| FATF recommendations                   | Financial crime regulatory references                |
| Basel frameworks                       | Applicable banking prudential requirements           |
| IAIS frameworks                        | Insurance supervisory requirements                   |
| AAOIFI                                 | Applicable Islamic financial requirements            |
| IFSB                                   | Islamic financial services prudential references     |
| ISO 14001                              | Environmental management                             |
| IFRS S1 and S2                         | Sustainability-related disclosures                   |
| GHG Protocol                           | Environmental reporting references                   |
| PCI DSS                                | Applicable payment-card security requirements        |
| ISAE 3000                              | Assurance engagement references                      |
| ISSA 5000                              | Sustainability assurance references                  |
| PEFA                                   | Public financial management assessment               |

These frameworks differ in legal status, scope and applicability.

Common Standards shall own authoritative editions and references. Compliance shall own operational requirement profiles.

Supporting a framework shall not automatically mean that Vimbai or its users are certified compliant with it.

### 74\. Interoperability, imports and exports

```text
src/interoperability/
├── mod.rs
├── compliance_interchange_profile.rs
├── requirement_mapping.rs
├── control_framework_mapping.rs
├── jurisdiction_mapping.rs
├── regulatory_report_mapping.rs
├── xbrl_reference.rs
├── evidence_interchange.rs
└── interoperability_validation.rs

src/imports/
├── mod.rs
├── regulatory_import_request.rs
├── regulation_import.rs
├── obligation_import.rs
├── control_import.rs
├── evidence_import.rs
├── privacy_register_import.rs
├── historical_compliance_import.rs
├── import_mapping.rs
├── import_validation.rs
└── import_receipt.rs

src/exports/
├── mod.rs
├── compliance_export_request.rs
├── obligation_register_export.rs
├── control_register_export.rs
├── assessment_export.rs
├── regulatory_report_export.rs
├── privacy_register_export.rs
├── evidence_package_export.rs
├── historical_compliance_export.rs
├── export_manifest.rs
└── export_validation.rs
```

Vimbai shall support migration from existing compliance systems, spreadsheets, physical registers and independently maintained regulatory databases.

### 75\. Migration of existing implementation

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_regulation_migration.rs
├── legacy_risk_migration.rs
├── legacy_control_migration.rs
├── legacy_control_test_migration.rs
├── legacy_deficiency_migration.rs
├── legacy_privacy_request_migration.rs
├── legacy_consent_migration.rs
├── invalid_status_detection.rs
├── unsupported_pass_detection.rs
├── incomplete_register_detection.rs
├── historical_preservation.rs
├── migration_validation.rs
├── cutover.rs
├── rollback.rs
└── migration_evidence.rs

src/compatibility/
├── mod.rs
├── legacy_regulation_api.rs
├── legacy_risk_api.rs
├── legacy_sox_api.rs
├── legacy_privacy_api.rs
├── legacy_status_mapping.rs
├── legacy_record_mapping.rs
├── schema_compatibility.rs
└── deprecation.rs
```

| Existing file | Expanded destination                                                              |
| ------------- | --------------------------------------------------------------------------------- |
| lib.rs        | Public crate facade                                                               |
| regulation.rs | Regulation, obligations, applicability, assessments and dashboards                |
| risks.rs      | Compliance-specific risk integration; general risk functionality migrated to Risk |
| sox.rs        | Universal controls, control testing, SOX, deficiencies and remediation            |
| privacy.rs    | Comprehensive privacy compliance infrastructure                                   |

Historical assessments produced using legacy thresholds shall remain identifiable as legacy assessments.

They shall not be silently converted into verified compliance conclusions.

### 76\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── compliance_diagnostic.rs
├── regulation_diagnostic.rs
├── obligation_diagnostic.rs
├── applicability_diagnostic.rs
├── assessment_diagnostic.rs
├── control_diagnostic.rs
├── privacy_diagnostic.rs
├── submission_diagnostic.rs
├── evidence_diagnostic.rs
├── migration_diagnostic.rs
└── diagnostic_redaction.rs
```

Diagnostics shall be actionable and privacy-preserving.

Sensitive investigations, personal data and confidential regulatory submissions shall not leak through logs or error messages.

### 77\. Reference data architecture

```text
data/
├── frameworks/
│   ├── financial/
│   ├── governance/
│   ├── privacy/
│   ├── cybersecurity/
│   ├── financial_crime/
│   ├── environmental/
│   ├── employment/
│   └── public_sector/
│
├── jurisdictions/
│   ├── africa/
│   ├── asia/
│   ├── europe/
│   ├── north_america/
│   ├── south_america/
│   ├── oceania/
│   ├── international/
│   └── historical/
│
├── regional-frameworks/
├── regulatory-authorities/
├── requirement-profiles/
├── applicability-profiles/
├── control-catalogues/
├── control-test-profiles/
├── assessment-methodologies/
├── privacy-rights-profiles/
├── retention-profiles/
├── regulatory-reporting-profiles/
├── licensing-profiles/
├── industry-profiles/
├── remediation-templates/
├── evidence-profiles/
├── synthetic-reference-cases/
├── provenance/
├── licences/
├── snapshots/
└── manifests/
```

Geographical directories shall reference canonical Jurisdiction identities.

Standards shall reference canonical Standards identities.

No proprietary regulatory or standards material shall be redistributed without appropriate licensing.

### 78\. Machine-readable contracts

```text
contracts/
├── crate-contract.toml
├── dependencies.toml
├── invariants.toml
├── regulation-contract.toml
├── obligation-contract.toml
├── applicability-contract.toml
├── interpretation-contract.toml
├── requirement-contract.toml
├── rule-engine-contract.toml
├── assessment-contract.toml
├── control-contract.toml
├── control-testing-contract.toml
├── deficiency-contract.toml
├── remediation-contract.toml
├── exception-contract.toml
├── privacy-request-contract.toml
├── consent-contract.toml
├── retention-contract.toml
├── regulatory-submission-contract.toml
├── evidence-contract.toml
├── assurance-contract.toml
├── accounting-integration.toml
├── ledger-integration.toml
├── audit-integration.toml
├── risk-integration.toml
├── security-integration.toml
├── actuarial-integration.toml
├── concurrency-contract.toml
├── idempotency-contract.toml
├── offline-contract.toml
├── recovery-contract.toml
└── compatibility.toml
```

The final contract format shall follow the authoritative repository conventions after complete governance reconciliation.

### 79\. Schemas

```text
schemas/
├── regulation.schema.json
├── obligation.schema.json
├── applicability-result.schema.json
├── interpretation.schema.json
├── compliance-requirement.schema.json
├── compliance-rule.schema.json
├── compliance-assessment.schema.json
├── internal-control.schema.json
├── control-test.schema.json
├── control-deficiency.schema.json
├── compliance-finding.schema.json
├── remediation-plan.schema.json
├── compliance-exception.schema.json
├── regulatory-waiver.schema.json
├── privacy-request.schema.json
├── consent-record.schema.json
├── retention-requirement.schema.json
├── due-diligence-case.schema.json
├── regulatory-submission.schema.json
├── compliance-evidence.schema.json
├── assurance-reference.schema.json
├── compliance-profile.schema.json
└── export-manifest.schema.json
```

Schemas shall reference shared Money, Currency, identity, Calendar and event contracts rather than redefining them.

### 80\. Proposed Rust public interfaces

The following interfaces are illustrative architectural contracts, not existing compiled code.

```rust
#![forbid(unsafe_code)]

pub trait ComplianceEvaluation {
    fn resolve_applicability(
        &self,
        request: ApplicabilityRequest,
        context: &ComplianceContext,
    ) -> Result<ApplicabilityResult, ComplianceError>;

    fn assess_obligation(
        &self,
        request: AssessmentRequest,
        context: &ComplianceContext,
    ) -> Result<AssessmentResult, ComplianceError>;

    fn query_compliance(
        &self,
        request: ComplianceQuery,
        context: &ComplianceContext,
    ) -> Result<ComplianceSnapshot, ComplianceError>;
}

pub trait ControlManagement {
    fn register_control(
        &self,
        request: RegisterControlRequest,
        context: &ComplianceContext,
    ) -> Result<ControlReceipt, ComplianceError>;

    fn record_control_test(
        &self,
        request: ControlTestRequest,
        context: &ComplianceContext,
    ) -> Result<ControlTestResult, ComplianceError>;

    fn verify_remediation(
        &self,
        request: RemediationVerificationRequest,
        context: &ComplianceContext,
    ) -> Result<RemediationReceipt, ComplianceError>;
}

pub trait PrivacyCompliance {
    fn register_subject_request(
        &self,
        request: DataSubjectRequest,
        context: &ComplianceContext,
    ) -> Result<PrivacyRequestReceipt, ComplianceError>;

    fn record_consent_decision(
        &self,
        request: ConsentDecisionRequest,
        context: &ComplianceContext,
    ) -> Result<ConsentReceipt, ComplianceError>;

    fn evaluate_retention_obligation(
        &self,
        request: RetentionEvaluationRequest,
        context: &ComplianceContext,
    ) -> Result<RetentionDecision, ComplianceError>;
}
```

Final signatures shall be reconciled against existing application orchestration, storage, security and shared foundation contracts.

### 81\. Error architecture

```text
ComplianceError
├── InvalidRegulation
├── InvalidRequirement
├── InvalidObligation
├── InvalidApplicabilityContext
├── UnresolvedApplicability
├── ConflictingRequirements
├── UnsupportedFramework
├── UnsupportedJurisdiction
├── MissingInterpretation
├── InvalidAssessment
├── InsufficientEvidence
├── ExpiredEvidence
├── InvalidControl
├── InvalidControlTest
├── InvalidSample
├── InvalidDeficiency
├── InvalidRemediation
├── InvalidStatusTransition
├── InvalidException
├── InvalidWaiver
├── InvalidConsent
├── InvalidPrivacyRequest
├── RetentionConflict
├── LegalHoldConflict
├── UnverifiedExternalSubmission
├── StaleRegulatorySnapshot
├── AccessDenied
├── AuthorityExpired
├── ConcurrentModification
├── DuplicateOperation
├── ConflictingOperation
├── ResourceExhausted
├── SynchronisationConflict
├── RecoveryRequired
├── CorruptedRecord
├── PersistenceFailure
└── UnsupportedVersion
```

Errors shall distinguish operational failure from a legitimate non-compliance conclusion.

### 82\. Fundamental compliance guarantees

| Guarantee             | Mandatory requirement                                      |
| --------------------- | ---------------------------------------------------------- |
| Atomicity             | Compliance transitions complete consistently               |
| Consistency           | Obligation and assessment invariants remain valid          |
| Isolation             | Organisations and Books remain appropriately isolated      |
| Durability            | Authorised decisions survive failures                      |
| Historical integrity  | Previous assessments remain reconstructable                |
| Determinism           | Equivalent declared inputs produce equivalent rule results |
| Idempotency           | Retries do not duplicate cases or submissions              |
| Traceability          | Conclusions preserve authoritative sources                 |
| Recoverability        | Interrupted operations can be reconciled                   |
| Evidence integrity    | Evidence changes remain detectable                         |
| Regulatory accuracy   | Rules preserve applicable versions and effective dates     |
| Completeness          | No silent truncation of registers                          |
| Privacy               | Sensitive information remains protected                    |
| Independence          | Management assessments remain distinct from audit opinions |
| Sovereignty           | Independent self-hosting remains supported                 |
| Extensibility         | New frameworks do not require architectural replacement    |
| Explainability        | Conclusions include understandable reasons                 |
| Uncertainty integrity | Missing information never becomes a fabricated pass        |

### 83\. Proposed user interface

The graphical interface shall remain outside the Rust domain crate.

### Compliance centre

Illustrative Company Book

Demonstrated compliance coverage

### 72%

Compliant

### 72

Other assessed

### 8

Unassessed

### 20

Regulatory obligations

100

Internal controls

48

Open deficiencies

6

Upcoming deadlines

4

Privacy requests

3

Regulatory changes

2

Remediation actions

8

Synthetic demonstration data, not an actual compliance assessment.

Personal Books shall expose only applicable capabilities. Institutional Books shall expose progressively more sophisticated compliance infrastructure according to their activities and obligations.

### 84\. Overall architectural relationship

### Vimbai Compliance architecture

All applicable Vimbai Books

Application orchestration

Compliance domain

Regulatory obligations

Applicability

Requirements

Internal controls

Control testing

Privacy compliance

Assessments

Deficiencies

Remediation

Regulatory reporting

Continuous monitoring

Evidence and history

Authoritative integration contracts

Accounting

Ledger Core

Audit

Risk

Security

Budgeting

Treasury

Environmental

Actuarial

Automation

Identity

Intelligence

Shared foundations

Standards

Jurisdiction

Calendar

Contracts

Classification

Money

Statistics

Currency

Economic Events

This represents architectural responsibilities and information flow, not a verified direct Cargo dependency graph.

### 85\. Prohibited duplication

| Responsibility                    | Authoritative owner                        |
| --------------------------------- | ------------------------------------------ |
| Currency definitions              | Currency                                   |
| Financial instrument definitions  | Financial Instruments                      |
| Measurement units                 | Units                                      |
| Jurisdiction identities           | Jurisdiction                               |
| Date and calendar mathematics     | Calendar                                   |
| Economic classifications          | Classification                             |
| Standards metadata and editions   | Standards                                  |
| Market observations               | Market Data                                |
| Valuation models                  | Valuation                                  |
| Financial mathematics             | Financial Math                             |
| Actuarial mathematics             | Actuarial                                  |
| Shared economic events            | Economic Events                            |
| Contractual definitions           | Contracts                                  |
| Statistical mathematics           | Statistics                                 |
| Financial recognition             | Accounting                                 |
| Financial statements              | Accounting                                 |
| Double-entry validation           | Ledger Core                                |
| Ledger hash chains                | Ledger Core                                |
| Reversal validation               | Ledger Core                                |
| Authoritative financial posting   | Ledger infrastructure                      |
| Asset administration              | Assets                                     |
| Liability administration          | Liabilities                                |
| Ownership relationships           | Ownership                                  |
| Investment administration         | Investment                                 |
| Liquidity management              | Treasury                                   |
| Enterprise risk assessment        | Risk                                       |
| Insurance administration          | Insurance                                  |
| Pension administration            | Pensions                                   |
| Environmental measurements        | Environmental                              |
| Budget appropriation control      | Budgeting                                  |
| Independent assurance             | Audit                                      |
| Authentication                    | Identity                                   |
| Access permissions                | RBAC and ABAC                              |
| Zero-trust enforcement            | Security                                   |
| Cryptographic operations          | Authoritative cryptographic infrastructure |
| General workflow execution        | Automation                                 |
| General analytical exploration    | Analytics                                  |
| Subscription entitlements         | Monetization                               |
| Intelligent recommendations       | Intelligence                               |
| OCR and document extraction       | Multimodal                                 |
| Database engines                  | Storage                                    |
| Replication and synchronisation   | Synchronisation infrastructure             |
| Regulatory obligation management  | Compliance                                 |
| Regulatory applicability          | Compliance                                 |
| Compliance requirement evaluation | Compliance                                 |
| Management compliance assessments | Compliance                                 |
| Internal-control registers        | Compliance                                 |
| Management control testing        | Compliance                                 |
| Compliance deficiencies           | Compliance                                 |
| Compliance remediation tracking   | Compliance                                 |
| Privacy obligation management     | Compliance                                 |
| Regulatory submission tracking    | Compliance                                 |
| Continuous compliance monitoring  | Compliance                                 |

### 86\. Comprehensive testing architecture

```text
tests/
├── regulation/
│   ├── regulation_registration.rs
│   ├── regulation_versioning.rs
│   ├── regulation_amendment.rs
│   └── historical_regulation.rs
│
├── applicability/
│   ├── jurisdiction_applicability.rs
│   ├── entity_applicability.rs
│   ├── threshold_applicability.rs
│   ├── cross_border_applicability.rs
│   ├── unknown_applicability.rs
│   └── conflicting_requirements.rs
│
├── obligations/
│   ├── obligation_creation.rs
│   ├── recurring_obligation.rs
│   ├── event_triggered_obligation.rs
│   ├── obligation_fulfilment.rs
│   └── obligation_breach.rs
│
├── assessments/
│   ├── compliant_assessment.rs
│   ├── non_compliant_assessment.rs
│   ├── missing_evidence.rs
│   ├── expired_evidence.rs
│   ├── invalid_status_transition.rs
│   └── empty_register_not_compliant.rs
│
├── controls/
│   ├── control_registration.rs
│   ├── control_versioning.rs
│   ├── control_design_effectiveness.rs
│   └── control_operating_effectiveness.rs
│
├── control_testing/
│   ├── valid_sample.rs
│   ├── zero_sample_rejection.rs
│   ├── invalid_exception_count.rs
│   ├── configurable_test_criteria.rs
│   └── contextual_deficiency_severity.rs
│
├── remediation/
│   ├── remediation_assignment.rs
│   ├── remediation_evidence.rs
│   ├── remediation_retest.rs
│   └── unauthorised_closure.rs
│
├── privacy/
│   ├── subject_identity.rs
│   ├── access_request.rs
│   ├── erasure_request.rs
│   ├── consent_grant.rs
│   ├── consent_withdrawal.rs
│   ├── consent_purpose_isolation.rs
│   ├── legal_hold_conflict.rs
│   ├── retention_expiry.rs
│   └── request_history_preservation.rs
│
├── regulatory_reporting/
│   ├── reporting_deadline.rs
│   ├── submission_validation.rs
│   ├── submission_acknowledgement.rs
│   ├── rejected_submission.rs
│   └── uncertain_submission_recovery.rs
│
├── financial_crime/
│   ├── applicability_resolution.rs
│   ├── sanctions_list_freshness.rs
│   ├── potential_match_review.rs
│   └── restricted_case_access.rs
│
├── concurrency/
│   ├── concurrent_assessments.rs
│   ├── concurrent_consent_updates.rs
│   ├── concurrent_remediation.rs
│   └── concurrent_submissions.rs
│
├── security/
│   ├── cross_book_isolation.rs
│   ├── unauthorised_assessment.rs
│   ├── unauthorised_evidence_access.rs
│   ├── protected_disclosure_access.rs
│   └── segregation_of_duties.rs
│
├── offline/
│   ├── offline_assessment.rs
│   ├── stale_regulation_snapshot.rs
│   ├── offline_privacy_request.rs
│   ├── queued_submission.rs
│   └── synchronisation_conflict.rs
│
├── integration/
│   ├── accounting_contract.rs
│   ├── ledger_contract.rs
│   ├── audit_contract.rs
│   ├── risk_contract.rs
│   ├── security_contract.rs
│   ├── budgeting_contract.rs
│   ├── actuarial_contract.rs
│   └── environmental_contract.rs
│
├── migration/
│   ├── legacy_regulations.rs
│   ├── legacy_risks.rs
│   ├── legacy_controls.rs
│   ├── legacy_control_tests.rs
│   ├── legacy_privacy_requests.rs
│   └── legacy_consent.rs
│
├── property/
│   ├── deterministic_rule_evaluation.rs
│   ├── valid_status_transitions.rs
│   ├── evidence_traceability.rs
│   ├── historical_reconstruction.rs
│   ├── idempotent_submissions.rs
│   └── complete_paginated_retrieval.rs
│
└── fixtures/
    ├── personal/
    ├── household/
    ├── company/
    ├── government/
    ├── international/
    ├── synthetic_regulations/
    ├── reference_assessments/
    └── legacy_records/
```

Cross-domain end-to-end tests shall execute at the appropriate application or workspace layer.

### 87\. Performance benchmarks

```text
benches/
├── regulation_registry_query.rs
├── obligation_registration.rs
├── applicability_resolution.rs
├── large_scale_rule_evaluation.rs
├── incremental_assessment.rs
├── control_testing.rs
├── compliance_dashboard.rs
├── evidence_query.rs
├── regulatory_change_impact.rs
├── privacy_register_query.rs
├── concurrent_assessments.rs
├── historical_reconstruction.rs
├── federated_compliance_query.rs
└── resource_constrained_monitoring.rs
```

Performance shall be verified across representative mobile, desktop, server and distributed hardware profiles.

No unsupported scalability or regulatory coverage claims shall be made.

### 88\. Documentation architecture

```text
docs/
├── ARCHITECTURE.md
├── DOMAIN-BOUNDARIES.md
├── DEPENDENCIES.md
├── DATA-MODEL.md
├── INVARIANTS.md
├── REGULATORY-MODEL.md
├── REGULATORY-AUTHORITIES.md
├── COMPLIANCE-FRAMEWORKS.md
├── OBLIGATION-MODEL.md
├── APPLICABILITY-ENGINE.md
├── REGULATORY-INTERPRETATION.md
├── REQUIREMENT-MODEL.md
├── RULE-ENGINE.md
├── ASSESSMENT-METHODOLOGIES.md
├── INTERNAL-CONTROLS.md
├── CONTROL-TESTING.md
├── SOX-COMPLIANCE.md
├── DEFICIENCY-ASSESSMENT.md
├── REMEDIATION.md
├── EXCEPTIONS-AND-WAIVERS.md
├── GOVERNANCE.md
├── REGULATORY-CHANGE-MANAGEMENT.md
├── FINANCIAL-COMPLIANCE.md
├── FINANCIAL-CRIME-COMPLIANCE.md
├── TAX-COMPLIANCE.md
├── PRIVACY-COMPLIANCE.md
├── CONSENT-MANAGEMENT.md
├── DATA-SUBJECT-RIGHTS.md
├── RETENTION-AND-LEGAL-HOLDS.md
├── CYBERSECURITY-COMPLIANCE.md
├── ENVIRONMENTAL-COMPLIANCE.md
├── EMPLOYMENT-COMPLIANCE.md
├── PUBLIC-SECTOR-COMPLIANCE.md
├── CROSS-BORDER-COMPLIANCE.md
├── DUE-DILIGENCE.md
├── REGULATORY-REPORTING.md
├── REGULATORY-SUBMISSIONS.md
├── INVESTIGATIONS.md
├── WHISTLEBLOWER-PROTECTION.md
├── CONTINUOUS-MONITORING.md
├── COMPLIANCE-METRICS.md
├── EVIDENCE-MODEL.md
├── INDEPENDENT-ASSURANCE.md
├── ACCOUNTING-INTEGRATION.md
├── LEDGER-INTEGRATION.md
├── AUDIT-INTEGRATION.md
├── RISK-INTEGRATION.md
├── SECURITY-INTEGRATION.md
├── ACTUARIAL-INTEGRATION.md
├── INTELLIGENCE-INTEGRATION.md
├── SECURITY-MODEL.md
├── PRIVACY-MODEL.md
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

Every individual source file shall receive an implementation contract defining its purpose, ownership, dependencies, inputs, outputs, algorithms, invariants, security, privacy, concurrency, recovery, resource requirements, compatibility, testing and freeze criteria.

### 89\. Implementation sequence

| Phase | Required implementation                           |
| ----- | ------------------------------------------------- |
| 1     | Complete repository-wide inspection               |
| 2     | Reconcile domain ownership                        |
| 3     | Establish canonical compliance identities         |
| 4     | Replace silent invalid-status handling            |
| 5     | Eliminate incomplete fixed-limit retrieval        |
| 6     | Correct empty-register compliance metrics         |
| 7     | Implement regulatory versioning                   |
| 8     | Implement obligation definitions                  |
| 9     | Implement applicability evaluation                |
| 10    | Establish interpretation provenance               |
| 11    | Implement deterministic requirement evaluation    |
| 12    | Implement compliance profiles                     |
| 13    | Integrate authoritative Calendar                  |
| 14    | Implement versioned assessments                   |
| 15    | Expand internal-control infrastructure            |
| 16    | Correct control-testing mathematics               |
| 17    | Expand SOX-specific profiles                      |
| 18    | Implement contextual deficiency assessment        |
| 19    | Implement remediation verification                |
| 20    | Implement exceptions and waivers                  |
| 21    | Migrate general risk responsibilities             |
| 22    | Implement regulatory change management            |
| 23    | Implement statutory compliance                    |
| 24    | Integrate financial compliance                    |
| 25    | Implement applicable financial crime profiles     |
| 26    | Integrate taxation compliance                     |
| 27    | Expand privacy rights                             |
| 28    | Implement purpose-specific consent                |
| 29    | Implement retention and legal-hold evaluation     |
| 30    | Integrate cybersecurity compliance                |
| 31    | Implement employment compliance                   |
| 32    | Integrate environmental compliance                |
| 33    | Implement contractual compliance                  |
| 34    | Implement licensing obligations                   |
| 35    | Implement public-sector compliance                |
| 36    | Implement cross-border applicability              |
| 37    | Implement due-diligence cases                     |
| 38    | Implement regulatory reporting                    |
| 39    | Implement submission receipt tracking             |
| 40    | Implement investigations and enforcement tracking |
| 41    | Implement protected disclosures                   |
| 42    | Implement continuous monitoring                   |
| 43    | Implement evidence and provenance                 |
| 44    | Integrate independent Audit                       |
| 45    | Integrate Actuarial and Risk                      |
| 46    | Integrate Intelligence and Automation             |
| 47    | Implement concurrency and idempotency             |
| 48    | Implement recovery                                |
| 49    | Implement offline compliance                      |
| 50    | Implement synchronisation conflict handling       |
| 51    | Implement distributed and federated operation     |
| 52    | Migrate existing records                          |
| 53    | Complete compatibility verification               |
| 54    | Execute security and correctness tests            |
| 55    | Verify production performance                     |

Every implementation phase shall produce functioning and tested capabilities rather than placeholder files.

### 90\. Production acceptance requirements

### Production verification checklist

0/33

Safe Rust enforcement

Complete regulatory register retrieval

Versioned regulatory requirements

Explicit applicability resolution

No fabricated compliance passes

No universal hardcoded testing thresholds

Valid assessment state transitions

Evidence-based compliance conclusions

Independent control identities

Valid control-test samples

Contextual deficiency assessment

Verified remediation closure

No duplicate enterprise risk register

Purpose-specific consent

Consent withdrawal preservation

Privacy rights management

Legal-hold and retention evaluation

Protected whistleblower information

Regulatory change management

Authoritative submission receipts

Continuous compliance monitoring

Historical reconstruction

Evidence traceability

Cross-Book isolation

Concurrent update protection

Idempotent operations

Recoverable interrupted submissions

Offline compliance evaluation

Regulatory snapshot freshness

Global jurisdiction extensibility

Independent Audit integration

No duplication of Ledger Core

Passing correctness and security tests

Proposed acceptance criteria, not completed implementation verification.

### 91\. D4 design readiness assessment

| Requirement                                     | Status                           |
| ----------------------------------------------- | -------------------------------- |
| Actual repository accessed                      | Completed                        |
| Current commit pinned                           | Completed                        |
| Complete crate directory inventory              | Completed                        |
| Cargo manifest inspected                        | Completed                        |
| Public module interface inspected               | Completed                        |
| All existing functional modules sampled         | Completed                        |
| Existing legacy weaknesses identified           | Completed for inspected portions |
| Ledger Core public interface inspected          | Completed                        |
| Standards design sampled                        | Completed                        |
| Risk design sampled                             | Completed                        |
| Comprehensive architecture                      | Drafted                          |
| Expanded nested directory structure             | Drafted                          |
| Domain boundaries                               | Drafted                          |
| Migration strategy                              | Drafted                          |
| Complete line-by-line source inspection         | Outstanding                      |
| Complete consumer inspection                    | Outstanding                      |
| Complete workspace dependency reconciliation    | Outstanding                      |
| Complete AGENTS.md reconciliation               | Outstanding                      |
| Individual source-file implementation contracts | Outstanding                      |
| Formal security threat modelling                | Outstanding                      |
| Jurisdiction-specific legal validation          | Outstanding                      |
| D4 freeze approval                              | Outstanding                      |

### 92\. Repository verification limitations

The design is grounded in the actual repository at commit:

```text
680ad5002d60793c0eb314353905c4f0f3be9f0e
```

I retrieved the complete Compliance directory inventory, complete Cargo manifest, complete `lib.rs`, the first 3,500 characters of all four functional source files, and an additional 2,200 characters from Privacy, Regulation and SOX.

I also inspected the complete Ledger Core public interface and the opening portions of the existing Risk and Standards design documents.

The remaining implementation bodies, every consumer, the full dependency graph and complete repository governance requirements have not been inspected in this turn.

The expanded architecture is a proposed design. The jurisdiction-specific legal requirements and international framework profiles will require authoritative source verification before implementation and deployment.

No repository files have been modified, no tests have been executed, and D4 readiness has not yet been established.

### 93\. Final architectural decision

Retain:

```text
rust/crates/domains/compliance/
```

Retain the existing package:

```text
vimbai_service_compliance
```

Expand the existing four services into universal compliance infrastructure.

Migrate general enterprise risk management to the authoritative Risk domain.

Preserve the fundamental institutional separation:

| Component    | Fundamental question                                        |
| ------------ | ----------------------------------------------------------- |
| Accounting   | What has financially occurred?                              |
| Ledger Core  | Is the financial record structurally valid and intact?      |
| Budgeting    | What resources are planned and authorised?                  |
| Risk         | What uncertainty and exposure exist?                        |
| Security     | Is the operation authorised and protected?                  |
| Compliance   | What obligations apply, and have they been fulfilled?       |
| Audit        | Does independent evidence support the conclusions?          |
| Intelligence | What patterns, problems and improvements can be identified? |

Vimbai Compliance shall become a universal, continuous, evidence-based regulatory and institutional compliance infrastructure, scalable from individuals using offline mobile devices to sovereign governments and international organisations, without duplicating Ledger Core, Accounting, Audit, Risk, Security or any other authoritative Vimbai crate.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns obligation, control and privacy evidence ownership.

# Does not own

This file does not own execution in neighboring domains, external certification or publication authorization.

# Invariants

Observed pinned source `rust/crates/domains/compliance/src/regulation.rs:152` (`let settled = if STATUSES.contains(&asked.as_str()) {`): An unrecognized regulation state retains the old state while the function continues to the update with a reviewed date.

Revision 69 source evidence: Pinned source rust/crates/domains/compliance/COMPLIANCE-DESIGN.md (blob 8d02060bea226c5938bbefd021d81c1bbda13c3d): The master distinguishes applicability outcomes and regulator acknowledgement from acceptance; four principal legacy implementation modules are present.

Required behavior: Extend through qualified scoped evidence while preserving legacy behavior and ownership of independent Audit outcomes.

Revision 54 source observation at 2187ba166dcc (blob 8d02060bea226c5938bbefd021d81c1bbda13c3d): The design is rooted in the Compliance domain rather than Audit or Security.

Proposed protected behavior: Bind each control result to rule, scope, period and evidence versions; no dashboard percentage establishes regulatory acceptance.

Revision 48 source observation at 2187ba166dcc (blob 8d02060bea226c5938bbefd021d81c1bbda13c3d): Compliance hosts risks, regulation, privacy and SOX compatibility modules.

Proposed protected behavior: Require sourced policy effectiveness and independent outcomes; only disposition tied to actual evidence qualifies attestations.

Revision 27 source observation at 2187ba166dcc (blob 8d02060bea226c5938bbefd021d81c1bbda13c3d): The pinned implementation exposes local compliance statuses, control tests and privacy records.
Proposed protected behavior: Treat obligations, controls, investigations, assertions and external approvals as separate evidence. Require an effective approved policy and independently verified test or action before promoting compliance, privacy completion or consent. No claim about current legal requirements is made by this design.

Reconciliation rule: Separate legacy update compatibility from a qualified review record: unknown submitted status cannot mark the existing review as freshly completed without supplied review evidence and valid vocabulary.

# Integration

```text
authorized evidence owner
   ↓
scoped audit or compliance component
   ↓
authorized reviewer
```

# Scalability

No semantic limit is imposed on eligible population or record counts. Apply explicit per-scope resource budgets.

# Determinism

Freeze evidence cut and procedure versions and sort by stable identity.

# Resource safety

Use Safe Rust with bounded native concurrency. Remove staged copies only in accordance with retention policy.

# Errors

Distinguish invalid, incomplete, refused, conflict and unknown.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Snapshot policy version, effective date, subject scope and named authority; retain exact evidence cut and disposition per action.

# Testing

File-specific proposed acceptance (NotRun): Submit synthetic state "unknown" on a record last reviewed on date D1 with purported date D2. The qualified view preserves D1 and records the refused attempt separately.

Proposed acceptance IDs ASX07, ASX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC01, TC03, TC10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AU08, AU09, AU10, AU12, AU13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

EC69-09 (NotRun): An applicability rule expects turnover and legal entity class, but one is missing. Expected: State pending instead of not applicable. Conflicting qualified sources remain conflicting until approved review. EC69-11 (NotRun): A test plan produced an empty sample and another encounters one failed item in a valid sample. Expected: Empty remains inconclusive/NotRun as appropriate. A failed tested item retains evidence and does not imply system-wide violation automatically. EC69-13 (NotRun): A reporting package goes from approved to queued, transmitted, acknowledged, and externally accepted. Expected: Emit only the latest supported stage per attempt and retain each observation. An ACK alone cannot claim filing acceptance.


---

[Original pinned companion retained verbatim above.]

### Revision 69: Recovery evidence

Pinned source rust/crates/domains/compliance/COMPLIANCE-DESIGN.md (blob 8d02060bea226c5938bbefd021d81c1bbda13c3d): The master distinguishes applicability outcomes and regulator acknowledgement from acceptance; four principal legacy implementation modules are present.

Proposed: Extend through qualified scoped evidence while preserving legacy behavior and ownership of independent Audit outcomes.

Acceptance: EC69-09 (NotRun): An applicability rule expects turnover and legal entity class, but one is missing. Expected: State pending instead of not applicable. Conflicting qualified sources remain conflicting until approved review. EC69-11 (NotRun): A test plan produced an empty sample and another encounters one failed item in a valid sample. Expected: Empty remains inconclusive/NotRun as appropriate. A failed tested item retains evidence and does not imply system-wide violation automatically. EC69-13 (NotRun): A reporting package goes from approved to queued, transmitted, acknowledged, and externally accepted. Expected: Emit only the latest supported stage per attempt and retain each observation. An ACK alone cannot claim filing acceptance.

### Revision 69: Applicability, control testing and submission protocol

**Typed assessment.** Resolve applicability against exact authority, entity, obligation/version, effective and recorded cuts, and fact scope. Return applicable, not applicable, conditional, exempt, pending, conflicting or review-required with human-readable rationale. Do not infer legal waiver from internal management approval. Scope a run by control version, criteria, population version and evidence cut; return NotRun for no execution and Inconclusive for insufficient evidence, including an empty sample with no test coverage. The legacy SOX response remains compatible; a separate qualified interface must not interpret that legacy status as effectiveness. Require observed retest evidence and qualified closure approval after remediation.

**External outcome.** Use a stable operation ID per scoped original package and immutable digest. Keep Prepared, Validated, Approved, Queued, Transmitted, Acknowledged and Accepted/Rejected independent. Losing a reply leaves outcome unknown until original authority receipt reconciliation; do not create duplicate filings from timeout. A corrected package is a newly linked version with independent approval and never rewrites prior evidence.

**Verification and disclosure.** Bind assessment and submission fixtures to synthetic entities and evidence. Capability-qualified outcomes disclose limitations and refuse wrong-scope data even when integrity hashes pass. Preserve historical links and report versions during migration. Reporting renders and issues report editions. Compliance owns its management conclusions and typed submission stages while qualified Audit or external authority supplies independent assurance. No new obligation or legal filing has been asserted for any jurisdiction by this design.

## Rev162: Compliance file-level implementation readiness

The pinned map contains 1,549 Rust paths. This overlay adds the remaining 1,440 colocated contracts and preserves original source and design content. [Acceptance and compatibility](COMPLIANCE-ACCEPTANCE-162.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
